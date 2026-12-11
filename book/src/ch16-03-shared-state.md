# Shared State

The other way for threads to cooperate is to use the same memory. Rust requires
that access to it is controlled, and so does RT.

## Mutex

A `Mutex<T>` (*mutual exclusion*) holds a value and lets one thread at a time
reach it. `lock()` waits for its turn and returns a *guard* that acts as a
reference to the value. When the guard goes out of scope, the lock is released.

```rt
use std.sync.Mutex

fn main() {
    let counter = Mutex.new(0)
    {
        let mut guard = counter.lock().unwrap()
        *guard += 1
    }
    print(*counter.lock().unwrap())
}
```

```output
1
```

`lock` returns an error only if another thread panicked while holding the lock.

## Arc

Several threads need to own the same mutex. `Rc` is not safe across threads, so
use `Arc<T>`, the *atomically* reference-counted pointer. A copy of an `Arc` is
another owner of the same value, which is what RT's automatic copy into a `move`
closure produces:

```rt
use std.sync.{Arc, Mutex}
use std.thread

fn main() {
    let counter = Arc.new(Mutex.new(0))
    var workers = []

    for _ in 0..10 {
        let counter = Arc.clone(&counter)
        workers.push(thread.spawn(move || {
            *counter.lock().unwrap() += 1
        }))
    }
    for worker in workers {
        worker.join().unwrap()
    }
    print(*counter.lock().unwrap())
}
```

```output
10
```

`Arc<Mutex<T>>` is the thread-safe counterpart of `Rc<RefCell<T>>`. When many
threads only read and few write, `RwLock<T>` is a better fit. For a single
number, the types in `std.sync.atomic` avoid a lock altogether.

## Deadlocks

Rust prevents data races, but not *deadlocks*: two threads that each hold a lock
the other wants wait forever. To avoid them, hold locks for as short a time as
you can, and when you need two, always take them in the same order.

[Sharing Data Safely](ch04-05-sharing.md) says more about choosing between
copies, channels and locks.
