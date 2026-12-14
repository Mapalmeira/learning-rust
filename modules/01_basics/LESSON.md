# Module 1: Basics

Rust is compiled to native code like Go and statically typed like Java and Go, but it has neither a garbage collector nor a runtime.
This module covers the everyday syntax: variables, types, functions and control flow.
Most of it is familiar to programmers of those languages, and the few differences, although small, set the tone for the rest of the course.

## The tools

`cargo` is Rust's build tool and package manager, and it covers the roles of `go build`, `pip` and `mvn` at once.

```bash
cargo new hello      # create a project
cargo run            # compile and run it
cargo test           # run the tests
cargo build --release  # optimized build
```

## Variables are immutable by default

In Python a variable can always be reassigned, and in Java it can be unless it is declared `final`. Rust reverses that default: a binding made with `let` cannot change unless it is declared with `mut`.
The reason is readability, since a `let` without `mut` guarantees that the value stays the same for the rest of its scope.

```rust
fn main() {
    let x = 5;
    let mut y = 5;
    y += 1;
    let x = x * 2; // shadowing: a new variable that reuses the name x
    println!("{x} {y}");
}
```

The program prints `10 6`. Shadowing creates a fresh variable, so it can even change the type (`let x = x.to_string();`), whereas assigning to an immutable variable is a compile error:

```rust,compile_fail
fn main() {
    let x = 5;
    x = 6;
}
```

Constants are declared with `const`, require an explicit type and are evaluated at compile time: `const MAX_USERS: u32 = 100;`.

## Types

Rust has these scalar types:

- Signed integers `i8 i16 i32 i64 i128 isize` and unsigned integers `u8 u16 u32 u64 u128 usize`. The default is `i32`, and `usize` has the size of a pointer and is the type of indexes and lengths.
- Floats `f32` and `f64`, the latter being the default.
- `bool`, and `char`, which is a four-byte Unicode scalar value written with single quotes.

Compound types include tuples, such as `(i32, f64)`, and fixed-size arrays, such as `[i32; 3]`.
Growable lists are provided by `Vec<T>`, which module 5 covers.

```rust
fn main() {
    let point: (i32, f64) = (3, 4.5);
    let (x, y) = point; // destructuring
    let days = [31, 28, 31]; // type [i32; 3]
    println!("{x} {y} {} {}", point.0, days[1]);
    println!("{:?} {}", days, days.len());
}
```

Destructuring also works in an assignment, which updates two variables at once without a temporary because the right side is computed completely before anything is assigned:

```rust
fn main() {
    let (mut a, mut b) = (1, 2);
    (a, b) = (b, a + b); // a becomes 2 and b becomes 3
    println!("{a} {b}");
}
```

Inside `println!`, which is a macro (names ending in `!` are macros), `{}` prints a value in a form meant for humans and `{:?}` prints a debugging form.

### No implicit conversions

Go refuses to mix `int` and `int64`, and Rust is equally strict, so every conversion between numeric types is written explicitly:

```rust
fn main() {
    let big: i64 = 3_000_000_000;
    let truncated = big as i32; // `as` cuts bits silently
    let checked = i32::try_from(big); // fails when the value does not fit
    let widened = i64::from(7_i32); // lossless conversions use `from`
    println!("{truncated} {checked:?} {widened}");
}
```

`from` and `try_from` are preferable to `as`, because `as` hides data loss.

### Overflow

Integer overflow behaves differently by build mode: `255_u8 + 1` panics in a debug build and wraps around to 0 in a release build.
Code in which overflow is possible should therefore state the intended behaviour through a dedicated method:

```rust
fn main() {
    let a: u8 = 250;
    println!("{:?} {} {}", a.checked_add(10), a.wrapping_add(10), a.saturating_add(10));
}
```

This prints `None 4 255`, because `checked_add` returns `None` on overflow, `wrapping_add` wraps around and `saturating_add` stops at the maximum.

## Functions and expressions

A function declares the types of its parameters and of its result.
Rust is an expression-based language, in which almost everything produces a value and the last expression of a block is the value of the block, so a function can end without `return` and without a semicolon:

```rust
fn square(n: i32) -> i32 {
    n * n // no semicolon: this expression is the result
}

fn main() {
    let label = if square(3) > 8 { "big" } else { "small" };
    println!("{label}");
}
```

Since `if` is an expression too, it replaces the ternary operator `?:`.
A semicolon turns an expression into a statement that produces no value, so adding one to the last line of the function body is an error:

```rust,compile_fail
fn square(n: i32) -> i32 {
    n * n;
}

fn main() {
    square(2);
}
```

The `return` keyword is therefore reserved for early exits.

## Control flow

The condition of an `if` needs no parentheses and must be a `bool`, because Rust has no "truthy" values:

```rust,compile_fail
fn main() {
    if 1 {
        println!("yes");
    }
}
```

Rust has three loops: `for` iterates over a range or any collection, `while` repeats as long as a condition holds, and `loop` runs until a `break`, which can also carry the value of the loop expression:

```rust
fn main() {
    let mut total = 0;
    for i in 1..=5 {
        total += i; // 1..=5 includes 5; 1..5 would stop at 4
    }
    let first_above_twenty = loop {
        total += 1;
        if total > 20 {
            break total;
        }
    };
    println!("{total} {first_above_twenty}");
}
```

Loops can be labelled (`'outer: for ...`) so that `break 'outer` leaves several levels at once.

## Further reading

The Rust Book, chapters 1 and 3.
