# Module 8: Smart pointers

So far every value had one owner, and references were borrowed for a short time. That model covers most code, but some designs need more:

- a value whose size is unknown, or that contains itself,
- a value with several owners, such as a node in a graph,
- a value that must change while shared.

Smart pointers are types that wrap a value and add these abilities. Each one has a cost, so use the simplest tool that works.

## `Box<T>`: one owner, stored on the heap

`Box<T>` puts a value on the heap and owns it. The pointer has a fixed size, which solves recursive types.
A list node that contains another list node would have infinite size, because the compiler must know the size of every type:

```rust,compile_fail
enum List {
    Cons(i32, List),
    Nil,
}

fn main() {}
```

With a `Box`, a node holds a pointer of known size instead:

```rust
enum List {
    Cons(i32, Box<List>),
    Nil,
}
use List::{Cons, Nil};

fn sum(list: &List) -> i32 {
    match list {
        Cons(value, rest) => value + sum(rest),
        Nil => 0,
    }
}

fn main() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Nil))));
    println!("{}", sum(&list));
}
```

`Box<dyn Trait>`, from module 6, is the other common use. A tree whose children are `Option<Box<Node>>` appears in the first exercise.

## `Rc<T>`: several owners, single thread

`Rc<T>` is a reference-counted pointer, similar to what Python does for every object. `Rc::clone` does not copy the data. It adds one to a counter, and the value is freed when the counter reaches zero.
Shared data is read-only, so `Rc` alone cannot be changed:

```rust
use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("shared"));
    let b = Rc::clone(&a);
    println!("{} {} {}", a, b, Rc::strong_count(&a));
    drop(b);
    println!("{}", Rc::strong_count(&a));
}
```

This prints `shared shared 2` and then `1`. `Rc` cannot cross threads. Module 9 covers its thread-safe sibling `Arc`.
Two `Rc` values that point to each other form a cycle and are never freed. `Weak<T>` is a pointer that does not count, and it breaks such cycles.

## `RefCell<T>`: mutation through a shared reference

Sometimes you need to change a value that several owners share. `RefCell<T>` allows this by moving the borrow checks from compile time to run time (interior mutability).
`borrow()` gives a shared reference and `borrow_mut()` gives a mutable one. If the rules are broken, for example two `borrow_mut()` calls alive at once, the program panics instead of failing to compile.

Combined, `Rc<RefCell<T>>` is the standard way to share mutable data in single-threaded code:

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let shared = Rc::new(RefCell::new(vec![1]));
    let other = Rc::clone(&shared);
    other.borrow_mut().push(2);
    println!("{:?}", shared.borrow());
}
```

Reach for `RefCell` last. A run-time panic is a worse failure than a compile error, and many designs that seem to need `RefCell` work with a small restructuring: pass `&mut` references down, or return values up.

## `Drop`: running code when a value dies

The `Drop` trait runs your code when a value goes out of scope. It frees files, sockets and locks, which is how Rust does what Python does with `with` and Java does with `try-with-resources`, with no special syntax.
Values drop in reverse order of declaration:

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    let _b = Noisy("b");
    println!("end of main");
}
```

The output is `end of main`, `drop b`, `drop a`. You cannot call `drop` as a method, but the function `drop(value)` moves the value away and ends its life early.

## Choosing a pointer

| Need | Use |
|------|-----|
| Recursive type, or a big value moved cheaply | `Box<T>` |
| Several owners, one thread | `Rc<T>` |
| Change data behind a shared reference | `RefCell<T>`, usually inside an `Rc` |
| Several owners, several threads | `Arc<T>` (module 9) |

## Exercises

Each exercise has its own file in [`src/`](src/), named `exNN_<name>.rs`, with its tests at the bottom. Run them all with `cargo test -p smart_pointers`, or one exercise with a filter such as `cargo test -p smart_pointers ex02`.

1. `Bst` is a binary search tree built from `Option<Box<Node>>`. Implement `insert`, `contains` and `in_order`. Recursive helper functions defined inside the method are a good fit for `insert` and `in_order`.
2. `SharedLog` is a log that several handles share through `Rc<RefCell<Vec<String>>>`.
3. `Guard` implements `Drop` and records its own destruction. The tests check the reverse drop order.

### Review exercises

Exercises 4 to 9 practise this lesson again together with ideas from the earlier modules, so that they stay fresh. Each doc comment says which earlier exercise or module it reviews.

- [`ex04_cons_list.rs`](src/ex04_cons_list.rs): A recursive enum with `Box`, walked both recursively and with a loop.
- [`ex05_expression.rs`](src/ex05_expression.rs): An expression tree with `Box` children, evaluated with `?` on `Option`.
- [`ex06_shared_counter.rs`](src/ex06_shared_counter.rs): Two closures that share state through `Rc<RefCell<_>>`.
- [`ex07_pipeline.rs`](src/ex07_pipeline.rs): A `Vec` of `Box<dyn Fn>` built from names.
- [`ex08_family_tree.rs`](src/ex08_family_tree.rs): `Weak` parent links that do not create a cycle.
- [`ex09_registry.rs`](src/ex09_registry.rs): `Rc<RefCell<_>>` combined with `Drop`.

## Further reading

The Rust Book, chapter 15.
