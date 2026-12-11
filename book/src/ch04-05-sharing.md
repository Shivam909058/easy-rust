# Sharing Data Safely

Copies keep the parts of a program independent: nothing you do to your value
can change someone else's. Most of the time that is exactly what you want.
Sometimes you want the opposite. Several worker threads add to one counter,
every request handler of a web server reads the same configuration, a cache is
filled by one task and read by others. These parts of the program must see the
*same* data, including each other's changes.

This section explains why RT, like Rust, makes you say so explicitly, and how to
do it with `Arc`, `Mutex` and `RwLock`.

## Copies don't share

Start with what happens by default. A thread that captures a list gets its own
copy, so its changes never reach the rest of the program:

```rt
use std.thread

fn main() {
    let log = ["start"]
    let worker = thread.spawn(move || {
        var mine = log
        mine.push("worker was here")
        mine.len()
    })
    print(worker.join().unwrap())
    print(log)
}
```

```output
2
["start"]
```

The worker's list grew to two entries; `main`'s list still has one. This is
safe: two threads never touch the same list, so they cannot get in each other's
way. But it is not sharing.

## Why sharing needs special types

Imagine RT let both threads push to the *same* list with no coordination. A push
reads the list's length, writes the new element, and stores the new length. If
two threads do that at the same moment, both can read the same length and write
to the same slot: one element is lost, or the list's memory is corrupted while
it is being moved to a bigger block. That is the data race described in
[What Is Ownership?](ch04-01-what-is-ownership.md), and it is why Rust refuses
to compile code where two threads could change the same value without
coordination.

RT keeps that guarantee. It does not relax Rust's rules for threads; it gives
you copies by default, and when you want sharing, you use the same tools as in
Rust:

- **`Arc<T>`**, an *atomically reference-counted* pointer. It lets several
  owners hold the same value. It counts its owners and frees the value when the
  last one goes away. The count is updated atomically, so it works across
  threads. An `Arc` on its own gives read-only access.
- **`Mutex<T>`**, a *mutual exclusion* lock. Only one thread at a time can get
  at the value inside. `lock()` waits for its turn and returns a *guard*; the
  lock is released as soon as the guard goes away.
- **`RwLock<T>`**, a *read-write* lock. Any number of readers at once, or one
  writer.

The usual combination is `Arc<Mutex<T>>`: shared (`Arc`) and changeable one
thread at a time (`Mutex`).

## Copying an Arc shares the value

Here is where RT's copies and `Arc` fit together. RT copies values with Rust's
`clone`, and cloning an `Arc` does not copy the value inside it: it copies the
pointer and adds one to the count. Every copy of an `Arc` is another handle to
the *same* value.

```rt
use std.sync.{Arc, Mutex}

fn add_item(cart: Arc<Mutex<list[str]>>, item: str) {
    cart.lock().unwrap().push(item)
}

fn main() {
    let cart = Arc.new(Mutex.new([]))
    add_item(cart, "milk")
    add_item(cart, "eggs")
    print(cart.lock().unwrap())
    print("handles: {Arc.strong_count(ref cart)}")
}
```

```output
["milk", "eggs"]
handles: 1
```

`add_item` receives a copy of `cart`, as always, but the copy points to the same
list, so both items end up in it. Each copy is dropped when `add_item` returns,
which is why only one handle is left at the end. Compare this with a plain
`list[str]` parameter, where the function would push to its own copy and the
caller would see nothing.

`Arc` by itself only allows reading. Trying to change the value through it is an
error, because another handle could be reading at the same moment:

```rt,compile_fail
use std.sync.Arc

fn main() {
    let cart = Arc.new(["milk"])
    let other = cart
    other.push("eggs")
    print(cart)
}
```

```text
error[E0596]: cannot borrow data in an `Arc` as mutable
  --> src/main.rt:6
  |
6 |     other.push("eggs")
  |     ^ cannot borrow as mutable
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Arc<Vec<String>>`
```

Put a `Mutex` or an `RwLock` inside the `Arc`, as in the cart example, and
change the value through the lock.

## Threads sharing a counter

With `Arc<Mutex<T>>`, several threads can update one value. Each thread's
`move` closure needs its own handle to the counter, and RT gives it one
automatically, because the closure runs in a loop and `counter` is used again
afterwards:

```rt
use std.sync.{Arc, Mutex}
use std.thread

