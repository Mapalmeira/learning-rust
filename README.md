# Learning Rust

A hands-on course in Rust for programmers who are familiar with programming in languages such as Python, Java or Go.
It has ten modules. Each one opens with a lesson that explains the ideas and continues with exercises that are solved by making tests pass.

Rust requires more reasoning before a program runs than those three languages, because the compiler checks memory use and thread safety at compile time.
The price is a stream of compile errors, but their messages are detailed enough to teach the language along the way.
The course follows this cost curve: each module introduces one major idea, and the exercises grow harder.

## The study plan

| # | Module | Big idea | Compared with Python, Java and Go |
|---|--------|----------|-----------------------------------|
| 1 | [Basics](modules/01_basics/LESSON.md) | Immutable variables, strong types, expressions | Go's static types, Python's expressiveness |
| 2 | [Ownership](modules/02_ownership/LESSON.md) | One owner per value, borrowing, slices | Replaces the garbage collector of Python, Java and Go |
| 3 | [Structs and enums](modules/03_structs_enums/LESSON.md) | Data modelling with enums, `match`, `Option` | Java records and sealed types, no `null` |
| 4 | [Error handling](modules/04_errors/LESSON.md) | `Result` and `?` | Go's `(value, error)`, checked by the compiler |
| 5 | [Collections and iterators](modules/05_collections/LESSON.md) | Lazy iterator chains, closures | Python comprehensions, Java streams |
| 6 | [Generics and traits](modules/06_traits/LESSON.md) | Shared behaviour without inheritance | Go interfaces, Java generics without erasure |
| 7 | [Lifetimes](modules/07_lifetimes/LESSON.md) | How long a reference stays valid | No counterpart: the compiler proves it |
| 8 | [Smart pointers](modules/08_smart_pointers/LESSON.md) | `Box`, `Rc`, `RefCell`, `Drop` | Python's reference counting, made explicit |
| 9 | [Concurrency](modules/09_concurrency/LESSON.md) | Data races are compile errors | Go's channels, Java's `synchronized` |
| 10 | [Capstone](modules/10_capstone/LESSON.md) | A small key-value shell built from everything above | A complete project with modules |

A module takes about two to three hours. Modules 2, 7 and 8 take the longest, because they hold the ideas that are least familiar to programmers coming from garbage-collected languages.
The modules are meant to be done in order, since each one relies on the ideas of the previous ones.

## How to work through a module

A module starts with its `LESSON.md`. Reading it in full and typing the examples, then changing them to see what the compiler reports, prepares the exercises that follow.

The exercises live in the module's `src/` directory, one file per exercise, named `exNN_<name>.rs` (in the capstone, the review exercises are in `src/practice/`).
A file holds a function (or an `impl` block) whose body is `todo!()`, a doc comment that states the task and its constraints, and the tests at the bottom.
The first exercises of a module cover its lesson. The remaining ones are review exercises, which combine the lesson with ideas from earlier modules so that those stay fresh.

An exercise is solved by replacing `todo!()` with code until its tests pass. The tests of a module run from the repository root:

```bash
cargo test -p basics
```

The `-p` flag takes a package name, listed in the table below. A filter selects one exercise or one test, because it matches any part of the test path, which starts with the file name:

```bash
cargo test -p basics ex05
cargo test -p basics collatz_of_six
```

Every exercise starts unsolved, so its tests start red. The `-p` flag limits the run to one module, because a bare `cargo test` at the repository root runs all of them.

| Module | Package name |
|--------|--------------|
| 1 | `basics` |
| 2 | `ownership` |
| 3 | `structs_enums` |
| 4 | `errors` |
| 5 | `collections` |
| 6 | `traits` |
| 7 | `lifetimes` |
| 8 | `smart_pointers` |
| 9 | `concurrency` |
| 10 | `capstone` |

Compiler errors are best read from the top: Rust's messages usually name the problem, point to the line and often suggest a fix.

## Where to read more

The official book, [The Rust Programming Language](https://doc.rust-lang.org/book/), is the best companion, and each lesson ends with the chapters that cover the same topic in more depth.
[Rust by Example](https://doc.rust-lang.org/rust-by-example/) is a good second reference. The standard library documentation, opened with `cargo doc --open`, is the reference consulted every day.
