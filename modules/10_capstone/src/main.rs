//! An interactive key-value shell built on the `capstone` library.
//!
//! It reads one command per line from standard input and prints one answer per command.
//! Run `capstone --help` for the list of commands.

use std::io::{self, BufRead};
use std::process::ExitCode;

use capstone::Store;

const USAGE: &str = "\
Usage: capstone [--help]

Reads commands from standard input, one per line, and prints one answer per command.
Blank lines are ignored.

Commands (names are case-insensitive):
  SET <key> <value>   store a value; the value may contain spaces
  GET <key>           print the value, or (nil) when the key is missing
  DEL <key>           remove a key; prints OK, or (nil) when the key is missing
  COUNT               print the number of keys";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        None => {}
        Some("--help") | Some("-h") => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Some(other) => {
            eprintln!("error: unexpected argument '{other}'\n\n{USAGE}");
            return ExitCode::FAILURE;
        }
    }

    let mut store = Store::new();
    for line in io::stdin().lock().lines() {
        let line = match line {
            Ok(line) => line,
            Err(error) => {
                eprintln!("error: cannot read standard input: {error}");
                return ExitCode::FAILURE;
            }
        };
        if !line.trim().is_empty() {
            println!("{}", store.run_line(&line));
        }
    }
    ExitCode::SUCCESS
}
