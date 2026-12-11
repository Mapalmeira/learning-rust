//! Parsing of command lines such as `SET name Ada Lovelace`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

use std::fmt;
use std::str::FromStr;

/// A request to the store.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// `SET <key> <value>`: stores `value` under `key`. The value may contain spaces.
    Set { key: String, value: String },
    /// `GET <key>`: reads the value stored under `key`.
    Get { key: String },
    /// `DEL <key>`: removes `key`.
    Delete { key: String },
    /// `COUNT`: counts the stored keys.
    Count,
}

/// The reasons why a line is not a valid command.
#[derive(Debug, PartialEq)]
pub enum ParseError {
    /// The line is blank.
    Empty,
    /// The first word is not a known command. It holds that word as typed.
    UnknownCommand(String),
    /// A known command has the wrong number of arguments. It holds the command name in upper case.
    BadArguments(&'static str),
}

/// Exercise 1. Prints a `ParseError` as `empty command`, `unknown command '<name>'`
/// or `wrong arguments for <NAME>`.
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Exercise 2. Parses one line into a `Command`. Implementing `FromStr` makes `line.parse::<Command>()` work.
///
/// Command names are case-insensitive. Words are separated by single spaces.
/// `SET` takes a key and a value, and the value is everything after the key, spaces included.
/// `GET` and `DEL` take exactly one argument. `COUNT` takes none.
///
/// Hint: `line.trim().splitn(3, ' ')` yields the command name, the first argument and the rest.
impl FromStr for Command {
    type Err = ParseError;

    fn from_str(line: &str) -> Result<Self, ParseError> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(key: &str, value: &str) -> Command {
        Command::Set {
            key: key.to_string(),
            value: value.to_string(),
        }
    }

    #[test]
    fn parse_set() {
        assert_eq!("SET a 1".parse(), Ok(set("a", "1")));
    }

    #[test]
    fn parse_set_keeps_spaces_in_the_value() {
        assert_eq!(
            "SET name Ada Lovelace".parse(),
            Ok(set("name", "Ada Lovelace"))
        );
    }

    #[test]
    fn parse_get() {
        assert_eq!(
            "GET a".parse(),
            Ok(Command::Get {
                key: "a".to_string()
            })
        );
    }

    #[test]
    fn parse_del() {
        assert_eq!(
            "DEL a".parse(),
            Ok(Command::Delete {
                key: "a".to_string()
            })
        );
    }

    #[test]
    fn parse_count() {
        assert_eq!("COUNT".parse(), Ok(Command::Count));
    }

    #[test]
    fn command_names_are_case_insensitive() {
        assert_eq!(
            "get a".parse(),
            Ok(Command::Get {
                key: "a".to_string()
            })
        );
    }

    #[test]
    fn surrounding_spaces_are_ignored() {
        assert_eq!("  COUNT  ".parse(), Ok(Command::Count));
    }

    #[test]
    fn blank_line_is_empty() {
        assert_eq!("   ".parse::<Command>(), Err(ParseError::Empty));
    }

    #[test]
    fn unknown_command_keeps_the_typed_name() {
        assert_eq!(
            "Fly away".parse::<Command>(),
            Err(ParseError::UnknownCommand("Fly".to_string()))
        );
    }

    #[test]
    fn set_without_value_is_rejected() {
        assert_eq!(
            "SET a".parse::<Command>(),
            Err(ParseError::BadArguments("SET"))
        );
    }

    #[test]
    fn get_without_key_is_rejected() {
        assert_eq!(
            "GET".parse::<Command>(),
            Err(ParseError::BadArguments("GET"))
        );
    }

    #[test]
    fn get_with_two_keys_is_rejected() {
        assert_eq!(
            "GET a b".parse::<Command>(),
            Err(ParseError::BadArguments("GET"))
        );
    }

    #[test]
    fn count_with_argument_is_rejected() {
        assert_eq!(
            "COUNT a".parse::<Command>(),
            Err(ParseError::BadArguments("COUNT"))
        );
    }

    #[test]
    fn display_empty() {
        assert_eq!(ParseError::Empty.to_string(), "empty command");
    }

    #[test]
    fn display_unknown_command() {
        assert_eq!(
            ParseError::UnknownCommand("Fly".to_string()).to_string(),
            "unknown command 'Fly'"
        );
    }

    #[test]
    fn display_bad_arguments() {
        assert_eq!(
            ParseError::BadArguments("GET").to_string(),
            "wrong arguments for GET"
        );
    }
}