fn main() {
    let counter = Arc.new(Mutex.new(0))
    var handles = []
    for _ in 0..4 {
        handles.push(thread.spawn(move || {
            for _ in 0..1000 {
                *counter.lock().unwrap() += 1
            }
        }))
    }
    for h in handles {
        h.join().unwrap()
    }
    print("total: {counter.lock().unwrap()}")
    print("handles: {Arc.strong_count(ref counter)}")
}
```

```output
total: 4000
handles: 1
```

The Rust that RT generates for the loop shows the handle being copied for each
thread, the line you would write by hand in Rust:

```rust
    for _ in 0..4 {
        handles.push(thread::spawn({ let counter = counter.clone(); move || {
            for _ in 0..1000 {
                *counter.lock().unwrap() += 1;
            }
        } }));
    }
```

Each `counter.lock().unwrap()` waits until no other thread holds the lock, and
the lock is released at the end of the line, when the guard goes away. The
four threads take turns, so no update is lost and the total is always 4000.
The `*` reaches through the guard to the number inside, as in Rust.

## Many readers: RwLock

When data is read far more often than it is written, an `RwLock` lets all the
readers in at once:

```rt
use std.sync.{Arc, RwLock}
use std.thread

struct Settings {
    greeting: str
    excited: bool
}

fn main() {
    let settings = Arc.new(RwLock.new(Settings(greeting: "hello", excited: false)))
    var workers = []
    for id in 1..=3 {
        workers.push(thread.spawn(move || {
            let s = settings.read().unwrap()
            let mark = if s.excited { "!" } else { "." }
            "{s.greeting} from worker {id}{mark}"
        }))
    }
    for w in workers {
        print(w.join().unwrap())
    }
    settings.write().unwrap().excited = true
    print("excited now: {settings.read().unwrap().excited}")
}
```

```output
hello from worker 1.
hello from worker 2.
hello from worker 3.
excited now: true
```

`read()` returns a guard for reading, and several threads may hold one at the
same time. `write()` waits until there are no readers left and then gives one
thread a guard for changing the value.

## Values that cannot be copied

A lock on its own cannot be copied. A copy of a `Mutex` would be a second,
unrelated lock, and the two threads would no longer coordinate, which defeats
the purpose. So if RT needs to copy one, the program does not compile:

```rt,compile_fail
use std.sync.Mutex
use std.thread

fn main() {
    let total = Mutex.new(0)
    let worker = thread.spawn(move || {
        *total.lock().unwrap() += 1
    })
    worker.join().unwrap()
    print(total.lock().unwrap())
}
```

```text
error[E0599]: no method named `clone` found for struct `std::sync::Mutex<T>` in the current scope
  --> src/main.rt:6
  |
6 |     let worker = thread.spawn(move || {
  |     ^ method not found in `std::sync::Mutex<{integer}>`
```

The thread needs its own handle to `total` because `main` uses `total` again
afterwards, and a `Mutex` has no `clone`. The fix is to wrap it in an `Arc`:
`let total = Arc.new(Mutex.new(0))`. The same error, "no method named `clone`",
appears for other values that cannot be copied, such as open files and network
connections: hand them over only once, or pass them with `ref` or `mut`.

Locks protect you from data races, not from every concurrency bug. If one thread
holds lock A while waiting for lock B, and another holds B while waiting for A,
both wait forever: a *deadlock*. Keep the time you hold a guard short, and take
locks in the same order everywhere.

## Choosing a tool

| You want | Use |
|---|---|
| independent values | plain values: the default copies |
| a function to read or change your value during a call | `ref` and `mut` parameters |
| several owners reading the same value, across threads | `Arc<T>` |
| several threads changing the same value | `Arc<Mutex<T>>` |
| many readers, occasional writers | `Arc<RwLock<T>>` |
| threads that pass results to each other | channels ([Message Passing](ch16-02-message-passing.md)) |
| several owners in a single thread | `Rc<T>` and `RefCell<T>` ([Smart Pointers](ch15-00-smart-pointers.md)) |

All of these are Rust's own types, used in RT without any change. Their full
story is told in [Fearless Concurrency](ch16-00-concurrency.md).
