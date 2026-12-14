# Module 10: Capstone, a key-value shell

This module joins the previous ones into one small program, a miniature version of a store such as Redis. The program reads commands such as `SET name Ada` and answers each of them.

```text
SET name Ada Lovelace    ->  OK
GET name                 ->  Ada Lovelace
COUNT                    ->  1
DEL name                 ->  OK
GET name                 ->  (nil)
FLY away                 ->  ERR unknown command 'FLY'
```

## Packages, crates and modules

The earlier modules kept each piece of code in a single file, whereas real projects split code into modules, and this capstone shows the usual layout.

A *package* is what Cargo builds: a `Cargo.toml` and its sources. A *crate* is one compilation unit, either a library (`src/lib.rs`) or a binary (`src/main.rs`), and this package contains both. The library holds the logic and is tested by `cargo test`, while the binary is a thin shell that reads input and prints output. Keeping the logic in a library makes a program testable, because tests can call it directly without starting the binary.

A *module* groups items under a name. `mod command;` in `lib.rs` tells the compiler to load `src/command.rs`. Items are private to their module until marked `pub`, and `use` brings a name into scope:

```rust
mod shapes {
    pub struct Square {
        pub side: f64,
    }

    pub fn unit() -> Square {
        Square { side: 1.0 }
    }

    fn secret() {} // private: invisible outside `shapes`
}

use shapes::unit;

fn main() {
    println!("{}", unit().side);
}
```

In `lib.rs`, `pub use command::{Command, ParseError};` re-exports these names, so that users of the crate write `capstone::Command` without knowing the internal file layout.

## The design

The program has three layers, each with one job:

1. `command.rs` converts a line of text into a `Command` value or a `ParseError` (*parsing*).
2. `store.rs` holds a `HashMap` and executes a `Command`, answering with a `Response` (*logic*).
3. `main.rs` reads lines, calls `Store::run_line` and prints the result (*input and output*). This file is already complete.

Separating the layers keeps each one easy to test: the parser tests need no store, and the store tests build commands directly instead of parsing text.

## A new trait: `FromStr`

`FromStr` is the standard trait for types that can be parsed from text. Once a type implements it, `line.parse::<Command>()` works in the same way as `"42".parse::<i32>()`:

```rust
use std::str::FromStr;

struct Celsius(f64);

impl FromStr for Celsius {
    type Err = std::num::ParseFloatError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Celsius(text.trim_end_matches('C').parse()?))
    }
}

fn main() {
    let temperature: Celsius = "21.5C".parse().unwrap();
    println!("{}", temperature.0);
}
```

## Running the shell

Once all tests pass, the program can be run with `cargo run -p capstone`:

```bash
cargo run -p capstone
```

It reads commands from standard input, either typed and confirmed with Enter or piped in as a script:

```bash
printf 'SET a 1\nGET a\nCOUNT\n' | cargo run -q -p capstone
```

`cargo run -p capstone -- --help` prints the command list, where `--` separates Cargo's own options from those of the program.

## Extensions

The following extensions are optional, and each one stretches one area of the course.

- Add an `INCR <key>` command that adds one to a numeric value. It needs a new error case when the stored text is not a number (module 4).
- Make `Store` save its data to a file on exit and load it on start, using `std::fs` and a `Result`-based API (modules 4 and 5).
- Make the store accept `GET` with several keys at once, and return a `Vec` of responses (modules 3 and 5).
- Serve the store over TCP with `std::net::TcpListener`, one thread per client and an `Arc<Mutex<Store>>` (module 9).
- Write integration tests in a `tests/` directory that run the compiled binary.

## What next

With the core of Rust covered, the natural next topics are the following:

- `serde` for reading and writing JSON and other formats, and `clap` for command-line parsing.
- `async`/`await` with `tokio` for network services.
- Macros (`macro_rules!`) and procedural macros.
- `unsafe` Rust and foreign function interfaces, for the cases the compiler cannot verify.
- A real project: a web service with `axum`, or a command-line tool with `clap`.

Beyond these topics, the second half of the Rust Book and the code of other projects are good sources of practice. The standard library source is particularly clear and well documented.

## Further reading

The Rust Book, chapters 7 (packages and modules), 11 (testing) and 12 (a command-line project).
