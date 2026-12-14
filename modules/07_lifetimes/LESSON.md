# Module 7: Lifetimes

Lifetimes answer one question: for how long is a given reference safe to use? They build on the rule met in module 2, that a reference can never outlive the value it points to, and make that rule explicit in the types.

## The problem

The rule matters because breaking it produces a dangling pointer, as in C. In the following program the reference outlives its value, and the compiler rejects it:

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

To detect such cases, the compiler gives every reference a lifetime, the stretch of code where the reference is valid, and checks that no reference is used beyond the lifetime of the value it borrows from.
Most lifetimes are inferred, so the compiler asks for help only when a signature leaves the relationship ambiguous.

## When annotations are needed

A function that returns one of two references leaves the compiler unable to tell which input the result borrows from, so the following definition is rejected:

```rust,compile_fail
fn longest(a: &str, b: &str) -> &str {
    if a.len() > b.len() { a } else { b }
}

fn main() {}
```

The error is "missing lifetime specifier". It is fixed by naming a lifetime parameter, written with an apostrophe, and attaching it to the references that are related:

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

The signature reads: "the result is valid for as long as *both* inputs are". An annotation never extends a lifetime; it only describes a relationship so that the compiler can verify it, here and at every call site.
Using the result after `second` is gone therefore fails to compile:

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

Annotating every reference would be tedious, so the compiler applies three elision rules to infer lifetimes in function signatures:

1. Each reference parameter gets its own lifetime.
2. If there is exactly one input lifetime, the outputs get it.
3. If one parameter is `&self` or `&mut self`, the outputs get the lifetime of `self`.

For this reason `fn first_word(text: &str) -> &str` from module 2 needs no annotation, whereas `longest` does: it has two input lifetimes and no `self`, so no rule determines the lifetime of its result.

## References inside structs

A struct that stores a reference must declare how long that reference lives, because the struct is only valid while the referenced data is:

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

The annotation states that an `Excerpt` cannot outlive the text it points into. Structs of this kind are common in parsers and tokenizers, which use them to avoid copying text.

## `'static`

The lifetime `'static` means "valid for the whole program". String literals have it because they are stored in the binary: `let s: &'static str = "hello";`.
When an error message suggests `'static`, the suggestion is rarely the right fix; it usually indicates that the code should own the data (`String`) instead of borrowing it.

## Practical advice

- When a lifetime error is hard to resolve, the struct or function can often own its data (`String`, `Vec<T>`) instead, since a clone usually costs less than the time spent on annotations. References can be reintroduced where profiling shows that the copy matters.
- A lifetime error is best read from the top, because it states where the value is dropped and where the reference is still used.
- A lifetime appears in the return type only when the result borrows from an input. The remaining inputs need no annotation, as in `fn starting_with<'a>(text: &'a str, prefix: &str) -> &'a str`, where the result may outlive `prefix`.

## Further reading

The Rust Book, chapter 10.3.
