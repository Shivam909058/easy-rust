# Advanced Types

RT's types are Rust's types with friendlier names. This section shows the tools
for shaping them.

## Newtypes for safety

A tuple struct around one value is a new type. The compiler then keeps apart
values that would otherwise both be `int`:

```rt
struct UserId(int)
struct OrderId(int)

fn describe(user: UserId, order: OrderId) -> str {
    "user {user.0} placed order {order.0}"
}

fn main() {
    print(describe(UserId(7), OrderId(42)))
}
```

```output
user 7 placed order 42
```

Swapping the two arguments is a compile error. The wrapper costs nothing at run
time: it has the same layout as the value inside.

## Type aliases

`type` gives a long type a short name. An alias is not a new type; it is
interchangeable with what it stands for.

```rt
type Job = Box<dyn Fn() + Send + 'static>
type Lookup<T> = map[str, list[T]]

fn run_all(ref jobs: list[Job]) {
    for job in jobs {
        job()
    }
}

fn main() {
    let jobs: list[Job] = [Box.new(|| print("first")), Box.new(|| print("second"))]
    run_all(ref jobs)

    var scores: Lookup<int> = {}
    scores.insert("ada", [90, 95])
    print(scores["ada"])
}
```

```output
first
second
[90, 95]
```

Libraries use aliases to fix one parameter of `Result`. `std.io.Result<T>` is
`Result<T, std.io.Error>`, and RT treats a function that returns it like a `T!`
function: you return the plain value and `?` passes errors up.

## never

`-> never` marks a function that never returns, because it loops forever,
panics or exits. It is Rust's `!`. Do not confuse it with `-> !`, which in RT
means "may fail, returns nothing".

```rt
fn stop(reason: str) -> never {
    print("stopping: {reason}")
    std.process.exit(0)
}

fn main() {
    let input = "done"
    let n: int = match input.parse::<int>() {
        Ok(n) => n
        Err(_) => stop("not a number")
    }
    print(n)
}
```

```output
stopping: not a number
```

A `never` expression fits wherever any type is expected, which is why the
`Err` arm above can stand in for an `int`. `return`, `break`, `continue` and
`panic` behave the same way.

## Dynamically sized types

`str` in Rust and slices `[T]` have no size known at compile time, so they live
behind a pointer: `&str`, `&[T]`, `Box<dyn Trait>`. RT hides most of this:
`str` is the owned `String`, and `ref` parameters give you `&str` and `&[T]`.

Generic parameters require sized types unless you relax the bound with
`?Sized`:

```rt
use std.fmt

fn show<T: ?Sized + fmt.Display>(value: &T) {
    print("value: {value}")
}

fn main() {
    show("a string slice")
    show(&42)
}
```

```output
value: a string slice
value: 42
```

## Summary

Newtypes make distinct types, aliases shorten names, `never` marks functions
that do not return, and `?Sized` lets a generic accept unsized types.
