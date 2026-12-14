# Module 4: Error handling

A program must cope with failures such as bad input, missing files and dropped connections, and languages differ considerably in how they report them.

Python and Java use exceptions: a failure jumps up the call stack until some caller catches it, so a function's signature rarely says what can be thrown (Java's checked exceptions try to, with mixed success).
Go instead returns an `error` next to the value and the caller checks `if err != nil`, which is explicit but lets the caller ignore the error without any complaint from the compiler.
Rust follows the explicit approach of Go and has the compiler enforce it; the language has no exceptions.

## `Result`

A function that can fail returns `Result<T, E>`, an enum with two variants: `Ok(T)` holds the success value and `Err(E)` holds the error.

```rust,ignore
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

The value inside an `Ok` cannot be reached without handling the error case, and the compiler warns when a `Result` is dropped unused. The error case is handled with `match` or with helper methods.

## The `?` operator

Go code repeats `if err != nil { return err }` after every call, and Rust folds that pattern into one character: `expression?` unwraps an `Ok`, or returns the `Err` from the current function.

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
The `?` operator works only in functions whose return type can carry the error, that is, `Result` when applied to a `Result` and `Option` when applied to an `Option`.

## Panics

Some failures are bugs rather than expected conditions, for example an index out of range, an integer overflow in debug mode or a violated invariant.
Rust handles these with `panic!`, which stops the thread (and normally the program) with a message.

`unwrap()` and `expect("message")` turn an `Err` or `None` into a panic. They are acceptable in tests, in examples and when failure is impossible, but real code should prefer `?`, `match` or a default value:

```rust
fn main() {
    let n: i32 = "42".parse().unwrap();
    let m: i32 = "oops".parse().unwrap_or(0);
    println!("{n} {m}");
}
```

A good rule is to return a `Result` when the caller can reasonably recover and to panic when the failure reveals a bug in the program.

## Custom error types

Real programs combine several kinds of failure, and the usual pattern for representing them is an enum with one variant per source, together with implementations of three traits:

- `Display` produces the message for users,
- `Error` marks the type as an error (an empty `impl` is enough),
- `From` converts a lower-level error into the custom one, which makes `?` convert automatically.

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

The two `?` operators handle different error types, yet both compile, because each `From` implementation tells the compiler how to convert. The `#[derive(Debug)]` line is required, since the `Error` trait demands both `Debug` and `Display`.

Writing this boilerplate by hand is the best way to learn it, and libraries such as `thiserror` can generate it once it is familiar.

## Quick and flexible: `Box<dyn Error>`

Small programs and `main` can use `Box<dyn Error>` as the error type, because any error converts into it with `?`:

```rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "12".parse()?;
    println!("{n}");
    Ok(())
}
```

If `main` returns `Err`, the program prints the error and exits with a failure code.
Enums suit libraries, whose callers often want to match on the cause, whereas `Box<dyn Error>` suits applications, which usually only report the error.

## Further reading

The Rust Book, chapter 9.
