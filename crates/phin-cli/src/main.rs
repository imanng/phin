use std::env;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

use phin_ipc::{ClientError, StatusReport, StatusSubscriber, format_human_report, request_status};

const EXIT_ERROR: i32 = 1;
const EXIT_USAGE: i32 = 2;
const EXIT_UNAVAILABLE: i32 = 5;

fn main() {
    process::exit(run(env::args().skip(1).collect()));
}

fn run(args: Vec<String>) -> i32 {
    match (args.first().map(String::as_str), args.len()) {
        (None, _) | (Some("help"), 1) | (Some("--help"), 1) | (Some("-h"), 1) => {
            println!("{}", usage());
            0
        }
        (Some("version"), 1) | (Some("--version"), 1) => {
            println!("phin {}", phin_core::version());
            0
        }
        (Some("status"), _) => run_status(&args[1..]),
        _ => {
            eprintln!("phin: unknown command or bad arguments");
            eprintln!("{}", usage());
            EXIT_USAGE
        }
    }
}

fn run_status(args: &[String]) -> i32 {
    let mut json = false;
    let mut watch = false;
    for argument in args {
        match argument.as_str() {
            "--json" if !json => json = true,
            "--watch" if !watch => watch = true,
            _ => {
                eprintln!("phin: unknown command or bad arguments");
                eprintln!("{}", usage());
                return EXIT_USAGE;
            }
        }
    }

    let path = cli_socket_path();
    if watch {
        run_status_watch(&path, json)
    } else {
        match request_status(&path) {
            Ok(report) => {
                print_report(&report, json, false);
                0
            }
            Err(error) => status_error(error),
        }
    }
}

fn run_status_watch(path: &std::path::Path, json: bool) -> i32 {
    let mut subscriber = match StatusSubscriber::connect(path) {
        Ok(subscriber) => subscriber,
        Err(error) => return status_error(error),
    };
    let mut first = true;
    loop {
        match subscriber.next_report() {
            Ok(report) => {
                print_report(&report, json, !first);
                first = false;
            }
            Err(error) => return status_error(error),
        }
    }
}

fn print_report(report: &StatusReport, json: bool, leading_blank_line: bool) {
    if json {
        println!(
            "{}",
            serde_json::to_string(report).expect("status report serialization should succeed")
        );
    } else {
        if leading_blank_line {
            println!();
        }
        print!("{}", format_human_report(report, unix_now_ms()));
    }
    let _ = io::stdout().flush();
}

fn status_error(error: ClientError) -> i32 {
    match error {
        ClientError::Io(error) => {
            eprintln!("phin: Phin is unavailable ({error})");
            EXIT_UNAVAILABLE
        }
        ClientError::Protocol(message) => {
            eprintln!("phin: {message}");
            EXIT_ERROR
        }
    }
}

fn cli_socket_path() -> PathBuf {
    env::var_os("PHIN_SOCKET_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(phin_ipc::default_socket_path)
}

fn unix_now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn usage() -> &'static str {
    "usage: phin <on|off|run|status|hook|hooks|doctor|version> [arguments]"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_a_valid_command() {
        assert_eq!(run(vec!["version".to_string()]), 0);
    }

    #[test]
    fn bad_arguments_are_usage_errors() {
        assert_eq!(
            run(vec!["definitely-not-a-command".to_string()]),
            EXIT_USAGE
        );
    }

    #[test]
    fn unexpected_argument_count_is_usage_error() {
        assert_eq!(
            run(vec!["version".to_string(), "extra".to_string()]),
            EXIT_USAGE
        );
    }

    #[test]
    fn duplicate_status_flags_are_usage_errors() {
        assert_eq!(
            run_status(&["--json".to_string(), "--json".to_string()]),
            EXIT_USAGE
        );
    }
}
