# Module 8: Smart pointers

So far every value had a single owner, and references were borrowed for a short time. That model covers most code, but some designs need more: a value whose size is unknown or that contains itself, a value with several owners (such as a node in a graph), or a value that must change while it is shared.

Smart pointers are types that wrap a value and add these abilities. Each one has a cost, so the simplest tool that works is the right choice.

## `Box<T>`: one owner, stored on the heap

`Box<T>` puts a value on the heap and owns it. The pointer has a fixed size, which makes recursive types possible. A list node that contains another list node would have infinite size, and the compiler rejects it because it must know the size of every type:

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

Besides recursive types, `Box<dyn Trait>` (module 6) is the other common use, and a tree whose children are `Option<Box<Node>>` is a typical example of the first.

## `Rc<T>`: several owners, single thread

`Rc<T>` is a reference-counted pointer, similar to what Python does for every object. `Rc::clone` does not copy the data: it adds one to a counter, and the value is freed when the counter reaches zero. Because the shared data is read-only, an `Rc` alone cannot be used to change it:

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

This prints `shared shared 2` and then `1`. An `Rc` cannot cross threads; module 9 covers its thread-safe sibling `Arc`.

Reference counting has one weakness: two `Rc` values that point to each other form a cycle, so neither counter reaches zero and the values are never freed. `Weak<T>` is a pointer that does not count towards the owners, and it breaks such cycles. A `Weak` can outlive its value, in which case trying to turn it back into an `Rc` yields nothing.

## `RefCell<T>`: mutation through a shared reference

Shared data is often meant to change as well. `RefCell<T>` allows this by moving the borrow checks from compile time to run time, a technique called interior mutability. `borrow()` gives a shared reference and `borrow_mut()` gives a mutable one. When the rules are broken, for example by two `borrow_mut()` calls alive at once, the program panics instead of failing to compile.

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

`RefCell` should be the last resort, because a run-time panic is a worse failure than a compile error. Many designs that seem to need it work after a small restructuring, such as passing `&mut` references down or returning values up.

## `Drop`: running code when a value dies

The `Drop` trait runs code when a value goes out of scope. It frees files, sockets and locks, which is how Rust does what Python does with `with` and Java does with `try-with-resources`, with no special syntax. Values drop in reverse order of declaration:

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

The output is `end of main`, `drop b`, `drop a`. The `drop` method cannot be called directly, but the function `drop(value)` moves the value away and thereby ends its life early.

## Choosing a pointer

| Need | Use |
|------|-----|
| Recursive type, or a big value moved cheaply | `Box<T>` |
| Several owners, one thread | `Rc<T>` |
| Change data behind a shared reference | `RefCell<T>`, usually inside an `Rc` |
| Several owners, several threads | `Arc<T>` (module 9) |

## Further reading

The Rust Book, chapter 15.
