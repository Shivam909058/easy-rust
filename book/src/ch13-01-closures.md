# Closures

A closure's parameters go between `|` characters. Types are usually inferred.
Unlike a `fn`, a closure can use variables from the code around it.

```rt
fn main() {
    let bonus = 10
    let add = |score: int| score + bonus
    print(add(5))
}
```

```output
15
```

## Closures as parameters

A function can accept a closure with the type `fn(A) -> B`:

```rt
fn apply_twice(f: fn(int) -> int, x: int) -> int {
    f(f(x))
}

fn main() {
    let step = 3
    print(apply_twice(|n| n + step, 10))
}
```

```output
16
```

## Capturing

A closure borrows or takes what it uses, as Rust decides. A `move` closure
takes ownership, which you need when it outlives the current function, for
example in a thread. In Rust you often clone by hand first. RT does it for you
when you use the variable again:

```rt
fn main() {
    let name: str = "worker"
    let task = std.thread.spawn(move || print("from {name}"))
    task.join().expect("thread failed")
    print("still have {name}")
}
```

```output
from worker
still have worker
```
