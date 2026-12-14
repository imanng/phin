use std::error::Error;
use std::fmt::{Display, Formatter};
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;

use crate::StatusReport;

#[derive(Debug)]
pub enum ClientError {
    Io(io::Error),
    Protocol(String),
}

impl Display for ClientError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "{error}"),
            Self::Protocol(message) => formatter.write_str(message),
        }
    }
}

impl Error for ClientError {}

impl From<io::Error> for ClientError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

pub fn request_status(path: &Path) -> Result<StatusReport, ClientError> {
    let mut stream = UnixStream::connect(path)?;
    write_request(
        &mut stream,
        r#"{"jsonrpc":"2.0","id":1,"method":"status.get","params":null}"#,
    )?;
    let mut reader = BufReader::new(stream);
    let response = read_json_line(&mut reader)?;
    parse_status_response(&response)
}

pub struct StatusSubscriber {
    reader: BufReader<UnixStream>,
    initial_report: Option<StatusReport>,
}

impl StatusSubscriber {
    pub fn connect(path: &Path) -> Result<Self, ClientError> {
        let mut stream = UnixStream::connect(path)?;
        write_request(
            &mut stream,
            r#"{"jsonrpc":"2.0","id":1,"method":"status.subscribe","params":null}"#,
        )?;
        let mut reader = BufReader::new(stream);
        let response = read_json_line(&mut reader)?;
        let initial_report = parse_status_response(&response)?;
        Ok(Self {
            reader,
            initial_report: Some(initial_report),
        })
    }

    pub fn next_report(&mut self) -> Result<StatusReport, ClientError> {
        if let Some(report) = self.initial_report.take() {
            return Ok(report);
        }
        loop {
            let notification = read_json_line(&mut self.reader)?;
            if notification
                .get("method")
                .and_then(serde_json::Value::as_str)
                == Some("status.changed")
                && let Some(params) = notification.get("params")
            {
                return serde_json::from_value(params.clone()).map_err(|error| {
                    ClientError::Protocol(format!("invalid status.changed params: {error}"))
                });
            }
        }
    }
}

fn write_request(stream: &mut UnixStream, request: &str) -> io::Result<()> {
    stream.write_all(request.as_bytes())?;
    stream.write_all(b"\n")?;
    stream.flush()
}

fn read_json_line(reader: &mut BufReader<UnixStream>) -> Result<serde_json::Value, ClientError> {
    let mut line = String::new();
    let length = reader.read_line(&mut line)?;
    if length == 0 {
        return Err(ClientError::Protocol(
            "the Phin app closed the socket".to_string(),
        ));
    }
    serde_json::from_str(&line)
        .map_err(|error| ClientError::Protocol(format!("invalid JSON-RPC response: {error}")))
}

fn parse_status_response(response: &serde_json::Value) -> Result<StatusReport, ClientError> {
    if let Some(error) = response.get("error") {
        let message = error
            .get("message")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("JSON-RPC error");
        return Err(ClientError::Protocol(message.to_string()));
    }
    let result = response.get("result").ok_or_else(|| {
        ClientError::Protocol("JSON-RPC response did not contain a result".to_string())
    })?;
    serde_json::from_value(result.clone())
        .map_err(|error| ClientError::Protocol(format!("invalid status result: {error}")))
}
