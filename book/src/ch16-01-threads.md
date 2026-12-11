# Threads

A *thread* is a part of your program that runs independently of the others.
`thread.spawn` starts one and takes a closure with the work to do.

```rt
use std.thread

fn main() {
    let worker = thread.spawn(|| {
        for i in 1..4 {
            print("worker: {i}")
        }
    })
    for i in 1..3 {
        print("main: {i}")
    }
    worker.join().unwrap()
}
```

The order of the lines differs from run to run, because the operating system
decides which thread runs when. Do not write code that depends on it.

## Waiting for a thread

When `main` ends, the program ends, even if other threads are still working.
`thread.spawn` returns a *join handle*, and `join()` waits for that thread to
finish. It returns what the closure returned, or an error if the thread
panicked.

```rt
use std.thread

fn main() {
    let worker = thread.spawn(|| {
        var total = 0
        for i in 1..=100 {
            total += i
        }
        total
    })
    print("the sum is {worker.join().unwrap()}")
}
```

```output
the sum is 5050
```

## move closures

A spawned thread may outlive the function that created it, so it cannot borrow
that function's variables. Write `move` and the closure gets its own values:

```rt
use std.thread

fn main() {
    let numbers = [1, 2, 3]
    let worker = thread.spawn(move || {
        let total: int = numbers.iter().sum()
        total
    })
    print(worker.join().unwrap())
    print(numbers)
}
```

```output
6
[1, 2, 3]
```

In Rust, `numbers` would now be gone from `main`. RT sees that you use it again
and gives the thread a copy:

```rust
let numbers = vec![1, 2, 3];
let worker = {
    let numbers = numbers.clone();
    thread::spawn(move || {
        let total: i64 = numbers.iter().sum();
        total
    })
};
```

For threads that must see the same data, rather than copies, see
[Shared State](ch16-03-shared-state.md).

## Scoped threads

If the threads finish before the function returns, `thread.scope` lets them
borrow local variables. It waits for all of them at the closing brace:

```rt
use std.thread

fn main() {
    var left = 0
    var right = 0
    thread.scope(|s| {
        s.spawn(|| { left = 10 })
        s.spawn(|| { right = 20 });
    })
    print(left + right)
}
```

```output
30
```

The `;` after the last `spawn` says that the closure returns nothing; without it
the join handle would be its value. Each thread changes a different variable. If both tried to change `left`, the
program would not compile.
