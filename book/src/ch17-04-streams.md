# Streams and Channels

A *stream* is the async version of an iterator: values arrive one at a time, and
you wait for each.

## Async channels

Tokio's channels are the most common source of such a sequence. `recv().await`
waits without blocking the thread, and returns `None` once every sender is gone.

```rt
use tokio.sync.mpsc

async fn main() -> ! {
    let (tx, mut rx) = mpsc.channel(8)

    let producer = tokio.spawn(async move {
        for word in ["alpha", "beta", "gamma"] {
            tx.send(word).await.unwrap()
        }
    })

    while let Some(word) = rx.recv().await {
        print("received {word}")
    }
    producer.await?
}
```

```output
received alpha
received beta
received gamma
```

The number `8` is the channel's capacity. When it is full, `send` waits until the
receiver catches up. This is called *backpressure*, and it stops a fast producer
from filling memory.

Tokio also has `oneshot` for a single reply, `broadcast` where every receiver
sees every message, and `watch` for the latest value of something.

## Ticking

An interval is a stream of ticks, useful for periodic work:

```rt
use std.time.Duration

async fn main() {
    var timer = tokio.time.interval(Duration.from_millis(10))
    for n in 1..=3 {
        timer.tick().await
        print("tick {n}")
    }
}
```

```output
tick 1
tick 2
tick 3
```

## The Stream trait

Rust has an `async` counterpart of `Iterator` called `Stream`, with `map`,
`filter` and similar methods. It is not in the standard library yet. Add the
`tokio-stream` or `futures` crate for it:

```sh
rt add tokio-stream
```

```rt,ignore
use tokio_stream.StreamExt

async fn main() {
    var numbers = tokio_stream.iter([1, 2, 3]).map(|n| n * 10)
    while let Some(n) = numbers.next().await {
        print(n)
    }
}
```

For most programs, a channel and a `while let` loop are enough.

## Threads or async?

Use threads for work that keeps the processor busy, and async for work that
mostly waits, especially many network connections. One program can use both:
`spawn_blocking` runs blocking code from async code.

## Summary

- An `async fn` returns a future; `.await` runs it.
- `join!`, `select!`, `spawn` and `JoinSet` run work concurrently.
- Channels and `while let` handle sequences of values.
