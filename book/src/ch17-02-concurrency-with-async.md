# Concurrency with async

## join!: wait for several futures

`tokio.join!` runs several futures at the same time and waits for all of them.
The total time is that of the slowest, not the sum.

```rt
use std.time.Duration

async fn step(name: str, millis: u64) -> str {
    tokio.time.sleep(Duration.from_millis(millis)).await
    print("{name} finished")
    name
}

async fn main() {
    let (a, b) = tokio.join!(step("slow", 60), step("fast", 10))
    print(a, b)
}
```

```output
fast finished
slow finished
slow fast
```

The results come back in the order you wrote the futures, whichever finished
first. For futures that return errors, `tokio.try_join!` stops at the first one.

## spawn: independent tasks

`tokio.spawn` starts a *task*, which runs on its own, possibly on another thread.
You get a handle that you can `.await` for the result.

```rt
use std.time.Duration

async fn main() -> ! {
    let id = 7
    let task = tokio.spawn(async move {
        tokio.time.sleep(Duration.from_millis(10)).await
        id * 2
    })
    print("task {id} started")
    print(task.await?)
}
```

```output
task 7 started
14
```

A task must own what it uses, hence `async move`. Unlike a thread, a task costs
very little, so a program can have hundreds of thousands.

## select!: the first to finish

`tokio.select!` waits for several futures and runs the branch of the first one
that completes. The others are cancelled. A typical use is a time limit:

```rt
use std.time.Duration

async fn slow_answer() -> int {
    tokio.time.sleep(Duration.from_secs(5)).await
    42
}

async fn main() {
    tokio::select! {
        n = slow_answer() => println!("answer: {}", n),
        _ = tokio::time::sleep(Duration::from_millis(20)) => println!("timed out"),
    }
}
```

```output
timed out
```

The contents of a macro with braces are Rust, so write `::` and `println!`
inside `select!`. For a time limit alone, `tokio.time.timeout(limit, future)` is
shorter.

## Sharing between tasks

Use `Arc` as with threads. Tokio has its own `Mutex` in `tokio.sync`; you need it
only if you hold the lock across an `.await`. Otherwise the standard one is
fine.
