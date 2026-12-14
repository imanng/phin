use std::env;
use std::process;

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
        (Some("status"), 1) => {
            eprintln!("phin: the Phin app socket is not available yet");
            EXIT_UNAVAILABLE
        }
        _ => {
            eprintln!("phin: unknown command or bad arguments");
            eprintln!("{}", usage());
            EXIT_USAGE
        }
    }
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
    fn status_is_unavailable_until_the_socket_exists() {
        assert_eq!(run(vec!["status".to_string()]), EXIT_UNAVAILABLE);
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
}
