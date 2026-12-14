# Module 6: Generics and traits

Code that works for many types needs two tools: generics, which let one function or struct handle any type, and traits, which state what a type must be able to do to qualify.

## Generics

A generic function names its type parameters in angle brackets, as in Java and in Go since version 1.18.
The compiler checks the body once against the declared bounds and then generates a specialised copy for every concrete type that is used (monomorphization), as C++ templates do.
Java instead erases generics at run time, which costs speed and boxes values, whereas Rust generics add no run-time cost.

```rust
fn pair_max<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

fn main() {
    println!("{} {}", pair_max(3, 9), pair_max("pear", "apple"));
}
```

The bound `T: PartialOrd` restricts `T` to types that support comparison with `>`; without it the body would not compile, because the compiler knows nothing about `T`.
When the bounds become long, a `where` clause keeps the signature readable:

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

A trait is a set of methods that a type can implement, and it plays the role of a Java interface or a Go interface.
Two differences from those languages matter. First, a type implements a trait explicitly with `impl Trait for Type`, whereas Go checks the implementation implicitly, by method names.
Second, a trait can be implemented for a type that the implementing crate did not define, such as `i32` or `Vec<T>`. The orphan rule limits this freedom: either the trait or the type must belong to the current crate, which prevents two libraries from providing conflicting implementations.

A trait can also provide default method bodies, which implementors may override:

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

The orphan rule rejects the following program, because both `Display` and `Vec<i32>` come from the standard library:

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

`&impl Speak` and `fn f<T: Speak>(x: &T)` use static dispatch: the compiler generates code for each type, so the call is direct and can be inlined.
`Box<dyn Speak>` uses dynamic dispatch through a table of function pointers, like a Java interface call, and it is the way to hold values of different types in one collection, as in `Vec<Box<dyn Speak>>`.
Static dispatch is therefore the default choice, and `dyn` is reserved for mixed collections.

## Common standard traits

Many standard behaviours are traits, and `#[derive(...)]` writes the implementation automatically when every field supports it:

| Trait | Capability |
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

Operators are traits in `std::ops`: implementing `Add` gives a type the `+` operator, `Mul` gives `*`, and so on. Each of these traits declares an associated type `Output` for the result.
Python offers the same capability through methods such as `__add__`, while Go has no operator overloading at all.

## Further reading

The Rust Book, chapter 10 (generics and traits) and chapter 18 (trait objects).
