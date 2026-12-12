# Learning Rust

A hands-on course for programmers who already know Python, Java and Go.
It has ten modules. Each module has a lesson that explains the ideas first, then exercises that you solve by making tests pass.

Rust asks for more up-front thinking than those three languages, because the compiler checks memory use and thread safety before the program runs.
Errors at compile time are the price, and the compiler's messages are detailed enough to teach you the language as you go.
The course follows that cost curve: each module adds one big idea, and the exercises get harder.

## The study plan

| # | Module | Big idea | Compared with what you know |
|---|--------|----------|------------------------------|
| 1 | [Basics](modules/01_basics/LESSON.md) | Immutable variables, strong types, expressions | Go's static types, Python's expressiveness |
| 2 | [Ownership](modules/02_ownership/LESSON.md) | One owner per value, borrowing, slices | Replaces the garbage collector of all three |
| 3 | [Structs and enums](modules/03_structs_enums/LESSON.md) | Data modelling with enums, `match`, `Option` | Java records and sealed types, no `null` |
| 4 | [Error handling](modules/04_errors/LESSON.md) | `Result` and `?` | Go's `(value, error)`, checked by the compiler |
| 5 | [Collections and iterators](modules/05_collections/LESSON.md) | Lazy iterator chains, closures | Python comprehensions, Java streams |
| 6 | [Generics and traits](modules/06_traits/LESSON.md) | Shared behaviour without inheritance | Go interfaces, Java generics without erasure |
| 7 | [Lifetimes](modules/07_lifetimes/LESSON.md) | How long a reference stays valid | Nothing: the compiler proves it |
| 8 | [Smart pointers](modules/08_smart_pointers/LESSON.md) | `Box`, `Rc`, `RefCell`, `Drop` | Python's reference counting, made explicit |
| 9 | [Concurrency](modules/09_concurrency/LESSON.md) | Data races are compile errors | Go's channels, Java's `synchronized` |
| 10 | [Capstone](modules/10_capstone/LESSON.md) | A small key-value shell built from everything above | A complete project with modules |

Plan about two to three hours per module. Modules 2, 7 and 8 take the longest, because they contain the ideas that are new to you.

## How to work through a module

1. Read the module's `LESSON.md` in full. Type the examples and change them to see what the compiler says.
2. Open the module's `src/` directory. Every exercise has its own file, `exNN_<name>.rs`: a function (or an `impl` block) whose body is `todo!()`, a doc comment that states the task, and the tests at the bottom.
   The first exercises of each module cover its lesson. The rest are review exercises: they practise the lesson again together with ideas from earlier modules, so that those stay fresh.
3. Replace `todo!()` with your code. Run the module's tests from the repository root:

   ```bash
   cargo test -p basics
   ```

   The `-p` flag takes the package name, which is the lesson's title in lower case with underscores. The table below lists them.
4. Run a single exercise, or a single test, while you debug it. The filter matches any part of the test's path, which starts with the file name:

   ```bash
   cargo test -p basics ex05
   cargo test -p basics collatz_of_six
   ```
5. Read each compiler error from the top. Rust's messages usually name the problem, point to the line and suggest a fix.
6. Format your code with `cargo fmt` before moving on.

The tests of every module start red, because the exercises are unsolved. `cargo test` at the repository root runs all modules and shows all of them red until you finish the course, so always pass `-p`.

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

Do the modules in order, because each one uses the ideas of the previous ones.
Resist the urge to look for solutions online before you have fought with the compiler for a while: the struggle is where the learning happens.
When you are stuck or done, ask for a code review. A working solution is only the first step; the review shows the idiomatic way to write it.

## Where to read more

The official book, [The Rust Programming Language](https://doc.rust-lang.org/book/), is the best companion. Each lesson ends with the chapters that cover the same topic in more depth.
[Rust by Example](https://doc.rust-lang.org/rust-by-example/) is a good second reference, and the standard library documentation (`cargo doc --open`) is the reference you will use every day.

## Repository layout

Each directory under `modules/` is a Cargo package that holds a `LESSON.md` and a `src/` directory with one file per exercise, each with its own tests. The module's `lib.rs` only declares those files.
The capstone keeps its project in `command.rs` and `store.rs`, and puts its review exercises in `src/practice/`.
The root `Cargo.toml` joins them in one workspace, so all packages share one `target/` directory and one toolchain.
