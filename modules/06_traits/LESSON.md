# Module 6: Generics and traits

Code that works for many types needs two tools. Generics let one function or struct handle any type. Traits say what a type must be able to do to qualify.

## Generics

A generic function names its type parameters in angle brackets. Java and Go (since 1.18) have the same idea.
The compiler checks the body once, against the declared bounds, and then generates a specialised copy for every type you use (monomorphization), as C++ templates do.
Java erases generics at run time, which costs speed and boxes values. Rust generics cost nothing at run time.

```rust
fn pair_max<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

fn main() {
    println!("{} {}", pair_max(3, 9), pair_max("pear", "apple"));
}
```

The bound `T: PartialOrd` says "any type that supports comparison with `>`". Without it, the body would not compile, because the compiler knows nothing about `T`.
When bounds get long, move them into a `where` clause:

```rust
use std::fmt::{Debug, Display};

fn show<T, U>(a: T, b: U) -> String
where
    T: Display,
    U: Debug + Clone,
{
    format!("{a} {b:?}")
}

fn main() {
    println!("{}", show(1, "x"));
}
```

## Traits

A trait is a set of methods that a type can implement. It is Rust's counterpart to a Java interface or a Go interface.
Two differences matter:

- A type implements a trait explicitly with `impl Trait for Type`. Go checks this implicitly, by method names.
- You can implement your own trait for a type you did not write, such as `i32` or `Vec<T>`.
  The orphan rule limits this: either the trait or the type must belong to your crate. That keeps two libraries from defining conflicting impls.

A trait can provide default method bodies, which implementors may override:

```rust
trait Speak {
    fn name(&self) -> String;

    fn speak(&self) -> String {
        format!("{} makes a sound", self.name())
    }
}

struct Dog;

impl Speak for Dog {
    fn name(&self) -> String {
        "Dog".into()
    }
}

fn announce(speaker: &impl Speak) {
    println!("{}", speaker.speak());
}

fn main() {
    announce(&Dog);
    let zoo: Vec<Box<dyn Speak>> = vec![Box::new(Dog)];
    println!("{}", zoo.len());
}
```

The orphan rule in action:

```rust,compile_fail
use std::fmt;

impl fmt::Display for Vec<i32> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "a vector")
    }
}

fn main() {}
```

### Static and dynamic dispatch

`&impl Speak` and `fn f<T: Speak>(x: &T)` are static dispatch. The compiler generates code per type and the call is direct and inlinable.
`Box<dyn Speak>` is dynamic dispatch through a table of function pointers, like a Java interface call. Use it when one collection must hold values of different types, as in `Vec<Box<dyn Speak>>`.
Choose static dispatch by default and `dyn` when you need a mixed collection.

## Traits you will meet everywhere

Many standard behaviours are traits, and `#[derive(...)]` writes the implementation for you when every field supports it:

| Trait | What it gives you |
|-------|-------------------|
| `Debug` | `{:?}` formatting |
| `Display` | `{}` formatting, written by hand |
| `Clone`, `Copy` | explicit and implicit duplication |
| `PartialEq`, `Eq` | `==` and `!=` |
| `PartialOrd`, `Ord` | `<`, `>`, sorting |
| `Hash` | use as a `HashMap` key |
| `Default` | `Type::default()` |
| `From`, `Into` | conversions between types |
| `Iterator` | `for` loops and adapters |

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct Version {
    major: u32,
    minor: u32,
}

fn main() {
    let a = Version { major: 1, minor: 2 };
    let b = Version { minor: 3, ..a.clone() }; // struct update syntax
    println!("{:?} {} {:?}", a, a < b, Version::default());
}
```

## Operator overloading

Operators are traits in `std::ops`. Implementing `Add` gives your type the `+` operator, `Mul` gives `*`, and so on. Python has `__add__` and Go has no overloading at all. Each trait names an associated type `Output` for the result.

## Exercises

Open [`src/lib.rs`](src/lib.rs) and run `cargo test -p traits`.

1. `largest` is a generic function with two trait bounds.
2. `Describe` for `Dog` and `Cat` shows default methods and overriding.
3. `Area` for `Square` and `Circle`, then `total_area`, shows trait objects in a mixed collection.
4. `Add` and `Mul<f64>` for `Vector2` shows operator overloading.
5. `Stack<T>` is a generic struct with an `impl<T>` block.

## Further reading

The Rust Book, chapter 10 (generics and traits) and chapter 18 (trait objects).
