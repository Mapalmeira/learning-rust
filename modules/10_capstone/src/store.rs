//! The key-value store and the text responses it produces.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

use std::collections::HashMap;
use std::fmt;

use crate::command::Command;

/// The outcome of executing a command.
#[derive(Debug, Clone, PartialEq)]
pub enum Response {
    /// The command succeeded and has nothing to report.
    Ok,
    /// A value that was read.
    Value(String),
    /// The key does not exist.
    NotFound,
    /// The number of stored keys.
    Count(usize),
}

/// Exercise 3. Prints a response as text: `OK`, the value itself, `(nil)` or the number.
impl fmt::Display for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// A map from text keys to text values.
#[derive(Debug, Default)]
pub struct Store {
    data: HashMap<String, String>,
}

impl Store {
    /// Creates an empty store.
    pub fn new() -> Self {
        Store {
            data: HashMap::new(),
        }
    }

    /// Exercise 4. Executes `command` and returns its response.
    ///
    /// `Set` stores the value and answers `Ok`, replacing any previous value.
    /// `Get` answers `Value`, or `NotFound` for a missing key.
    /// `Delete` answers `Ok` when the key existed and `NotFound` otherwise.
    /// `Count` answers the number of keys.
    pub fn execute(&mut self, command: Command) -> Response {
        todo!()
    }

    /// Exercise 5. Parses and executes one line, and returns the text to show to the user.
    ///
    /// A valid command gives the text of its response.
    /// An invalid line gives `ERR ` followed by the parse error, for example `ERR unknown command 'Fly'`.
    pub fn run_line(&mut self, line: &str) -> String {
        todo!()
    }

    /// Exercise 6. Runs every non-blank line of `script` in order and returns one output per line.
    ///
    /// Blank lines produce no output.
    pub fn run_script(&mut self, script: &str) -> Vec<String> {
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

    fn get(key: &str) -> Command {
        Command::Get {
            key: key.to_string(),
        }
    }

    #[test]
    fn display_ok() {
        assert_eq!(Response::Ok.to_string(), "OK");
    }

    #[test]
    fn display_value() {
        assert_eq!(Response::Value("Ada".to_string()).to_string(), "Ada");
    }

    #[test]
    fn display_not_found() {
        assert_eq!(Response::NotFound.to_string(), "(nil)");
    }

    #[test]
    fn display_count() {
        assert_eq!(Response::Count(3).to_string(), "3");
    }

    #[test]
    fn set_answers_ok() {
        assert_eq!(Store::new().execute(set("a", "1")), Response::Ok);
    }

    #[test]
    fn get_returns_a_stored_value() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        assert_eq!(store.execute(get("a")), Response::Value("1".to_string()));
    }

    #[test]
    fn get_of_missing_key() {
        assert_eq!(Store::new().execute(get("a")), Response::NotFound);
    }

    #[test]
    fn set_replaces_the_previous_value() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        store.execute(set("a", "2"));
        assert_eq!(store.execute(get("a")), Response::Value("2".to_string()));
    }

    #[test]
    fn delete_removes_an_existing_key() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        let answer = store.execute(Command::Delete {
            key: "a".to_string(),
        });
        assert_eq!(
            (answer, store.execute(get("a"))),
            (Response::Ok, Response::NotFound)
        );
    }

    #[test]
    fn delete_of_missing_key() {
        assert_eq!(
            Store::new().execute(Command::Delete {
                key: "a".to_string()
            }),
            Response::NotFound
        );
    }

    #[test]
    fn count_follows_the_number_of_keys() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        store.execute(set("b", "2"));
        store.execute(set("a", "3"));
        assert_eq!(store.execute(Command::Count), Response::Count(2));
    }

    #[test]
    fn run_line_returns_the_response_text() {
        let mut store = Store::new();
        store.run_line("SET a 1");
        assert_eq!(store.run_line("get a"), "1");
    }

    #[test]
    fn run_line_reports_parse_errors() {
        assert_eq!(
            Store::new().run_line("FLY away"),
            "ERR unknown command 'FLY'"
        );
    }

    #[test]
    fn run_script_returns_one_output_per_command() {
        let script = "SET a 1\nGET a\nCOUNT\nDEL a\nGET a";
        assert_eq!(
            Store::new().run_script(script),
            vec!["OK", "1", "1", "OK", "(nil)"]
        );
    }

    #[test]
    fn run_script_skips_blank_lines() {
        assert_eq!(
            Store::new().run_script("\nCOUNT\n  \nCOUNT\n"),
            vec!["0", "0"]
        );
    }

    #[test]
    fn run_script_continues_after_an_error() {
        assert_eq!(
            Store::new().run_script("oops\nCOUNT"),
            vec!["ERR unknown command 'oops'", "0"]
        );
    }
}
