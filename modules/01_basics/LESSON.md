# Module 1: Basics

Rust is compiled to native code like Go, statically typed like Java and Go, and has no garbage collector and no runtime.
This module covers the everyday syntax: variables, types, functions and control flow.
Most of it will feel familiar. The differences are small but they set the tone for the rest of the course.

## The tools

`cargo` is Rust's build tool and package manager. It plays the role of `go build`, `pip` and `mvn` at once.

```bash
cargo new hello      # create a project
cargo run            # compile and run it
cargo test           # run the tests
cargo build --release  # optimized build
```

## Variables are immutable by default

In Python and Java a variable can be reassigned unless you say otherwise. Rust reverses that default.
A binding made with `let` cannot change. Add `mut` to allow it. The reason is readability: when you see a `let` without `mut`, you know the value never changes below that line.

```rust
fn main() {
    let x = 5;
    let mut y = 5;
    y += 1;
    let x = x * 2; // shadowing: a new variable that reuses the name x
    println!("{x} {y}");
}
```

The program prints `10 6`. Shadowing creates a fresh variable, so it can even change the type (`let x = x.to_string();`).
Assigning to an immutable variable is a compile error:

```rust,compile_fail
fn main() {
    let x = 5;
    x = 6;
}
```

Constants use `const`, need an explicit type and are evaluated at compile time: `const MAX_USERS: u32 = 100;`.

## Types

Rust has these scalar types:

- Signed integers `i8 i16 i32 i64 i128 isize` and unsigned integers `u8 u16 u32 u64 u128 usize`. The default is `i32`. `usize` is the size of a pointer and the type of indexes and lengths.
- Floats `f32` and `f64` (the default).
- `bool`, and `char`, which is a four-byte Unicode scalar value written with single quotes.

Compound types are tuples, such as `(i32, f64)`, and fixed-size arrays, such as `[i32; 3]`.
Growable lists are `Vec<T>`, which module 5 covers.

```rust
fn main() {
    let point: (i32, f64) = (3, 4.5);
    let (x, y) = point; // destructuring
    let days = [31, 28, 31]; // type [i32; 3]
    println!("{x} {y} {} {}", point.0, days[1]);
    println!("{:?} {}", days, days.len());
}
```

Destructuring also works in an assignment, which lets you update two variables at once without a temporary. The right side is computed completely before anything is assigned:

```rust
fn main() {
    let (mut a, mut b) = (1, 2);
    (a, b) = (b, a + b); // a becomes 2 and b becomes 3
    println!("{a} {b}");
}
```

`{}` prints a value for humans and `{:?}` prints a debugging form. Both work inside `println!`, which is a macro (names ending in `!` are macros).

### No implicit conversions

Go also refuses to mix `int` and `int64`, and Rust is just as strict. You choose the conversion explicitly:

```rust
fn main() {
    let big: i64 = 3_000_000_000;
    let truncated = big as i32; // `as` cuts bits silently
    let checked = i32::try_from(big); // fails when the value does not fit
    let widened = i64::from(7_i32); // lossless conversions use `from`
    println!("{truncated} {checked:?} {widened}");
}
```

Prefer `from` and `try_from` over `as`, because `as` hides data loss.

### Overflow

In a debug build, `255_u8 + 1` panics. In a release build it wraps around to 0.
When overflow is possible, say what you want:

```rust
fn main() {
    let a: u8 = 250;
    println!("{:?} {} {}", a.checked_add(10), a.wrapping_add(10), a.saturating_add(10));
}
```

This prints `None 4 255`: `checked_add` returns `None` on overflow, `wrapping_add` wraps and `saturating_add` stops at the maximum.

## Functions and expressions

A function declares the types of its parameters and of its result.
Rust is an expression-based language: almost everything produces a value, and the last expression of a block is the block's value.
That is why a function ends without `return` and without a semicolon:

```rust
fn square(n: i32) -> i32 {
    n * n // no semicolon: this expression is the result
}

fn main() {
    let label = if square(3) > 8 { "big" } else { "small" };
    println!("{label}");
}
```

Notice that `if` is an expression too, which replaces the ternary operator `?:`.
A semicolon turns an expression into a statement that produces no value, so adding one to the last line is an error:

```rust,compile_fail
fn square(n: i32) -> i32 {
    n * n;
}

fn main() {
    square(2);
}
```

Use `return` only for early exits.

## Control flow

`if` conditions need no parentheses and must be a `bool`. Rust has no "truthy" values:

```rust,compile_fail
fn main() {
    if 1 {
        println!("yes");
    }
}
```

There are three loops. `for` iterates over a range or any collection, `while` checks a condition, and `loop` runs until `break`. A `loop` can return a value through `break`:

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

## Exercises

Each exercise has its own file in [`src/`](src/), named `exNN_<name>.rs`, with its tests at the bottom. Run them all with `cargo test -p basics`, or one exercise with a filter such as `cargo test -p basics ex02`. The first five exercises cover this lesson, from easy to harder:

1. `celsius_to_fahrenheit` practises float arithmetic. Watch the literals: `9` and `9.0` are different types.
2. `fizzbuzz` practises `if` as an expression and `to_string`.
3. `fibonacci` practises `let mut`, tuples and a `for` loop over a range.
4. `is_prime` practises `while` and explicit numeric conversion with `as`.
5. `collatz_steps` practises shadowing, `assert!` and a loop with a changing state.

### Review exercises

Exercises 6 to 15 practise this lesson again together with ideas from the earlier modules, so that they stay fresh. Each doc comment says which earlier exercise or module it reviews.

- [`ex06_sum_of_digits.rs`](src/ex06_sum_of_digits.rs): Adds up the digits of a number with `%` and `/`.
- [`ex07_factorial.rs`](src/ex07_factorial.rs): A `for` loop with an accumulator and a panic for inputs that overflow.
- [`ex08_gcd.rs`](src/ex08_gcd.rs): Euclid's algorithm with tuple assignment.
- [`ex09_is_leap_year.rs`](src/ex09_is_leap_year.rs): One boolean expression with `&&`, `||` and `!`.
- [`ex10_letter_grade.rs`](src/ex10_letter_grade.rs): `match` on inclusive ranges, returning a `char`.
- [`ex11_power.rs`](src/ex11_power.rs): Repeated multiplication in a loop.
- [`ex12_min_max.rs`](src/ex12_min_max.rs): Returns two values at once in a tuple.
- [`ex13_is_palindrome_number.rs`](src/ex13_is_palindrome_number.rs): Reverses digits in a wider integer type.
- [`ex14_triangle_kind.rs`](src/ex14_triangle_kind.rs): Chained `if`/`else` expressions and overflow-safe addition.
- [`ex15_sum_of_multiples.rs`](src/ex15_sum_of_multiples.rs): The FizzBuzz tests again, inside a loop with an accumulator.

Start each one by reading its tests, which state the expected behaviour as examples.

## Further reading

The Rust Book, chapters 1 and 3.
