# Module 3: Structs, enums and pattern matching

This module is about modelling data. Rust has no classes and no inheritance.
It has structs for data that belongs together, enums for data that can be one of several shapes, and `match` to take both apart safely.

## Structs and methods

A struct groups named fields, like a Go struct, a Java record or a Python dataclass.
Methods live in a separate `impl` block. The first parameter says how a method uses the value:

- `&self` reads it,
- `&mut self` changes it,
- `self` consumes it (module 2 explains why that matters).

A function inside `impl` without `self` is an associated function. It is called with `::`, and by convention `new` creates a value:

```rust
#[derive(Debug)]
struct User {
    name: String,
    age: u32,
}

impl User {
    fn new(name: &str, age: u32) -> Self {
        User { name: name.to_string(), age } // `age` is shorthand for `age: age`
    }

    fn greeting(&self) -> String {
        format!("Hi, {}!", self.name)
    }

    fn birthday(&mut self) {
        self.age += 1;
    }
}

fn main() {
    let mut user = User::new("Ada", 36);
    user.birthday();
    println!("{} {:?}", user.greeting(), user);
}
```

`#[derive(Debug)]` asks the compiler to write the code behind `{:?}`. You will use `derive` constantly. Module 6 explains how it works.

There are also tuple structs (`struct Meters(f64);`) and unit structs (`struct Marker;`).

## Enums

In Java and Go an enum is a list of named constants. A Rust enum is much more: each variant can carry its own data.
You may know the idea as a sum type, a tagged union, or a Java sealed interface with record implementations.

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}
```

A value of type `Message` is exactly one of the three variants, and only that variant's data exists.
This lets you make illegal states impossible to represent. A `Move` never has a stray `text` field to forget to clear.

## `match`

`match` inspects a value and runs the arm whose pattern fits, binding the data on the way:

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

fn describe(message: &Message) -> String {
    match message {
        Message::Quit => "quit".to_string(),
        Message::Move { x, y } => format!("move to {x},{y}"),
        Message::Write(text) => format!("write {text}"),
    }
}

fn main() {
    println!("{}", describe(&Message::Move { x: 1, y: 2 }));
    println!("{}", describe(&Message::Write("hi".into())));
    println!("{}", describe(&Message::Quit));
}
```

The compiler checks that `match` is exhaustive. When you add a variant to an enum later, every `match` that ignores it stops compiling, so the compiler lists the places you must update:

```rust,compile_fail
enum Light {
    Red,
    Green,
}

fn can_go(light: Light) -> bool {
    match light {
        Light::Green => true,
    }
}

fn main() {
    can_go(Light::Red);
}
```

Patterns can match ranges, add conditions (guards) and ignore values with `_`:

```rust
fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",
        0 => "zero",
        x if x % 2 == 0 => "positive even",
        _ => "positive odd",
    }
}

fn main() {
    println!("{} {} {} {}", classify(-5), classify(0), classify(4), classify(7));
}
```

For a single pattern, `if let` is shorter than `match`, and `let ... else` handles the failing case early:

```rust
fn first_char(text: &str) -> char {
    let Some(c) = text.chars().next() else {
        return '?';
    };
    c
}

fn main() {
    println!("{} {}", first_char("rust"), first_char(""));
}
```

## `Option`: no `null`

Tony Hoare called the null reference his billion-dollar mistake. In Python, Java and Go any reference or pointer can be `None`/`null`/`nil` and the compiler cannot tell you which.
Rust has no null. A value that may be missing has the type `Option<T>`, an ordinary enum:

```rust,ignore
enum Option<T> {
    Some(T),
    None,
}
```

You cannot use an `Option<i32>` as an `i32`. The type forces you to deal with the missing case first:

```rust
fn main() {
    let names = vec!["Ada", "Alan"];
    match names.get(5) {
        Some(name) => println!("found {name}"),
        None => println!("no such index"),
    }
    if let Some(name) = names.first() {
        println!("first is {name}");
    }
    let length = names.get(1).map(|n| n.len()).unwrap_or(0);
    println!("{length}");
}
```

`Option` has many helpers. `map` transforms the inside, `unwrap_or` supplies a default, and `is_some` and `is_none` test it.
The `?` operator, used on an `Option` inside a function that returns `Option`, returns `None` early. Module 4 uses it a lot for `Result`.

## Exercises

Each exercise has its own file in [`src/`](src/), named `exNN_<name>.rs`, with its tests at the bottom. Run them all with `cargo test -p structs_enums`, or one exercise with a filter such as `cargo test -p structs_enums ex02`.

1. `Rectangle` is a struct with an associated function and three methods that read or write its fields.
2. `area` takes a `Shape` enum with three variants and needs a `match`.
3. `safe_divide` returns an `Option` instead of crashing on division by zero.
4. `first_even` searches a slice and returns an `Option`.
5. `run` interprets a small stack machine. It combines an enum, `match`, a `Vec` and `?` on `Option`.

### Review exercises

Exercises 6 to 15 practise this lesson again together with ideas from the earlier modules, so that they stay fresh. Each doc comment says which earlier exercise or module it reviews.

- [`ex06_point.rs`](src/ex06_point.rs): A `Copy` struct with an associated function and methods.
- [`ex07_traffic_light.rs`](src/ex07_traffic_light.rs): An enum with methods and a `loop` around its states.
- [`ex08_coins.rs`](src/ex08_coins.rs): An enum used as a value, summed over a slice.
- [`ex09_find_index.rs`](src/ex09_find_index.rs): A search that returns `Option<usize>`.
- [`ex10_max_of.rs`](src/ex10_max_of.rs): Builds an `Option` while looping.
- [`ex11_walk.rs`](src/ex11_walk.rs): Parses characters into an enum and uses `?` on `Option`.
- [`ex12_counter.rs`](src/ex12_counter.rs): A struct with private fields and `&mut self` methods.
- [`ex13_temperature.rs`](src/ex13_temperature.rs): An enum whose variants hold data, plus module 1's conversion.
- [`ex14_option_combinators.rs`](src/ex14_option_combinators.rs): `Option::map` and `map_or` in place of `match`.
- [`ex15_bank_account.rs`](src/ex15_bank_account.rs): A struct that owns a `String`, with `checked_sub` returning an `Option`.

## Further reading

The Rust Book, chapters 5 and 6.
