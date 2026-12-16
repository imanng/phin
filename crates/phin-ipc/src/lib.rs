mod client;
mod socket;

pub use client::{ClientError, StatusSubscriber, request_status};
pub use socket::PhinSocketServer;

use phin_core::{
    PhinEngine, PowerSource, SessionLifecycleState, SessionOwner as CoreSessionOwner, ThermalState,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatusReport {
    pub awake: bool,
    pub agents_paused: bool,
    pub lid: String,
    pub lid_closed: bool,
    pub lid_blocker: Option<LidBlocker>,
    pub external_display: bool,
    pub power: StatusPower,
    pub thermal: String,
    pub sessions: Vec<StatusSession>,
    pub stopping: Option<StoppingReport>,
    pub last_stop: Option<LastStopReport>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cap_ends_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grace_ends_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LidBlocker {
    pub reason: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatusPower {
    pub source: String,
    pub percent: Option<u8>,
    pub battery_temp_c: Option<f64>,
    pub low_power_mode: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusSession {
    pub session_id: String,
    pub owner: SessionOwner,
    pub state: String,
    pub ends_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionOwner {
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoppingReport {
    pub in_s: u64,
    pub reason: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastStopReport {
    pub at: String,
    pub reason: String,
    pub detail: String,
}

pub fn status_report(engine: &PhinEngine) -> StatusReport {
    let snapshot = engine.snapshot();
    StatusReport {
        awake: matches!(
            snapshot.lifecycle,
            SessionLifecycleState::Active
                | SessionLifecycleState::Warning
                | SessionLifecycleState::Grace
        ),
        agents_paused: snapshot.automatic_requests_paused,
        lid: match snapshot.lid_closed {
            Some(true) => "closed".to_string(),
            Some(false) => "open".to_string(),
            None => "unknown".to_string(),
        },
        lid_closed: snapshot.lid_override_active,
        lid_blocker: snapshot.lid_blocker.map(|blocker| LidBlocker {
            reason: blocker.reason.as_str().to_string(),
            detail: blocker.detail,
        }),
        external_display: snapshot.external_display_connected.unwrap_or(false),
        power: StatusPower {
            source: match snapshot.power_source {
                PowerSource::Unknown => "unknown",
                PowerSource::PowerAdapter => "power",
                PowerSource::Battery => "battery",
            }
            .to_string(),
            percent: snapshot.battery_percent,
            battery_temp_c: snapshot
                .battery_temperature_hundredths_celsius
                .map(|hundredths| hundredths as f64 / 100.0),
            low_power_mode: snapshot.low_power_mode.unwrap_or(false),
        },
        thermal: snapshot
            .thermal_state
            .map(|state| match state {
                ThermalState::Nominal => "nominal",
                ThermalState::Fair => "fair",
                ThermalState::Serious => "serious",
                ThermalState::Critical => "critical",
            })
            .unwrap_or("unknown")
            .to_string(),
        sessions: snapshot
            .sessions
            .into_iter()
            .map(|session| StatusSession {
                session_id: session.session_id,
                owner: SessionOwner {
                    kind: match session.owner {
                        CoreSessionOwner::User => "user".to_string(),
                        CoreSessionOwner::Agent => "agent".to_string(),
                    },
                },
                state: match session.state {
                    phin_core::SessionState::Starting => "starting".to_string(),
                    phin_core::SessionState::Active => "active".to_string(),
                    phin_core::SessionState::Warning => "warning".to_string(),
                },
                ends_at: session.ends_at_unix_ms.map(format_unix_ms_as_utc_iso8601),
            })
            .collect(),
        stopping: snapshot.stopping.map(|stopping| StoppingReport {
            in_s: stopping.in_seconds,
            reason: stopping.reason.as_str().to_string(),
            detail: stopping.detail,
        }),
        last_stop: snapshot.last_stop.map(|stop| LastStopReport {
            at: format_unix_ms_as_utc_iso8601(stop.at_unix_ms),
            reason: stop.reason.as_str().to_string(),
            detail: stop.detail,
        }),
        cap_ends_at: snapshot
            .cap_ends_at_unix_ms
            .map(format_unix_ms_as_utc_iso8601),
        grace_ends_at: snapshot
            .grace_ends_at_unix_ms
            .map(format_unix_ms_as_utc_iso8601),
    }
}

pub fn format_human_report(report: &StatusReport, now_unix_ms: u64) -> String {
    let mut lines = Vec::new();
    if report.awake && report.sessions.is_empty() {
        lines.push("Your Mac is awake".to_string());
        if let Some(grace_ends_at) = report
            .grace_ends_at
            .as_deref()
            .and_then(parse_utc_iso8601_as_unix_ms)
        {
            let remaining_ms = grace_ends_at.saturating_sub(now_unix_ms);
            let remaining_minutes = remaining_ms.saturating_add(59_999) / 60_000;
            lines.push(format!(
                "Normal sleep resumes in {}.",
                abbreviated_hour_minutes(remaining_minutes)
            ));
        }
    } else if report.awake {
        lines.push("Your Mac is awake".to_string());
        if let Some(stopping) = &report.stopping {
            lines.push(format!(
                "Phin will stop in {}. {}",
                human_countdown(stopping.in_s),
                human_warning_detail(stopping)
            ));
        } else if report
            .sessions
            .iter()
            .any(|session| session.ends_at.is_none())
        {
            if let Some(cap_ends_at) = report
                .cap_ends_at
                .as_deref()
                .and_then(parse_utc_iso8601_as_unix_ms)
            {
                lines.push(format!(
                    "Stops by {} at the latest",
                    format_unix_ms_as_local_clock_time(cap_ends_at)
                ));
            } else {
                lines.push("Until you stop it".to_string());
            }
        } else if let Some(ends_at_unix_ms) = latest_effective_end(report) {
            let remaining_ms = ends_at_unix_ms.saturating_sub(now_unix_ms);
            let remaining_minutes = remaining_ms.saturating_add(59_999) / 60_000;
            lines.push(format!(
                "{} left",
                abbreviated_hour_minutes(remaining_minutes)
            ));
        }
    } else if report.sessions.is_empty() {
        lines.push("Phin is off".to_string());
    } else {
        lines.push("Starting…".to_string());
    }
    if report.agents_paused {
        lines.push("Agents paused until your Mac sleeps".to_string());
    }
    if report.lid_closed {
        lines.push("You can close the lid".to_string());
    } else {
        lines.push("Keep the lid open".to_string());
    }
    format!("{}\n", lines.join("\n"))
}

fn latest_effective_end(report: &StatusReport) -> Option<u64> {
    let latest_session_end = report
        .sessions
        .iter()
        .filter_map(|session| session.ends_at.as_deref())
        .filter_map(parse_utc_iso8601_as_unix_ms)
        .max()?;
    let cap_end = report
        .cap_ends_at
        .as_deref()
        .and_then(parse_utc_iso8601_as_unix_ms);
    Some(match cap_end {
        Some(cap_end) => latest_session_end.min(cap_end),
        None => latest_session_end,
    })
}

fn human_warning_detail(stopping: &StoppingReport) -> String {
    match stopping.reason.as_str() {
        "battery_floor" => "Battery is low. Plug in to keep going.".to_string(),
        "heat" => "Your Mac is hot. Let it cool down to keep going.".to_string(),
        "battery_temp" => "The battery is too hot. Let it cool down to keep going.".to_string(),
        _ => sentence(&stopping.detail),
    }
}

fn sentence(text: &str) -> String {
    let mut characters = text.chars();
    let Some(first) = characters.next() else {
        return String::new();
    };
    let mut sentence = first.to_uppercase().collect::<String>() + characters.as_str();
    if !sentence.ends_with('.') {
        sentence.push('.');
    }
    sentence
}

fn human_countdown(seconds: u64) -> String {
    if seconds >= 60 {
        let minutes = seconds.div_ceil(60);
        if minutes == 1 {
            "1 minute".to_string()
        } else {
            format!("{minutes} minutes")
        }
    } else if seconds == 1 {
        "1 second".to_string()
    } else {
        format!("{seconds} seconds")
    }
}

fn abbreviated_hour_minutes(minutes: u64) -> String {
    format!("{}h {}m", minutes / 60, minutes % 60)
}

fn format_unix_ms_as_local_clock_time(unix_ms: u64) -> String {
    let unix_seconds = (unix_ms / 1_000) as libc::time_t;
    let mut local_time = unsafe { std::mem::zeroed::<libc::tm>() };
    let result = unsafe { libc::localtime_r(&unix_seconds, &mut local_time) };
    if result.is_null() {
        let seconds_in_day = (unix_ms / 1_000) % 86_400;
        return format!(
            "{:02}:{:02} UTC",
            seconds_in_day / 3_600,
            (seconds_in_day % 3_600) / 60
        );
    }
    format!("{:02}:{:02}", local_time.tm_hour, local_time.tm_min)
}

fn format_unix_ms_as_utc_iso8601(unix_ms: u64) -> String {
    let unix_seconds = unix_ms / 1_000;
    let days = (unix_seconds / 86_400) as i64;
    let seconds_in_day = unix_seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        seconds_in_day / 3_600,
        (seconds_in_day % 3_600) / 60,
        seconds_in_day % 60
    )
}

fn parse_utc_iso8601_as_unix_ms(value: &str) -> Option<u64> {
    if value.len() != 20 || !value.ends_with('Z') {
        return None;
    }
    let year = value.get(0..4)?.parse::<i64>().ok()?;
    let month = value.get(5..7)?.parse::<i64>().ok()?;
    let day = value.get(8..10)?.parse::<i64>().ok()?;
    let hour = value.get(11..13)?.parse::<u64>().ok()?;
    let minute = value.get(14..16)?.parse::<u64>().ok()?;
    let second = value.get(17..19)?.parse::<u64>().ok()?;
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 59
        || value.as_bytes()[4] != b'-'
        || value.as_bytes()[7] != b'-'
        || value.as_bytes()[10] != b'T'
        || value.as_bytes()[13] != b':'
        || value.as_bytes()[16] != b':'
    {
        return None;
    }
    let days = days_from_civil(year, month, day);
    if days < 0 {
        return None;
    }
    Some((days as u64) * 86_400_000 + hour * 3_600_000 + minute * 60_000 + second * 1_000)
}

fn civil_from_days(days_since_epoch: i64) -> (i64, i64, i64) {
    let shifted = days_since_epoch + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    let year = year + if month <= 2 { 1 } else { 0 };
    (year, month, day)
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let adjusted_year = year - if month <= 2 { 1 } else { 0 };
    let era = if adjusted_year >= 0 {
        adjusted_year
    } else {
        adjusted_year - 399
    } / 400;
    let year_of_era = adjusted_year - era * 400;
    let adjusted_month = month + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * adjusted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DispatcherResponse {
    Single { json: String },
    SubscriptionStarted { initial_json: String },
}

pub fn dispatch_json_rpc_request(line: &str, engine: &PhinEngine) -> DispatcherResponse {
    let request = match serde_json::from_str::<serde_json::Value>(line) {
        Ok(request) => request,
        Err(_) => {
            return json_rpc_error(serde_json::Value::Null, -32_700, "Parse error");
        }
    };
    let id = request
        .get("id")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    if request.get("jsonrpc") != Some(&serde_json::json!("2.0"))
        || !request
            .get("method")
            .is_some_and(serde_json::Value::is_string)
        || request.get("id").is_none()
    {
        return json_rpc_error(id, -32_600, "Invalid Request");
    }

    match request["method"].as_str().expect("method was validated") {
        "status.get" => {
            let result = serde_json::to_value(status_report(engine))
                .expect("status report serialization should succeed");
            DispatcherResponse::Single {
                json: serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": result,
                })
                .to_string(),
            }
        }
        "status.subscribe" => {
            let result = serde_json::to_value(status_report(engine))
                .expect("status report serialization should succeed");
            DispatcherResponse::SubscriptionStarted {
                initial_json: serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": result,
                })
                .to_string(),
            }
        }
        _ => json_rpc_error(id, -32_601, "Method not found"),
    }
}

fn json_rpc_error(id: serde_json::Value, code: i64, message: &str) -> DispatcherResponse {
    DispatcherResponse::Single {
        json: serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {
                "code": code,
                "message": message,
            },
        })
        .to_string(),
    }
}

pub fn default_socket_path() -> std::path::PathBuf {
    let home = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("/"));
    socket_path_for_home(&home)
}

pub fn socket_path_for_home(home: &std::path::Path) -> std::path::PathBuf {
    use std::os::unix::ffi::OsStrExt;

    let application_support_path = home
        .join("Library")
        .join("Application Support")
        .join("Phin")
        .join("phin.sock");
    if application_support_path.as_os_str().as_bytes().len() < 104 {
        return application_support_path;
    }

    #[cfg(target_os = "macos")]
    let uid = unsafe { libc::geteuid() };
    #[cfg(not(target_os = "macos"))]
    let uid = 0;
    std::path::PathBuf::from(format!("/tmp/phin-{uid}")).join("phin.sock")
}
