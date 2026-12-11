# Futures and async

A *future* is a value that will have a result later. Calling an `async fn` does
not run it. It returns a future, and `.await` runs it until the result is there.

```rt
async fn greeting(name: str) -> str {
    "hello, {name}"
}

async fn main() {
    let future = greeting("Ada")
    print("nothing has run yet")
    print(future.await)
}
```

```output
nothing has run yet
hello, Ada
```

`async fn main` needs something to drive it, so RT adds `#[tokio::main]` for you,
which starts the Tokio runtime:

```rust
#[tokio::main]
async fn main() {
```

You can only use `.await` inside `async` functions and blocks.

## Waiting without blocking

At each `.await`, a future that is not ready steps aside and lets the thread do
other work. `tokio.time.sleep` is a future that becomes ready after a while:

```rt
use std.time.Duration

async fn fetch(id: int) -> str {
    tokio.time.sleep(Duration.from_millis(20)).await
    "item {id}"
}

async fn main() {
    let first = fetch(1).await
    let second = fetch(2).await
    print(first)
    print(second)
}
```

```output
item 1
item 2
```

These two calls still run one after the other: the second starts when the first
is done. The next section runs them together.

Do not call `std.thread.sleep` or do long computations inside async code. They
hold the thread, and every other future waiting for it stalls. Use the Tokio
versions, or `tokio.task.spawn_blocking` for blocking work.

## Errors

Async functions can return `T!` and use `?`, like any other function:

```rt
async fn parse(text: str) -> int! {
    let n: int = text.trim().parse()?
    n
}

async fn main() -> ! {
    let n = parse(" 42 ").await?
    print(n)
}
```

```output
42
```

## Async blocks

`async { ... }` makes a future on the spot, without a function:

```rt
async fn main() {
    let name = "Grace".to_string()
    let hello = async move { "hi {name}" }
    print(hello.await)
    print(name)
}
```

```output
hi Grace
Grace
```

`async move` gives the block its own values. As with `move` closures, RT copies
a value first when you use it again.
