# Module 3: Structs, enums and pattern matching

This module is about modelling data. Rust has no classes and no inheritance; instead, structs group data that belongs together, enums describe data that can take one of several shapes, and `match` takes both apart safely.

## Structs and methods

A struct groups named fields, like a Go struct, a Java record or a Python dataclass. Methods live in a separate `impl` block, and the first parameter of a method says how it uses the value:

- `&self` reads it,
- `&mut self` changes it,
- `self` consumes it (module 2 explains why that matters).

A function inside `impl` without `self` is an associated function; it is called with `::`, and by convention a function named `new` creates a value:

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

`#[derive(Debug)]` asks the compiler to write the code behind `{:?}`. The attribute `derive` appears constantly in Rust code, and module 6 explains how it works. Besides structs with named fields, Rust has tuple structs (`struct Meters(f64);`) and unit structs (`struct Marker;`).

## Enums

In Java and Go an enum is a list of named constants, whereas a Rust enum lets each variant carry its own data. The same idea is known as a sum type or tagged union, and in Java it corresponds to a sealed interface with record implementations.

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}
```

A value of type `Message` is exactly one of the three variants, and only that variant's data exists. Illegal states therefore cannot be represented: a `Move` never has a stray `text` field that must be remembered and cleared.

## `match`

The `match` expression inspects a value and runs the arm whose pattern fits, binding the data on the way:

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

The compiler checks that every `match` is exhaustive, that is, that it covers all variants. Consequently, when a variant is added to an enum later, every `match` that ignores it stops compiling, and the compiler lists the places that need updating:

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

Patterns can also match ranges, add conditions (called guards) and ignore values with `_`:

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

When only one pattern matters, `if let` is shorter than `match`, and `let ... else` handles the failing case early:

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

Tony Hoare called the null reference his billion-dollar mistake: in Python, Java and Go any reference or pointer can be `None`, `null` or `nil`, and the compiler cannot tell which ones are. Rust has no null; a value that may be missing has the type `Option<T>`, an ordinary enum:

```rust,ignore
enum Option<T> {
    Some(T),
    None,
}
```

Because an `Option<i32>` cannot be used as an `i32`, the type forces the missing case to be handled first:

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

`Option` has many helpers: `map` transforms the inside, `unwrap_or` supplies a default, and `is_some` and `is_none` test it. The `?` operator, used on an `Option` inside a function that returns `Option`, returns `None` early; module 4 uses it extensively with `Result`.

## Further reading

The Rust Book, chapters 5 and 6.
