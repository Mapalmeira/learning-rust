# Module 9: Concurrency

Concurrent programs fail in ways that are hard to reproduce: two threads change the same data at once and the result depends on timing. This is a data race.

Python threads avoid the worst of it with the global interpreter lock, which also prevents real parallelism.
Java protects shared data with `synchronized` and `volatile`, and nothing checks that you did it everywhere.
Go encourages channels ("share memory by communicating"), but the compiler still lets two goroutines write the same variable.

Rust prevents data races at compile time. Ownership and borrowing, which you already know, do the work.
A program that compiles has no data races. Logic errors such as deadlocks remain possible.

## Threads

`thread::spawn` starts an operating system thread and returns a handle. `handle.join()` waits for the thread and returns its result.
The closure given to `spawn` may outlive the function that created it, so it cannot borrow local variables. It must own them, which you request with `move`:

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

A channel connects threads without shared memory. `mpsc` means multiple producers, single consumer: you can clone the sender, but there is one receiver.
Sending a value moves it, so the sender cannot touch it afterwards.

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

The receiver's iterator ends when every sender is dropped. Forgetting the `drop(tx)` above is the classic mistake: the program then hangs, because one sender is still alive.
Messages from different threads arrive in an unpredictable order, which is why the example sorts them.

## Shared state with `Arc<Mutex<T>>`

Sometimes threads need to share data. Two pieces are needed:

- `Arc<T>` is `Rc<T>` with an atomic counter, safe to share across threads.
- `Mutex<T>` allows one thread at a time to reach the data inside. `lock()` waits for its turn and returns a guard. When the guard is dropped, the lock is released.

In Java or Python, the lock and the data it protects are separate things, and you must remember to take the lock. In Rust the data lives inside the mutex. You cannot read it without locking.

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

`unwrap()` on `lock()` handles a poisoned mutex, the state after another thread panicked while holding the lock.
Keep critical sections short, and avoid holding one lock while waiting for another, as that can deadlock.

## `Send` and `Sync`

How does the compiler know what is safe? Two marker traits describe it. A type is `Send` when it can move to another thread, and `Sync` when several threads can hold `&T` at once.
The compiler implements them automatically for types built from safe parts. `Rc` has non-atomic counters, so it is neither:

```rust,compile_fail
use std::rc::Rc;
use std::thread;

fn main() {
    let rc = Rc::new(1);
    thread::spawn(move || println!("{rc}")).join().unwrap();
}
```

The error says that `Rc<i32>` cannot be sent between threads safely. This is the mechanism that turns data races into compile errors.

## Scoped threads

When threads finish before the function returns, they may borrow local data. `thread::scope` guarantees that, and removes the need for `move` and `Arc`:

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

`RwLock` allows many readers or one writer. Atomic types such as `AtomicUsize` update a single number without a lock.
Rust's `async`/`await` is a separate model for many tasks on few threads, similar to Python's asyncio. It needs a runtime library such as `tokio`, and this course does not cover it. The ownership ideas you learn here carry over.

## Exercises

Each exercise has its own file in [`src/`](src/), named `exNN_<name>.rs`, with its tests at the bottom. Run them all with `cargo test -p concurrency`, or one exercise with a filter such as `cargo test -p concurrency ex02`.

1. `parallel_sum` splits a vector into chunks and sums them in threads.
2. `count_with_mutex` has many threads increment one counter through `Arc<Mutex<_>>`.
3. `square_pipeline` connects the main thread and a worker with two channels.
4. `parallel_word_count` counts words in several texts in parallel and merges the results received through a channel.

### Review exercises

Exercises 5 to 12 practise this lesson again together with ideas from the earlier modules, so that they stay fresh. Each doc comment says which earlier exercise or module it reviews.

- [`ex05_squares_in_threads.rs`](src/ex05_squares_in_threads.rs): Spawn every thread first, then join them in order.
- [`ex06_scoped_max.rs`](src/ex06_scoped_max.rs): Scoped threads that borrow chunks of a slice.
- [`ex07_collect_messages.rs`](src/ex07_collect_messages.rs): `Arc<Mutex<Vec<_>>>`, unwrapped after the threads finish.
- [`ex08_multi_producer.rs`](src/ex08_multi_producer.rs): Several cloned `Sender`s feeding one channel.
- [`ex09_parallel_parse.rs`](src/ex09_parallel_parse.rs): Threads that return `Result`s, collected in order.
- [`ex10_shared_frequency.rs`](src/ex10_shared_frequency.rs): A shared `BTreeMap`, locked once per thread.
- [`ex11_run_jobs.rs`](src/ex11_run_jobs.rs): `Box<dyn FnOnce() + Send>` jobs run in threads.
- [`ex12_count_primes.rs`](src/ex12_count_primes.rs): Interleaved work split across scoped threads, plus module 1's prime test.

Run the tests a few times. A concurrency bug can pass once and fail later, and these tests are designed to be deterministic when your code is correct.

## Further reading

The Rust Book, chapter 16.
