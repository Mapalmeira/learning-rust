# Module 5: Collections, iterators and closures

Real programs spend most of their time moving data through lists and maps. This module covers the standard collections and the Rust style of processing them, which combines closures with lazy iterator chains.

## The main collections

`Vec<T>` is the growable array, like a Python list or a Java `ArrayList`, and `String` is a growable text buffer (module 2).
`HashMap<K, V>` is the hash map, like a Python dict or a Go map, whereas `BTreeMap<K, V>` keeps its keys sorted. `HashSet<T>` and `BTreeSet<T>` hold unique values.

The iteration order of a `HashMap` is unspecified and can change between runs, so a `BTreeMap` is the better choice whenever a stable order matters.

The idiomatic way to update a map is the `entry` API, which looks up a key once and inserts a default when the key is missing:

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

In this example `scores["ada"]` panics when the key is missing, whereas `scores.get("alan")` returns an `Option`. The two forms follow a common Rust convention: the safe version returns an `Option`, and the shortcut panics.

## Closures

A closure is an anonymous function that can use variables from the place where it is written, with the syntax `|parameters| body`. Python has `lambda`, Java has lambdas and Go has function literals.

Rust closures differ from these in how they capture variables. The compiler picks the weakest capture that works, which is a shared borrow, a mutable borrow or a move. The keyword `move` forces the closure to take ownership of what it uses, and it is required when the closure outlives the function that created it.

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

Every closure implements one or more of three traits, listed here from the most to the least restrictive for the caller: `Fn` (reads its captures), `FnMut` (changes them) and `FnOnce` (consumes them, so it can run only once). A function that accepts a closure declares which trait it needs, for example `f: impl Fn(i32) -> i32`.

## Iterators

An iterator produces a sequence of values one at a time. A pipeline is built from three kinds of parts:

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

This style resembles a Python list comprehension or a Java stream. The `**n` is needed because `iter()` yields `&i32` and `filter` hands its closure a reference to that item. To avoid long type annotations, `collect::<Vec<_>>()` (the "turbofish") lets the compiler fill in the `_`.

Iterators are lazy: building a chain does no work, and only a consumer drives it, and only as far as it needs:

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

The output shows `computing 1`, `computing 2` and then `[1, 4]`. Because the compiler turns such chains into loops as fast as hand-written ones, speed is no reason to avoid them.

`collect` builds whatever collection the type says: a `Vec`, a `HashMap`, a `String`, or even a `Result<Vec<_>, _>` that stops at the first error.

## Sorting

`v.sort()` sorts by the natural order, `v.sort_by(|a, b| ...)` takes a comparison closure that returns an `Ordering`, and `v.sort_by_key(|x| ...)` sorts by a derived key. Several criteria are combined by chaining them with `Ordering::then_with`. Floats have no total order because of `NaN`, so `sort` does not accept them, and `sort_by(|a, b| a.total_cmp(b))` is used instead.

## Further reading

The Rust Book, chapters 8 and 13.
