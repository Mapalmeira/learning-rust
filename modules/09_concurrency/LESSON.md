# Module 9: Concurrency

Concurrent programs fail in ways that are hard to reproduce: when two threads change the same data at once, the result depends on timing, a defect known as a data race.

Languages such as Python, Java and Go handle this differently. Python threads avoid the worst of it through the global interpreter lock, which also prevents real parallelism.
Java protects shared data with `synchronized` and `volatile`, but nothing checks that every access is covered, and Go encourages channels ("share memory by communicating") while the compiler still lets two goroutines write the same variable.
Rust instead prevents data races at compile time, using the ownership and borrowing rules of the earlier modules, so a program that compiles has none. Logic errors such as deadlocks remain possible.

## Threads

`thread::spawn` starts an operating system thread and returns a handle, and `handle.join()` waits for the thread and returns its result.
Because the closure given to `spawn` may outlive the function that created it, it cannot borrow local variables and must own them instead, which the `move` keyword requests:

```rust
use std::thread;

fn main() {
    let data = vec![1, 2, 3];
    let handle = thread::spawn(move || data.iter().sum::<i32>());
    println!("{}", handle.join().unwrap());
}
```

Without `move`, the compiler rejects the program, because the thread might outlive `data`:

```rust,compile_fail
use std::thread;

fn main() {
    let data = vec![1, 2, 3];
    let handle = thread::spawn(|| println!("{data:?}"));
    handle.join().unwrap();
}
```

## Message passing

A channel connects threads without shared memory. The name `mpsc` stands for multiple producers, single consumer: the sender can be cloned, but there is only one receiver.
Sending a value moves it, so the sending thread cannot touch the value afterwards.

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || tx.send(id * 10).unwrap());
    }
    drop(tx); // the original sender must go away, or the receiver waits forever
    let mut received: Vec<i32> = rx.iter().collect();
    received.sort();
    println!("{received:?}");
}
```

The receiver's iterator ends only when every sender has been dropped, so forgetting the `drop(tx)` above is the classic mistake: the original sender stays alive and the program hangs.
Messages from different threads arrive in an unpredictable order, which is why the example sorts them.

## Shared state with `Arc<Mutex<T>>`

When threads must share data, two types work together. `Arc<T>` is `Rc<T>` with an atomic reference counter, which makes it safe to share across threads, and `Mutex<T>` lets one thread at a time reach the data inside it: `lock()` waits for its turn and returns a guard, and dropping the guard releases the lock.

In Java or Python the lock and the data it protects are separate objects, so the programmer must remember to take the lock. In Rust the data lives inside the mutex and cannot be read without locking it.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                *counter.lock().unwrap() += 1;
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    println!("{}", *counter.lock().unwrap());
}
```

The `unwrap()` on `lock()` deals with a poisoned mutex, the state left when another thread panicked while holding the lock.
Critical sections should stay short, and a thread should not hold one lock while waiting for another, because that can deadlock.

## `Send` and `Sync`

The compiler decides what is safe to share through two marker traits. A type is `Send` when it can move to another thread, and `Sync` when several threads can hold `&T` at once.
The compiler implements both automatically for types built from parts that have them, so `Rc`, whose counters are not atomic, is neither:

```rust,compile_fail
use std::rc::Rc;
use std::thread;

fn main() {
    let rc = Rc::new(1);
    thread::spawn(move || println!("{rc}")).join().unwrap();
}
```

The error reports that `Rc<i32>` cannot be sent between threads safely, and this check is the mechanism that turns data races into compile errors.

## Scoped threads

Threads may borrow local data when they are certain to finish before the function returns. `thread::scope` provides that guarantee by joining every thread spawned inside it, which removes the need for `move` and `Arc`:

```rust
use std::thread;

fn main() {
    let numbers = vec![1, 2, 3, 4];
    let (left, right) = numbers.split_at(2);
    let (a, b) = thread::scope(|scope| {
        let first = scope.spawn(|| left.iter().sum::<i32>());
        let second = scope.spawn(|| right.iter().sum::<i32>());
        (first.join().unwrap(), second.join().unwrap())
    });
    println!("{a} {b}");
}
```

## Beyond this module

`RwLock` allows many readers or one writer, and atomic types such as `AtomicUsize` update a single number without a lock.
Rust's `async`/`await` is a separate model that runs many tasks on few threads, similar to Python's asyncio. It requires a runtime library such as `tokio` and is not covered by this course, although the ownership ideas of this module carry over to it.

## Further reading

The Rust Book, chapter 16.
