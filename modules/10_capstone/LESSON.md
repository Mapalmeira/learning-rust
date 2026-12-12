# Module 10: Capstone, a key-value shell

This module joins everything into one small program. It is a miniature version of a store like Redis: you type commands such as `SET name Ada`, and the program answers.

```text
SET name Ada Lovelace    ->  OK
GET name                 ->  Ada Lovelace
COUNT                    ->  1
DEL name                 ->  OK
GET name                 ->  (nil)
FLY away                 ->  ERR unknown command 'FLY'
```

## Packages, crates and modules

Until now each exercise was one file. Real projects split code into modules. This capstone shows the layout.

A *package* is what Cargo builds: a `Cargo.toml` and its sources. A *crate* is one compilation unit, either a library (`src/lib.rs`) or a binary (`src/main.rs`). This package has both.
The library holds the logic and is tested by `cargo test`. The binary is a thin shell that reads input and prints output. Keeping logic in a library is the habit that makes programs testable.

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

In `lib.rs`, `pub use command::{Command, ParseError};` re-exports names, so users of the crate write `capstone::Command` and do not need to know the internal file layout.

## The design

The program has three layers, each with one job:

1. `command.rs` converts a line of text into a `Command` value or a `ParseError`. This is *parsing*.
2. `store.rs` holds a `HashMap` and executes a `Command`, answering with a `Response`. This is *logic*.
3. `main.rs` reads lines, calls `Store::run_line` and prints the result. This is *input and output*, and it is already written for you.

Separating the layers keeps each easy to test. The parser tests need no store, and the store tests build commands directly without parsing text.

## A new trait: `FromStr`

`FromStr` is the standard trait for types that can be parsed from text. Once you implement it, `line.parse::<Command>()` works, the same way `"42".parse::<i32>()` does:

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

## Exercises

Run `cargo test -p capstone`. The exercises are spread over two files. Do them in this order, because later tests rely on earlier code:

1. In [`src/command.rs`](src/command.rs), implement `Display` for `ParseError`.
2. In the same file, implement `FromStr` for `Command`. Take your time with the argument rules. The tests list every case.
3. In [`src/store.rs`](src/store.rs), implement `Display` for `Response`.
4. Implement `Store::execute`, a `match` over the four commands.
5. Implement `Store::run_line`, which ties parsing and execution together.
6. Implement `Store::run_script`, which runs many lines.

### Review exercises

The directory [`src/practice/`](src/practice/) holds exercises 7 to 18, one per file. Each one mixes ideas from several modules around the theme of this project. They do not depend on `command` or `store`, so you can do them before or after the project. Run them with `cargo test -p capstone practice`, or one at a time with a filter such as `cargo test -p capstone ex11`.

- [`ex07_parse_duration.rs`](src/practice/ex07_parse_duration.rs): A character-by-character parser with an error enum and `Display`.
- [`ex08_inventory.rs`](src/practice/ex08_inventory.rs): A `BTreeMap`-backed struct whose methods return `Result`s with explanations.
- [`ex09_recent_list.rs`](src/practice/ex09_recent_list.rs): A bounded most-recently-used list on a `VecDeque`.
- [`ex10_tokenize.rs`](src/practice/ex10_tokenize.rs): A lexer that produces an enum per token, using `peekable`.
- [`ex11_eval_rpn.rs`](src/practice/ex11_eval_rpn.rs): Module 3's stack machine again, with the error handling of module 4.
- [`ex12_storage_trait.rs`](src/practice/ex12_storage_trait.rs): A trait with a default method and a generic wrapper struct.
- [`ex13_keys_with_prefix.rs`](src/practice/ex13_keys_with_prefix.rs): Borrowed keys from a `BTreeMap` range, with lifetimes.
- [`ex14_undo_store.rs`](src/practice/ex14_undo_store.rs): A store with an undo history kept in a `Vec`.
- [`ex15_shared_store.rs`](src/practice/ex15_shared_store.rs): A store shared by handles through `Rc<RefCell<_>>`.
- [`ex16_thread_safe_store.rs`](src/practice/ex16_thread_safe_store.rs): The same idea with `Arc<Mutex<_>>`, used from many threads.
- [`ex17_parse_table.rs`](src/practice/ex17_parse_table.rs): Line-numbered parse errors, with slice patterns.
- [`ex18_histogram.rs`](src/practice/ex18_histogram.rs): `Display` for a bar chart, with padded formatting.

When all tests pass, try the real program:

```bash
cargo run -p capstone
```

Type commands and press Enter, or pipe a script into it:

```bash
printf 'SET a 1\nGET a\nCOUNT\n' | cargo run -q -p capstone
```

`cargo run -p capstone -- --help` prints the command list. The `--` separates Cargo's options from the program's own.

## Extensions

These are optional. Each one stretches one area of the course.

- Add an `INCR <key>` command that adds one to a numeric value. It needs a new error case when the stored text is not a number (module 4).
- Make `Store` save its data to a file on exit and load it on start, using `std::fs` and a `Result`-based API (modules 4 and 5).
- Make the store accept `GET` with several keys at once, and return a `Vec` of responses (modules 3 and 5).
- Serve the store over TCP with `std::net::TcpListener`, one thread per client and an `Arc<Mutex<Store>>` (module 9).
- Write integration tests in a `tests/` directory that run the compiled binary.

## What next

You now know the core of Rust. These are the natural next topics:

- `serde` for reading and writing JSON and other formats, and `clap` for command-line parsing.
- `async`/`await` with `tokio` for network services.
- Macros (`macro_rules!`) and procedural macros.
- `unsafe` Rust and foreign function interfaces, for the cases the compiler cannot verify.
- A real project: a web service with `axum`, or a command-line tool with `clap`.

Read the second half of the Rust Book, and read other people's code. The standard library source is clear and well documented.

## Further reading

The Rust Book, chapters 7 (packages and modules), 11 (testing) and 12 (a command-line project).
