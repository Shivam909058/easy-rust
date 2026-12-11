# Unrecoverable Errors with panic

A *panic* stops the program: it prints a message and the place where it
happened, and exits with an error code. Use it when continuing would be wrong.

## Calling panic

```rt,should_panic
fn main() {
    print("starting")
    panic("the reactor is on fire")
}
```

Running this prints `starting`, then a message like:

```text
thread 'main' panicked at src/main.rt:3:
the reactor is on fire
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

The location is a line in your `.rt` file: `rt run` translates the position in
the generated Rust back to your source.

The message can use interpolation, like any string: `panic("bad id {id}")`.

## Panics you did not write

Most panics come from operations that cannot succeed: indexing past the end of
a list, reading a missing map key, or dividing an integer by zero.

```rt,should_panic
fn main() {
    let totals = [10, 20, 30]
    let which = 3
    print(totals[which])
}
```

```text
index out of bounds: the len is 3 but the index is 3
```

In some languages this would silently read unrelated memory. Here the program
stops at the first wrong step.

## unwrap and expect

An optional value (`T?`) or a result (`T!`) may not hold what you want.
`unwrap()` says "give me the value, and panic if there is none". `expect` does
the same with your own message, which makes the failure easier to understand:

```rt,should_panic
fn main() {
    let port: int = "eighty".parse().expect("PORT must be a number")
    print(port)
}
```

## todo and unreachable

`todo()` marks code you have not written yet, and `unreachable()` marks a place
your logic says can never be reached. Both panic if they run:

```rt
fn describe(n: int) -> str {
    match n % 2 {
        0 => "even"
        1 | -1 => "odd"
        _ => unreachable()
    }
}

fn main() {
    print(describe(7))
}
```

```output
odd
```

## Seeing how you got there

Set `RUST_BACKTRACE=1` to print the chain of calls that led to a panic:

```sh
RUST_BACKTRACE=1 rt run
```

When a panic happens, Rust *unwinds*: it walks back through the calls and
cleans up each function's values. If you prefer the program to stop at once and
produce a smaller binary, add this to `rt.toml`:

```toml
[profile.release]
panic = "abort"
```
