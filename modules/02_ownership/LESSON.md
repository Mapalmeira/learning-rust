# Module 2: Ownership

Ownership is the most important idea of the course, because nearly everything unusual about Rust follows from it.

## The problem

A program needs memory for its data, and that memory must be released exactly once, after the last use: releasing too early leaves a dangling reference, and releasing twice or never corrupts memory or leaks it.

Languages such as Python, Java and Go solve this with a garbage collector, which tracks references at run time and frees memory automatically, at the cost of a runtime, extra memory and pauses.
C and C++ leave the work to the programmer, which produces some of the most serious bugs in software.
Rust takes a third path: the compiler decides at compile time where each value is released, by applying three rules. The run-time cost is zero, but the programmer must learn to design code around these rules.

## The three rules

1. Every value has exactly one owner, which is a variable.
2. There is only one owner at a time.
3. When the owner goes out of scope, the value is dropped (its memory is freed).

Rule 2 determines the meaning of assignment: giving a value to another variable *moves* it, and the old variable stops being usable.

```rust,compile_fail
fn main() {
    let a = String::from("hello");
    let b = a; // the string moves from a to b
    println!("{a}"); // error: a no longer owns anything
}
```

In Python, `b = a` makes two names for one object. In Rust two owners would break rule 2, so the compiler forbids using the first name once the second one exists.

Small values on the stack, such as integers, booleans, chars and floats, implement the `Copy` trait: they are copied bit by bit and both variables stay valid.
Other types are duplicated explicitly with `.clone()`:

```rust
fn main() {
    let a = 5;
    let b = a; // Copy: both stay usable
    let s = String::from("hi");
    let t = s.clone(); // explicit copy of the heap data
    println!("{a} {b} {s} {t}");
}
```

Passing a value to a function moves it in the same way:

```rust
fn consume(text: String) -> usize {
    text.len()
} // text is dropped here

fn main() {
    let s = String::from("hello");
    let n = consume(s); // s moves into the function
    println!("{n}");
}
```

Moving every value into a function and back out again would be tedious, and borrowing avoids that.

## Borrowing

A reference lets code use a value without owning it. A `&T` is a shared (read-only) reference, and a `&mut T` is a mutable one.

```rust
fn length(text: &str) -> usize {
    text.len()
}

fn add_world(text: &mut String) {
    text.push_str(", world");
}

fn main() {
    let mut s = String::from("hello");
    println!("{}", length(&s));
    add_world(&mut s);
    println!("{s}");
}
```

The compiler enforces two rules about references:

1. At any moment a value can have either any number of `&T` references or exactly one `&mut T`, never both.
2. A reference can never outlive the value it points to.

The first rule prevents data races as well as bugs that occur in every language, such as modifying a collection while holding a pointer into it, which surfaces in Java as a `ConcurrentModificationException` and in Python as a silently wrong loop:

```rust,compile_fail
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4); // may reallocate the buffer, so `first` could dangle
    println!("{first}");
}
```

The same rule rejects two mutable references to one value:

```rust,compile_fail
fn main() {
    let mut s = String::from("hi");
    let a = &mut s;
    let b = &mut s;
    a.push('!');
    b.push('?');
}
```

A borrow lasts until the last use of the reference rather than until the end of its block, which makes these rules easier to satisfy than they first appear.

## Strings and slices

Text has two main types: `String` owns its characters on the heap and can grow, whereas `&str` is a borrowed view of text stored elsewhere, such as inside a `String` or in the program's binary (string literals are `&'static str`).

A slice is a reference to a part of a collection: `&str` is a slice of text, and `&[T]` is a slice of an array or vector.

```rust
fn main() {
    let text = String::from("hello world");
    let hello: &str = &text[0..5];
    let numbers = [1, 2, 3, 4, 5];
    let middle: &[i32] = &numbers[1..4];
    println!("{hello} {middle:?}");
}
```

A slice copies nothing, because it consists only of a pointer and a length.

Strings are UTF-8, so one character can take one to four bytes, and `s[1]` would therefore not mean "the second character". Rust refuses to index a string with an integer for this reason:

```rust,compile_fail
fn main() {
    let s = String::from("héllo");
    let c = s[1];
}
```

To walk over characters, `s.chars()` is used, and `s.char_indices()` also yields each byte position. A range such as `&s[0..5]` counts bytes and panics when it cuts a character in half.

Functions that only read should accept `&str` instead of `&String` and `&[T]` instead of `&Vec<T>`, so that callers can pass anything that can be viewed as a slice.

## Why this is worth it

Ownership also works as a design tool, because a function signature states what the function does with its arguments: `String` means that it keeps or consumes them, `&T` that it only reads them, and `&mut T` that it changes them.
Python and Java signatures say nothing about this.

## Further reading

The Rust Book, chapter 4.
