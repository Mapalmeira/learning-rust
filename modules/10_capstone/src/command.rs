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
/// Leading and trailing spaces of the whole line are ignored.
/// `SET` takes a key and a value, and the value is everything after the single space that follows the key,
/// spaces included, so `SET a   b` stores `  b`.
/// `GET` and `DEL` take exactly one argument. `COUNT` takes none.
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

    fn get(key: &str) -> Command {
        Command::Get {
            key: key.to_string(),
        }
    }

    fn del(key: &str) -> Command {
        Command::Delete {
            key: key.to_string(),
        }
    }

    #[test]
    fn set_value_keeps_repeated_spaces_inside() {
        assert_eq!("SET a x  y   z".parse(), Ok(set("a", "x  y   z")));
    }

    #[test]
    fn set_value_ends_where_the_line_ends() {
        assert_eq!("  SET a b c  ".parse(), Ok(set("a", "b c")));
    }

    #[test]
    fn set_value_may_look_like_a_command() {
        assert_eq!("SET a SET b".parse(), Ok(set("a", "SET b")));
        assert_eq!("SET a COUNT".parse(), Ok(set("a", "COUNT")));
    }

    #[test]
    fn set_value_is_not_changed_to_upper_case() {
        assert_eq!("set Key Value".parse(), Ok(set("Key", "Value")));
    }

    #[test]
    fn names_are_case_insensitive_in_any_mixture() {
        assert_eq!("sEt a 1".parse(), Ok(set("a", "1")));
        assert_eq!("gEt a".parse(), Ok(get("a")));
        assert_eq!("Del a".parse(), Ok(del("a")));
        assert_eq!("count".parse(), Ok(Command::Count));
        assert_eq!("CoUnT".parse(), Ok(Command::Count));
    }

    #[test]
    fn keys_keep_their_case() {
        assert_eq!("GET Key".parse(), Ok(get("Key")));
        assert_eq!("del KEY".parse(), Ok(del("KEY")));
    }

    #[test]
    fn keys_and_values_may_be_unicode() {
        assert_eq!(
            "SET clé valeur é ü 日本".parse(),
            Ok(set("clé", "valeur é ü 日本"))
        );
        assert_eq!("GET 日本".parse(), Ok(get("日本")));
        assert_eq!("DEL ñandú".parse(), Ok(del("ñandú")));
    }

    #[test]
    fn keys_may_contain_punctuation() {
        assert_eq!("SET a:b=c d=e".parse(), Ok(set("a:b=c", "d=e")));
    }

    #[test]
    fn empty_line_is_empty() {
        assert_eq!("".parse::<Command>(), Err(ParseError::Empty));
    }

    #[test]
    fn unknown_command_keeps_its_case() {
        assert_eq!(
            "fly".parse::<Command>(),
            Err(ParseError::UnknownCommand("fly".to_string()))
        );
    }

    #[test]
    fn unknown_command_name_ignores_surrounding_spaces_and_arguments() {
        assert_eq!(
            "  Fly  away now ".parse::<Command>(),
            Err(ParseError::UnknownCommand("Fly".to_string()))
        );
    }

    #[test]
    fn unknown_command_may_be_unicode() {
        assert_eq!(
            "Ünïcode x".parse::<Command>(),
            Err(ParseError::UnknownCommand("Ünïcode".to_string()))
        );
    }

    #[test]
    fn names_must_match_completely() {
        for line in ["GETS a", "SETA b c", "COUNTS", "G a", "DELETE a", "COUN"] {
            assert!(
                matches!(line.parse::<Command>(), Err(ParseError::UnknownCommand(_))),
                "{line:?} must be an unknown command"
            );
        }
    }

    #[test]
    fn bad_arguments_name_the_command_in_upper_case() {
        assert_eq!("get".parse::<Command>(), Err(ParseError::BadArguments("GET")));
        assert_eq!("set".parse::<Command>(), Err(ParseError::BadArguments("SET")));
        assert_eq!("dEl".parse::<Command>(), Err(ParseError::BadArguments("DEL")));
        assert_eq!(
            "count x".parse::<Command>(),
            Err(ParseError::BadArguments("COUNT"))
        );
    }

    #[test]
    fn set_without_arguments_is_rejected() {
        assert_eq!("SET".parse::<Command>(), Err(ParseError::BadArguments("SET")));
        assert_eq!(
            "  SET   ".parse::<Command>(),
            Err(ParseError::BadArguments("SET"))
        );
    }

    #[test]
    fn set_with_only_a_key_and_spaces_is_rejected() {
        assert_eq!(
            "SET a   ".parse::<Command>(),
            Err(ParseError::BadArguments("SET"))
        );
    }

    #[test]
    fn del_with_wrong_number_of_arguments_is_rejected() {
        assert_eq!("DEL".parse::<Command>(), Err(ParseError::BadArguments("DEL")));
        assert_eq!(
            "DEL a b".parse::<Command>(),
            Err(ParseError::BadArguments("DEL"))
        );
    }

    #[test]
    fn get_with_three_arguments_is_rejected() {
        assert_eq!(
            "GET a b c".parse::<Command>(),
            Err(ParseError::BadArguments("GET"))
        );
    }

    #[test]
    fn get_ignores_trailing_spaces() {
        assert_eq!("GET a  ".parse(), Ok(get("a")));
    }

    #[test]
    fn display_bad_arguments_for_each_command() {
        for name in ["SET", "GET", "DEL", "COUNT"] {
            assert_eq!(
                ParseError::BadArguments(name).to_string(),
                format!("wrong arguments for {name}"),
                "command {name}"
            );
        }
    }

    #[test]
    fn display_unknown_command_with_unicode() {
        assert_eq!(
            ParseError::UnknownCommand("é".to_string()).to_string(),
            "unknown command 'é'"
        );
    }

    #[test]
    fn set_value_starts_after_the_single_space_that_follows_the_key() {
        assert_eq!("SET a   b".parse(), Ok(set("a", "  b")));
        assert_eq!("SET a  b c".parse(), Ok(set("a", " b c")));
    }

    #[test]
    fn leading_and_trailing_spaces_of_the_whole_line_are_ignored() {
        assert_eq!("   SET a b".parse(), Ok(set("a", "b")));
        assert_eq!("SET a b   ".parse(), Ok(set("a", "b")));
        assert_eq!("  SET a  b  ".parse(), Ok(set("a", " b")));
    }

    #[test]
    fn trailing_spaces_after_the_key_do_not_make_a_value() {
        assert_eq!(
            "SET a  ".parse::<Command>(),
            Err(ParseError::BadArguments("SET"))
        );
    }
}
