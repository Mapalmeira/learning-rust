# Module 7: Lifetimes

Lifetimes have a reputation for being hard. They answer a simple question, though: how long is this reference safe to use?
You have already met the rule behind them in module 2: a reference can never outlive the value it points to.

## The problem

Here a reference outlives its value, which in C would be a dangling pointer:

```rust,compile_fail
fn main() {
    let r;
    {
        let x = 5;
        r = &x; // x is dropped at the end of this block
    }
    println!("{r}");
}
```

The compiler gives every reference a lifetime, which is the stretch of code where the reference is valid, and checks that no reference is used beyond the lifetime of the value it borrows from.
Usually the compiler works these out by itself. It asks for help only when a signature leaves the relationship ambiguous.

## When annotations are needed

A function that returns one of two references leaves the compiler unable to tell which input the result borrows from:

```rust,compile_fail
fn longest(a: &str, b: &str) -> &str {
    if a.len() > b.len() { a } else { b }
}

fn main() {}
```

The error is "missing lifetime specifier". You fix it by naming a lifetime parameter, written with an apostrophe, and attaching it to the references that are related:

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let first = String::from("long string");
    let result;
    {
        let second = String::from("short");
        result = longest(&first, &second).len(); // used while `second` is alive
    }
    println!("{result}");
}
```

Read the signature as: "the result is valid for as long as *both* inputs are". An annotation never extends a lifetime. It only describes a relationship so that the compiler can verify it, here and at every call site.
If you use the result after `second` is gone, the compiler objects:

```rust,compile_fail
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let first = String::from("long string");
    let result;
    {
        let second = String::from("short");
        result = longest(&first, &second);
    }
    println!("{result}");
}
```

## Lifetime elision

Writing `'a` everywhere would be tedious, so the compiler applies three rules to infer lifetimes in function signatures:

1. Each reference parameter gets its own lifetime.
2. If there is exactly one input lifetime, the outputs get it.
3. If one parameter is `&self` or `&mut self`, the outputs get the lifetime of `self`.

That is why `fn first_word(text: &str) -> &str` from module 2 needs no annotation, and `longest` needs one: it has two inputs and no `self`.

## References inside structs

A struct that stores a reference must declare how long the reference lives:

```rust
struct Excerpt<'a> {
    part: &'a str,
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first = novel.split('.').next().unwrap();
    let excerpt = Excerpt { part: first };
    println!("{}", excerpt.part);
}
```

The annotation says that an `Excerpt` cannot outlive the text it points into.
Structs like this are common in parsers and tokenizers, because they avoid copying text.

## `'static`

The lifetime `'static` means "valid for the whole program". String literals have it, because they live in the binary: `let s: &'static str = "hello";`.
When an error message suggests `'static`, think twice. It is rarely the right fix, and it usually means you should own the data (`String`) instead of borrowing it.

## Practical advice

- When a lifetime puzzle blocks you, ask whether the struct or function can own its data (`String`, `Vec<T>`) instead. A clone is cheaper than an hour of annotations. Return to references when profiling says they matter.
- Read the lifetime error from the top. It tells you where the value dies and where the reference is still used.
- A lifetime appears in the return type only when the result borrows from an input. The other inputs need none, as the exercise `words_starting_with` shows.

## Exercises

Each exercise has its own file in [`src/`](src/), named `exNN_<name>.rs`, with its tests at the bottom. Run them all with `cargo test -p lifetimes`, or one exercise with a filter such as `cargo test -p lifetimes ex02`.

1. `longest` needs one lifetime parameter, as in the lesson.
2. `longest_line` returns a slice of its only input, so elision applies.
3. `Parser` is a struct that holds a slice. Its `next_token` method must return a token that outlives the parser. This is the hardest exercise of the module, and the test `token_outlives_the_parser` checks exactly that.
4. `words_starting_with` has two reference inputs, but only one of them lives on in the result.

### Review exercises

Exercises 5 to 12 practise this lesson again together with ideas from the earlier modules, so that they stay fresh. Each doc comment says which earlier exercise or module it reviews.

- [`ex05_first_sentence.rs`](src/ex05_first_sentence.rs): Elision with one input reference.
- [`ex06_longest_of.rs`](src/ex06_longest_of.rs): A slice of references whose result outlives the slice.
- [`ex07_parse_config.rs`](src/ex07_parse_config.rs): A struct that borrows from the parsed text.
- [`ex08_split_pair.rs`](src/ex08_split_pair.rs): A tuple of slices tied to one lifetime.
- [`ex09_fields.rs`](src/ex09_fields.rs): An `Iterator` that yields slices with the text's lifetime.
- [`ex10_common_prefix.rs`](src/ex10_common_prefix.rs): A result tied to only one of two inputs.
- [`ex11_count_words.rs`](src/ex11_count_words.rs): A `HashMap` with borrowed `&str` keys.
- [`ex12_max_by_score.rs`](src/ex12_max_by_score.rs): A lifetime together with a generic type and a closure.

## Further reading

The Rust Book, chapter 10.3.
