# Module 5: Collections, iterators and closures

Real programs spend most of their time moving data through lists and maps. This module covers the standard collections and Rust's style of processing them: lazy iterator chains built from closures.

## The main collections

`Vec<T>` is the growable array, like a Python list or a Java `ArrayList`. `String` is a growable text buffer (module 2).
`HashMap<K, V>` is the hash map, like a Python dict or a Go map. `BTreeMap<K, V>` keeps its keys sorted. `HashSet<T>` and `BTreeSet<T>` hold unique values.

Iteration order of a `HashMap` is unspecified and can change between runs. Use a `BTreeMap` when you need a stable order, as in the exercises.

The `entry` API is the idiomatic way to update a map. It looks up a key once and lets you insert a default when it is missing:

```rust
use std::collections::HashMap;

fn main() {
    let mut scores: HashMap<String, Vec<u32>> = HashMap::new();
    scores.entry("ada".to_string()).or_default().push(90);
    scores.entry("ada".to_string()).or_default().push(80);
    let total: u32 = scores["ada"].iter().sum();
    println!("{total} {:?}", scores.get("alan"));
}
```

Here `scores["ada"]` panics when the key is missing, while `scores.get("alan")` returns an `Option`. This matches Rust's habit: the safe version returns `Option`, the shortcut panics.

## Closures

A closure is an anonymous function that can use variables from the place where it is written. The syntax is `|parameters| body`.
Python has `lambda`, Java has lambdas, Go has function literals.

Rust closures differ in how they capture variables. The compiler picks the weakest way that works: a shared borrow, a mutable borrow, or a move.
The keyword `move` forces ownership into the closure, which you need when the closure outlives the current function.

```rust
fn main() {
    let threshold = 3;
    let above = |n: &i32| *n > threshold; // borrows threshold
    let mut counter = 0;
    let mut bump = || counter += 1; // borrows counter mutably
    bump();
    bump();
    println!("{} {counter}", above(&5));
}
```

Closures implement one or more of three traits, from most to least restrictive for the caller: `Fn` (reads its captures), `FnMut` (changes them) and `FnOnce` (consumes them, so it can run once).
Functions that accept closures declare which one they need, for example `f: impl Fn(i32) -> i32`.

## Iterators

An iterator produces a sequence of values one at a time. You build a pipeline from three kinds of parts:

1. A source: `v.iter()` yields references, `v.iter_mut()` yields mutable references, `v.into_iter()` yields owned values, and ranges such as `0..10` are iterators.
2. Adapters, which turn one iterator into another: `map`, `filter`, `enumerate`, `zip`, `take`, `skip`, `rev`, `flat_map`.
3. A consumer that produces the final result: `collect`, `sum`, `count`, `fold`, `any`, `all`, `find`, `min`, `max`.

```rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];
    let result: Vec<i32> = numbers.iter().filter(|n| **n % 2 == 0).map(|n| n * 10).collect();
    let total: i32 = numbers.iter().sum();
    let any_big = numbers.iter().any(|&n| n > 5);
    let pairs: Vec<(usize, &i32)> = numbers.iter().enumerate().take(2).collect();
    println!("{result:?} {total} {any_big} {pairs:?}");
}
```

This is the same style as a Python list comprehension or a Java stream. The `**n` appears because `iter()` yields `&i32` and `filter` hands its closure a reference to that item.
When the type annotations feel noisy, write `collect::<Vec<_>>()` (the "turbofish") and let the compiler fill in the `_`.

Iterators are lazy. Building a chain does no work. Only a consumer drives it, and only as far as it needs:

```rust
fn main() {
    let lazy = (1..).map(|n| {
        println!("computing {n}");
        n * n
    }); // nothing printed yet, and `1..` never ends
    let first_two: Vec<u64> = lazy.take(2).collect();
    println!("{first_two:?}");
}
```

The output shows `computing 1`, `computing 2` and then `[1, 4]`. The compiler turns such chains into loops as fast as hand-written ones, so there is no speed reason to avoid them.

`collect` builds whatever collection the type says: a `Vec`, a `HashMap`, a `String`, or even a `Result<Vec<_>, _>` that stops at the first error.

## Sorting

`v.sort()` sorts by the natural order. `v.sort_by(|a, b| ...)` takes a comparison closure that returns an `Ordering`, and `v.sort_by_key(|x| ...)` sorts by a derived key.
To sort by several criteria, chain them with `Ordering::then_with`. Floats have no total order (because of `NaN`), so `sort` does not work on them: use `sort_by(|a, b| a.total_cmp(b))`.

## Exercises

Each exercise has its own file in [`src/`](src/), named `exNN_<name>.rs`, with its tests at the bottom. Run them all with `cargo test -p collections`, or one exercise with a filter such as `cargo test -p collections ex02`.

1. `word_count` fills a `HashMap` with the `entry` API.
2. `squares_of_evens` is a `filter`, `map` and `collect` chain.
3. `group_by_length` fills a `BTreeMap` whose values are vectors.
4. `top_n` sorts map entries with a two-level comparison closure.
5. `is_anagram` combines iterator adapters with sorting. A nested helper function is allowed.
6. `make_adder` and `apply_twice` practise returning and accepting closures.

### Review exercises

Exercises 7 to 18 practise this lesson again together with ideas from the earlier modules, so that they stay fresh. Each doc comment says which earlier exercise or module it reviews.

- [`ex07_char_frequency.rs`](src/ex07_char_frequency.rs): The `entry` API with `char` keys in a `BTreeMap`.
- [`ex08_unique_sorted.rs`](src/ex08_unique_sorted.rs): Removes duplicates with a `BTreeSet`.
- [`ex09_sum_of_odd_squares.rs`](src/ex09_sum_of_odd_squares.rs): An iterator chain that ends in `sum`.
- [`ex10_running_total.rs`](src/ex10_running_total.rs): A closure that changes captured state.
- [`ex11_count_where.rs`](src/ex11_count_where.rs): Takes a closure as a predicate.
- [`ex12_invert.rs`](src/ex12_invert.rs): Turns a borrowed map into a new one.
- [`ex13_valid_ages.rs`](src/ex13_valid_ages.rs): `filter_map` with module 4's parsing.
- [`ex14_dot_product.rs`](src/ex14_dot_product.rs): `zip` with an `Option` for mismatched lengths.
- [`ex15_chunk_sums.rs`](src/ex15_chunk_sums.rs): `chunks` and a nested `sum`.
- [`ex16_make_counter.rs`](src/ex16_make_counter.rs): Returns an `FnMut` closure that owns its state.
- [`ex17_compose.rs`](src/ex17_compose.rs): Takes closures and returns a closure.
- [`ex18_parse_scores.rs`](src/ex18_parse_scores.rs): Collects an iterator of `Result`s into `Result<Vec<_>, _>`.

## Further reading

The Rust Book, chapters 8 and 13.
