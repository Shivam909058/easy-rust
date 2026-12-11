# Send and Sync

How does the compiler know that an `Arc` may cross threads and an `Rc` may not?
Two marker traits, which have no methods:

- A type is **`Send`** if a value of it can be moved to another thread.
- A type is **`Sync`** if `&T` can be used from several threads at once.

Almost every type is both. A type built only of `Send` and `Sync` parts is
`Send` and `Sync` automatically, so you rarely write these traits yourself.

The exceptions are the types that would not be safe. `Rc` updates its count
without any protection, so it is neither:

```rt,compile_fail
use std.rc.Rc
use std.thread

fn main() {
    let shared = Rc.new(5)
    let worker = thread.spawn(move || print(shared))
    worker.join().unwrap()
}
```

The error says that `Rc<i32>` cannot be sent between threads safely. Use `Arc`
instead. `RefCell` is `Send` but not `Sync`; use `Mutex` or `RwLock`.

Implementing `Send` or `Sync` by hand is `unsafe`, because you are promising
something the compiler cannot check. See
[Advanced Features](ch20-00-advanced.md).

## Summary

- `thread.spawn` starts a thread; `join` waits for it; `thread.scope` allows
  borrowing.
- Channels send values from one thread to another.
- `Arc<Mutex<T>>` shares data that several threads change.
- `Send` and `Sync` let the compiler reject unsafe sharing.
