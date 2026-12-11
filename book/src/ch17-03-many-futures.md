# Working with Many Futures

`join!` needs you to write each future out. When you have a list of jobs, use a
`JoinSet`, which holds any number of tasks.

## Results as they finish

```rt
use tokio.task.JoinSet

async fn square(n: int) -> int {
    n * n
}

async fn main() -> ! {
    var set = JoinSet.new()
    for n in 1..=5 {
        set.spawn(square(n))
    }

    var results = []
    while let Some(result) = set.join_next().await {
        results.push(result?)
    }
    results.sort()
    print(results)
}
```

```output
[1, 4, 9, 16, 25]
```

`join_next` returns the task that finishes first, so we sort for a stable
result. It returns `None` when the set is empty. Dropping a `JoinSet` cancels the
tasks still in it.

## Results in order

To keep the order of the jobs, collect the handles in a list and await them one
by one. The tasks still run at the same time:

```rt
async fn double(n: int) -> int {
    n * 2
}

async fn main() -> ! {
    var handles = []
    for n in [3, 1, 2] {
        handles.push(tokio.spawn(double(n)))
    }
    for handle in handles {
        print(handle.await?)
    }
}
```

```output
6
2
4
```

## Limiting how many run

A thousand requests at once may overwhelm a server. A `Semaphore` hands out a
fixed number of permits, and each task waits for one:

```rt
use std.sync.Arc
use tokio.sync.Semaphore
use tokio.task.JoinSet

async fn main() -> ! {
    let permits = Arc.new(Semaphore.new(2))
    var set = JoinSet.new()
    for n in 1..=6 {
        let permits = Arc.clone(&permits)
        set.spawn(async move {
            let _permit = permits.acquire_owned().await.unwrap()
            n
        })
    }

    var total = 0
    while let Some(result) = set.join_next().await {
        total += result?
    }
    print(total)
}
```

```output
21
```

At most two tasks hold a permit at any time. A permit is returned when it is
dropped.

## Giving others a turn

A long loop without any `.await` never lets other tasks run on its thread. Call
`tokio.task.yield_now().await` now and then, or move the work to
`tokio.task.spawn_blocking`:

```rt
async fn main() -> ! {
    let total = tokio.task.spawn_blocking(|| {
        let mut sum: u64 = 0
        for i in 0..1_000_000u64 {
            sum += i
        }
        sum
    }).await?
    print(total)
}
```

```output
499999500000
```
