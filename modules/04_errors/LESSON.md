# Module 4: Error handling

A program must cope with failures: bad input, missing files, dropped connections. Languages differ a lot in how they report them.

Python and Java use exceptions. A failure jumps up the call stack until someone catches it, and a function's signature rarely says what can be thrown (Java's checked exceptions try, with mixed success).
Go returns an `error` next to the value and the caller checks `if err != nil`. That is explicit, but the compiler lets you ignore the error.

Rust takes the explicit route of Go and makes the compiler enforce it. It has no exceptions.

## `Result`

A function that can fail returns `Result<T, E>`, an enum with two variants: `Ok(T)` holds the success value and `Err(E)` holds the error.

```rust,ignore
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

You cannot reach the value without handling the error case, and the compiler warns when you drop a `Result` unused. You can handle it with `match`, or with helper methods.

## The `?` operator

Go programmers write `if err != nil { return err }` after every call. Rust folds that into one character. `expression?` unwraps an `Ok`, or returns the `Err` from the current function:

```rust
use std::num::ParseIntError;

fn double(text: &str) -> Result<i32, ParseIntError> {
    let n: i32 = text.parse()?; // returns early when parsing fails
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double("21"));
    println!("{:?}", double("x"));
}
```

The program prints `Ok(42)` and then `Err(ParseIntError { kind: InvalidDigit })`.
The `?` operator works only in functions whose return type can carry the error: `Result` for a `Result`, `Option` for an `Option`.

## Panics

Some failures are bugs rather than expected conditions: an index out of range, an integer overflow in debug mode, a violated invariant.
Rust handles these with `panic!`, which stops the thread (and normally the program) with a message.

`unwrap()` and `expect("message")` turn an `Err` or `None` into a panic. They are fine in tests, in examples and when failure is impossible. In real code, prefer `?`, `match` or a default value:

```rust
fn main() {
    let n: i32 = "42".parse().unwrap();
    let m: i32 = "oops".parse().unwrap_or(0);
    println!("{n} {m}");
}
```

A good rule: if the caller can reasonably recover, return a `Result`. If the program has a bug, panic.

## Custom error types

Real programs combine several kinds of failure. The usual pattern is an enum with one variant per source, and implementations of three traits:

- `Display` produces the message for users,
- `Error` marks the type as an error (an empty `impl` is enough),
- `From` converts a lower-level error into yours, which makes `?` convert automatically.

```rust
use std::error::Error;
use std::fmt;
use std::fs;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Io(std::io::Error),
    Number(ParseIntError),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io(e) => write!(f, "cannot read file: {e}"),
            ConfigError::Number(e) => write!(f, "invalid number: {e}"),
        }
    }
}

impl Error for ConfigError {}

impl From<std::io::Error> for ConfigError {
    fn from(e: std::io::Error) -> Self {
        ConfigError::Io(e)
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::Number(e)
    }
}

fn read_port(path: &str) -> Result<u16, ConfigError> {
    let text = fs::read_to_string(path)?; // io::Error becomes ConfigError
    Ok(text.trim().parse()?) // ParseIntError becomes ConfigError
}

fn main() {
    match read_port("/definitely/missing.txt") {
        Ok(port) => println!("port {port}"),
        Err(e) => println!("error: {e}"),
    }
}
```

The two `?` operators have different error types, yet both compile, because each `From` impl tells the compiler how to convert.
The `#[derive(Debug)]` line is required: `Error` needs `Debug` and `Display`.

Writing this boilerplate by hand is the best way to learn it. Libraries such as `thiserror` generate it later.

## Quick and flexible: `Box<dyn Error>`

For small programs and `main`, you can use `Box<dyn Error>` as the error type. Any error converts into it with `?`:

```rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "12".parse()?;
    println!("{n}");
    Ok(())
}
```

If `main` returns `Err`, the program prints the error and exits with a failure code.
Use enums for libraries, where callers want to match on the cause, and `Box<dyn Error>` for applications.

## Exercises

Each exercise has its own file in [`src/`](src/), named `exNN_<name>.rs`, with its tests at the bottom. Run them all with `cargo test -p errors`, or one exercise with a filter such as `cargo test -p errors ex02`.

1. `parse_age` converts text to a number and reports three different failures. Use `match` on the parse result.
2. `Display` for `AgeError` writes a message for each variant.
3. `sum_numbers` adds numbers and propagates the first parse failure with `?`.
4. `From<ParseIntError>` for `PointError` is the glue that makes `?` convert errors.
5. `parse_point` combines `split_once`, `ok_or` and `?`, using the `From` impl from the previous exercise.

### Review exercises

Exercises 6 to 15 practise this lesson again together with ideas from the earlier modules, so that they stay fresh. Each doc comment says which earlier exercise or module it reviews.

- [`ex06_parse_bool.rs`](src/ex06_parse_bool.rs): `Result<bool, String>` and a `match` with several patterns per arm.
- [`ex07_checked_divide.rs`](src/ex07_checked_divide.rs): An error enum with two causes and its `Display`.
- [`ex08_parse_temperature.rs`](src/ex08_parse_temperature.rs): `strip_suffix`, `map_err` and module 1's conversion.
- [`ex09_average.rs`](src/ex09_average.rs): `From` and `?` together, plus an error for empty input.
- [`ex10_parse_hex_color.rs`](src/ex10_parse_hex_color.rs): Slicing, `from_str_radix` and a struct built from parsed parts.
- [`ex11_account_errors.rs`](src/ex11_account_errors.rs): Methods that return `Result`, with an error variant that holds data.
- [`ex12_parse_key_value.rs`](src/ex12_parse_key_value.rs): Returns borrowed slices inside a `Result`.
- [`ex13_parse_all.rs`](src/ex13_parse_all.rs): Builds a `Vec` in a loop, stopping at the first error with `?`.
- [`ex14_get_at.rs`](src/ex14_get_at.rs): `Option` to `Result` with `ok_or_else`.
- [`ex15_parse_time.rs`](src/ex15_parse_time.rs): `From`, `?` and a range check after parsing.

## Further reading

The Rust Book, chapter 9.
