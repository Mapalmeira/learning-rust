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

    fn run_script(script: &str) -> Vec<String> {
        Store::new().run_script(script)
    }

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

    #[test_guard::test]
    fn display_ok() {
        assert_eq!(Response::Ok.to_string(), "OK");
    }

    #[test_guard::test]
    fn display_value() {
        assert_eq!(Response::Value("Ada".to_string()).to_string(), "Ada");
    }

    #[test_guard::test]
    fn display_not_found() {
        assert_eq!(Response::NotFound.to_string(), "(nil)");
    }

    #[test_guard::test]
    fn display_count() {
        assert_eq!(Response::Count(3).to_string(), "3");
    }

    #[test_guard::test]
    fn set_answers_ok() {
        assert_eq!(Store::new().execute(set("a", "1")), Response::Ok);
    }

    #[test_guard::test]
    fn get_returns_a_stored_value() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        assert_eq!(store.execute(get("a")), Response::Value("1".to_string()));
    }

    #[test_guard::test]
    fn get_of_missing_key() {
        assert_eq!(Store::new().execute(get("a")), Response::NotFound);
    }

    #[test_guard::test]
    fn set_replaces_the_previous_value() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        store.execute(set("a", "2"));
        assert_eq!(store.execute(get("a")), Response::Value("2".to_string()));
    }

    #[test_guard::test]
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

    #[test_guard::test]
    fn delete_of_missing_key() {
        assert_eq!(
            Store::new().execute(Command::Delete {
                key: "a".to_string()
            }),
            Response::NotFound
        );
    }

    #[test_guard::test]
    fn count_follows_the_number_of_keys() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        store.execute(set("b", "2"));
        store.execute(set("a", "3"));
        assert_eq!(store.execute(Command::Count), Response::Count(2));
    }

    #[test_guard::test]
    fn run_line_returns_the_response_text() {
        let mut store = Store::new();
        store.run_line("SET a 1");
        assert_eq!(store.run_line("get a"), "1");
    }

    #[test_guard::test]
    fn run_line_reports_parse_errors() {
        assert_eq!(
            Store::new().run_line("FLY away"),
            "ERR unknown command 'FLY'"
        );
    }

    #[test_guard::test]
    fn run_script_returns_one_output_per_command() {
        let script = "SET a 1\nGET a\nCOUNT\nDEL a\nGET a";
        assert_eq!(run_script(script), vec!["OK", "1", "1", "OK", "(nil)"]);
    }

    #[test_guard::test]
    fn run_script_skips_blank_lines() {
        assert_eq!(run_script("\nCOUNT\n  \nCOUNT\n"), vec!["0", "0"]);
    }

    #[test_guard::test]
    fn run_script_continues_after_an_error() {
        assert_eq!(
            run_script("oops\nCOUNT"),
            vec!["ERR unknown command 'oops'", "0"]
        );
    }

    fn del(key: &str) -> Command {
        Command::Delete {
            key: key.to_string(),
        }
    }

    #[test_guard::test]
    fn display_empty_value_is_empty_text() {
        assert_eq!(Response::Value(String::new()).to_string(), "");
    }

    #[test_guard::test]
    fn display_value_is_printed_as_it_is() {
        assert_eq!(
            Response::Value("  Ada  Lovelace é ".to_string()).to_string(),
            "  Ada  Lovelace é "
        );
    }

    #[test_guard::test]
    fn display_count_of_zero_and_of_many() {
        assert_eq!(Response::Count(0).to_string(), "0");
        assert_eq!(Response::Count(1_234_567).to_string(), "1234567");
    }

    #[test_guard::test]
    fn replacing_a_value_answers_ok() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        assert_eq!(store.execute(set("a", "2")), Response::Ok);
    }

    #[test_guard::test]
    fn empty_store_has_no_keys() {
        assert_eq!(Store::new().execute(Command::Count), Response::Count(0));
    }

    #[test_guard::test]
    fn empty_value_is_a_value() {
        let mut store = Store::new();
        store.execute(set("a", ""));
        assert_eq!(
            (store.execute(get("a")), store.execute(Command::Count)),
            (Response::Value(String::new()), Response::Count(1))
        );
    }

    #[test_guard::test]
    fn empty_key_can_be_stored() {
        let mut store = Store::new();
        store.execute(set("", "x"));
        assert_eq!(
            (store.execute(get("")), store.execute(Command::Count)),
            (Response::Value("x".to_string()), Response::Count(1))
        );
    }

    #[test_guard::test]
    fn keys_are_case_sensitive() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        assert_eq!(store.execute(get("A")), Response::NotFound);
    }

    #[test_guard::test]
    fn unicode_keys_and_values_round_trip() {
        let mut store = Store::new();
        store.execute(set("clé", "日本 é"));
        assert_eq!(
            store.execute(get("clé")),
            Response::Value("日本 é".to_string())
        );
    }

    #[test_guard::test]
    fn deleting_twice_finds_nothing_the_second_time() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        assert_eq!(
            (store.execute(del("a")), store.execute(del("a"))),
            (Response::Ok, Response::NotFound)
        );
    }

    #[test_guard::test]
    fn delete_keeps_the_other_keys() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        store.execute(set("b", "2"));
        store.execute(del("a"));
        assert_eq!(
            (store.execute(get("b")), store.execute(Command::Count)),
            (Response::Value("2".to_string()), Response::Count(1))
        );
    }

    #[test_guard::test]
    fn deleting_a_missing_key_keeps_the_count() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        store.execute(del("b"));
        assert_eq!(store.execute(Command::Count), Response::Count(1));
    }

    #[test_guard::test]
    fn count_goes_down_after_a_delete() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        store.execute(set("b", "2"));
        store.execute(del("a"));
        assert_eq!(store.execute(Command::Count), Response::Count(1));
    }

    #[test_guard::test]
    fn a_deleted_key_can_be_set_again() {
        let mut store = Store::new();
        store.execute(set("a", "1"));
        store.execute(del("a"));
        store.execute(set("a", "2"));
        assert_eq!(store.execute(get("a")), Response::Value("2".to_string()));
    }

    #[test_guard::test]
    fn run_line_answers_ok_to_set_and_delete() {
        let mut store = Store::new();
        assert_eq!(store.run_line("SET a 1"), "OK");
        assert_eq!(store.run_line("DEL a"), "OK");
    }

    #[test_guard::test]
    fn run_line_answers_nil_for_missing_keys() {
        let mut store = Store::new();
        assert_eq!(store.run_line("GET a"), "(nil)");
        assert_eq!(store.run_line("DEL a"), "(nil)");
    }

    #[test_guard::test]
    fn run_line_answers_the_count() {
        let mut store = Store::new();
        store.run_line("SET a 1");
        store.run_line("SET b 2");
        assert_eq!(store.run_line("count"), "2");
    }

    #[test_guard::test]
    fn run_line_keeps_spaces_of_the_value() {
        let mut store = Store::new();
        store.run_line("SET name Ada  Lovelace");
        assert_eq!(store.run_line("GET name"), "Ada  Lovelace");
    }

    #[test_guard::test]
    fn run_line_of_a_blank_line_is_an_error() {
        let mut store = Store::new();
        assert_eq!(store.run_line(""), "ERR empty command");
        assert_eq!(store.run_line("   "), "ERR empty command");
    }

    #[test_guard::test]
    fn run_line_reports_wrong_arguments() {
        let mut store = Store::new();
        assert_eq!(store.run_line("get"), "ERR wrong arguments for GET");
        assert_eq!(store.run_line("SET a"), "ERR wrong arguments for SET");
        assert_eq!(store.run_line("COUNT 1"), "ERR wrong arguments for COUNT");
    }

    #[test_guard::test]
    fn run_line_reports_the_unknown_command_as_typed() {
        assert_eq!(
            Store::new().run_line("Fly away"),
            "ERR unknown command 'Fly'"
        );
    }

    #[test_guard::test]
    fn run_line_error_leaves_the_store_unchanged() {
        let mut store = Store::new();
        store.run_line("SET a");
        store.run_line("nonsense a 1");
        assert_eq!(store.run_line("COUNT"), "0");
    }

    #[test_guard::test]
    fn run_script_of_nothing_is_empty() {
        assert_eq!(run_script(""), Vec::<String>::new());
        assert_eq!(run_script(" \n\n  \n"), Vec::<String>::new());
    }

    #[test_guard::test]
    fn run_script_runs_lines_in_order() {
        assert_eq!(run_script("SET a 1\nSET a 2\nGET a"), vec!["OK", "OK", "2"]);
    }

    #[test_guard::test]
    fn run_script_reports_each_error_at_its_place() {
        assert_eq!(
            run_script("GET\nSET a 1\nbad line\nGET a"),
            vec![
                "ERR wrong arguments for GET",
                "OK",
                "ERR unknown command 'bad'",
                "1"
            ]
        );
    }

    #[test_guard::test]
    fn run_script_accepts_indented_lines_and_a_final_newline() {
        assert_eq!(run_script("  SET a 1  \n  GET a\n"), vec!["OK", "1"]);
    }

    #[test_guard::test]
    fn run_script_keeps_the_state_between_calls() {
        let (second, line) = {
            let mut store = Store::new();
            store.run_script("SET a 1");
            (store.run_script("GET a\nCOUNT"), store.run_line("GET a"))
        };
        assert_eq!(second, vec!["1", "1"]);
        assert_eq!(line, "1");
    }
}
