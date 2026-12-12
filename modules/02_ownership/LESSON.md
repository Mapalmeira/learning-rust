# Module 2: Ownership

This is the most important module of the course. Everything unusual about Rust follows from it.

## The problem

A program needs memory for its data, and that memory must be released exactly once, after the last use.
Releasing too early leaves a dangling reference. Releasing twice, or never, corrupts memory or leaks it.

Python, Java and Go solve this with a garbage collector. It tracks references at run time and frees memory for you, at the cost of a runtime, extra memory and pauses.
C and C++ leave the work to the programmer, which produces some of the most serious bugs in software.

Rust takes a third path. The compiler decides at compile time where each value is released, using three rules. The cost is zero at run time, and the price is that you must learn to think in these rules.

## The three rules

1. Every value has exactly one owner, which is a variable.
2. There is only one owner at a time.
3. When the owner goes out of scope, the value is dropped (its memory is freed).

Assignment follows from rule 2. Giving a value to another variable *moves* it, and the old variable stops being usable:

```rust,compile_fail
fn main() {
    let a = String::from("hello");
    let b = a; // the string moves from a to b
    println!("{a}"); // error: a no longer owns anything
}
```

In Python, `b = a` makes two names for one object. In Rust the second name would break rule 2, so the compiler forbids using the first.

Small values on the stack, such as integers, booleans, chars and floats, implement the `Copy` trait. They are copied bit by bit and both variables stay valid.
For other types, a duplicate is made explicitly with `.clone()`:

```rust
fn main() {
    let a = 5;
    let b = a; // Copy: both stay usable
    let s = String::from("hi");
    let t = s.clone(); // explicit copy of the heap data
    println!("{a} {b} {s} {t}");
}
```

Passing a value to a function moves it as well:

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

Moving everything in and out of functions would be tedious. Borrowing solves that.

## Borrowing

A reference lets code use a value without owning it. `&T` is a shared (read-only) reference and `&mut T` is a mutable one.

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

1. At any moment you can have either any number of `&T` references or exactly one `&mut T`, never both.
2. A reference can never outlive the value it points to.

The first rule prevents data races and also bugs that exist in every language. Here is one you may have seen in Java as a `ConcurrentModificationException` or in Python as a silently wrong loop:

```rust,compile_fail
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4); // may reallocate the buffer, so `first` could dangle
    println!("{first}");
}
```

Two mutable references to one value are rejected for the same reason:

```rust,compile_fail
fn main() {
    let mut s = String::from("hi");
    let a = &mut s;
    let b = &mut s;
    a.push('!');
    b.push('?');
}
```

A borrow lasts until the reference's last use, not until the end of its block. This makes the rules easier to satisfy than they first appear.

## Strings and slices

Text has two main types. `String` owns its characters on the heap and can grow. `&str` is a borrowed view of text that lives somewhere else, such as inside a `String` or in the program's binary (string literals are `&'static str`).

A slice is a reference to a part of a collection. `&str` is a slice of text and `&[T]` is a slice of an array or vector:

```rust
fn main() {
    let text = String::from("hello world");
    let hello: &str = &text[0..5];
    let numbers = [1, 2, 3, 4, 5];
    let middle: &[i32] = &numbers[1..4];
    println!("{hello} {middle:?}");
}
```

A slice copies nothing. It stores a pointer and a length.

Strings are UTF-8, so one character can take one to four bytes. Rust therefore refuses to index a string with an integer, because `s[1]` would not mean "the second character":

```rust,compile_fail
fn main() {
    let s = String::from("héllo");
    let c = s[1];
}
```

Use `s.chars()` to walk over characters and `s.char_indices()` to also get each byte position. A range such as `&s[0..5]` counts bytes and panics when it cuts a character in half.

A useful habit follows: functions that only read should accept `&str` instead of `&String`, and `&[T]` instead of `&Vec<T>`. Callers can then pass anything that can be viewed as a slice.

## Why this is worth it

After a while, ownership becomes a design tool. A function signature tells you what it does with its arguments: `String` means it keeps or consumes them, `&T` means it only looks, and `&mut T` means it changes them.
Python and Java signatures say nothing about this.

## Exercises

Each exercise has its own file in [`src/`](src/), named `exNN_<name>.rs`, with its tests at the bottom. Run them all with `cargo test -p ownership`, or one exercise with a filter such as `cargo test -p ownership ex02`.

1. `count_vowels` reads a `&str` and walks over its characters.
2. `first_word` returns a slice of its input, so nothing is copied.
3. `append_exclamation` changes the caller's `String` through `&mut`.
4. `shout` takes ownership of a `String` and returns a new one.
5. `double_in_place` changes every element of a mutable slice.
6. `swap_ends` mutates a slice and must handle slices that are too short.

### Review exercises

Exercises 7 to 18 practise this lesson again together with ideas from the earlier modules, so that they stay fresh. Each doc comment says which earlier exercise or module it reviews.

- [`ex07_count_char.rs`](src/ex07_count_char.rs): Borrows a `&str` and compares characters.
- [`ex08_last_word.rs`](src/ex08_last_word.rs): Returns a slice after the last space.
- [`ex09_remove_spaces.rs`](src/ex09_remove_spaces.rs): Changes the caller's `String` through `&mut`.
- [`ex10_capitalize.rs`](src/ex10_capitalize.rs): Takes ownership of a `String` and returns a new one.
- [`ex11_sum_slice.rs`](src/ex11_sum_slice.rs): Reads a `&[i32]`, which accepts arrays and vectors alike.
- [`ex12_reverse_in_place.rs`](src/ex12_reverse_in_place.rs): Swaps elements of a mutable slice in a loop.
- [`ex13_longest_word.rs`](src/ex13_longest_word.rs): Returns the longest word as a slice of its input.
- [`ex14_fizzbuzz_line.rs`](src/ex14_fizzbuzz_line.rs): Module 1's FizzBuzz, building an owned `String` piece by piece.
- [`ex15_clamp_all.rs`](src/ex15_clamp_all.rs): Changes every element through `iter_mut`.
- [`ex16_join_words.rs`](src/ex16_join_words.rs): Borrowed words in, a new owned `String` out.
- [`ex17_zero_non_primes.rs`](src/ex17_zero_non_primes.rs): Module 1's prime test as a private helper, applied to a mutable slice.
- [`ex18_inner.rs`](src/ex18_inner.rs): Returns a sub-slice of the caller's data.

If the compiler rejects your code with "cannot borrow ... as mutable" or "use of moved value", reread the rules above before you try random fixes.

## Further reading

The Rust Book, chapter 4.
