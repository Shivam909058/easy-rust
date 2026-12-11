# Recoverable Errors with T! and ?

Most failures should not stop the program. A function reports them by returning
a *result*: either the value, or an error. In RT you write that return type as
`T!`: "a `T`, or an error".

```rt
fn parse_port(text: str) -> int! {
    let port: int = text.trim().parse()?
    if port < 1 or port > 65535 {
        return Err("port {port} is out of range")
    }
    port
}

fn main() {
    print(parse_port("8080"))
    print(parse_port("99999"))
}
```

```output
Ok(8080)
Err(port 99999 is out of range)
```

Three things happen here:

- `parse()` can fail. The `?` after it means "if this failed, return that error
  from `parse_port` now; otherwise give me the value".
- `Err("...")` makes an error of your own from any text.
- The last line is `port`, not `Ok(port)`. RT wraps the success value for you.
  `Ok(port)` also works.

`T!` is `anyhow::Result<T>` from the `anyhow` crate, which every project made
by `rt new` already depends on. RT turns the function above into:

```rust
pub fn parse_port(text: impl Into<String>) -> anyhow::Result<i64> {
    let text: String = text.into();
    let port: i64 = text.trim().parse()?;
    if port < 1 || port > 65535 {
        return Err(anyhow::anyhow!(format!("port {} is out of range", port)));
    }
    Ok(port)
}
```

## Handling a result with match

A result is an enum with two variants, `Ok` and `Err`, so `match` works on it:

```rt
fn half(n: int) -> int! {
    if n % 2 != 0 {
        return Err("{n} is odd")
    }
    n / 2
}

fn main() {
    for n in [10, 7] {
        match half(n) {
            Ok(h) => print("half of {n} is {h}")
            Err(e) => print("problem: {e}")
        }
    }
}
```

```output
half of 10 is 5
problem: 7 is odd
```

When you only need a fallback, `unwrap_or` is shorter than `match`:
`half(7).unwrap_or(0)`.

## Passing errors up with ?

Often the function that meets an error is not the one that knows what to do
about it. `?` sends it to the caller:

```rt
use std.fs

fn read_number(path: str) -> int! {
    let text = fs.read_to_string(path)?
    let n: int = text.trim().parse()?
    n
}

fn main() {
    let path = std.env.temp_dir().join("rt_book_number.txt")
    let name: str = path.display().to_string()
    fs.write(ref path, "42\n").expect("write failed")

    print(read_number(name))
    print(read_number("no/such/file"))
}
```

```output
Ok(42)
Err(No such file or directory (os error 2))
```

The two `?`s in `read_number` handle two different error types, one from
reading the file and one from parsing. Both fit into `T!` without any
conversion code.

## Adding context

"No such file or directory" does not say which file. Import `anyhow.Context`
and add a description on the way up:

```rt
use anyhow.Context

fn load(path: str) -> str! {
    let text = std.fs.read_to_string(ref path).context("could not read {path}")?
    text
}

fn main() {
    match load("no/such/file") {
        Ok(text) => print(text)
        Err(e) => {
            print(e)
            print("cause: {e.root_cause()}")
        }
    }
}
```

```output
could not read no/such/file
cause: No such file or directory (os error 2)
```

## ? and optional values

`?` also works inside a function that returns `T?`: on `None`, it returns
`None`. To use an optional value in a `T!` function, turn it into a result
with `ok_or`:

```rt
fn first_word(ref text: str) -> str? {
    let word = text.split_whitespace().next()?
    Some(word.to_string())
}

fn command(ref line: str) -> str! {
    let word = first_word(ref line).ok_or("empty line")?
    word
}

fn main() {
    print(command(ref "add 1 2"))
    print(command(ref "   "))
}
```

```output
Ok("add")
Err(empty line)
```

## main can fail

Write `fn main() -> !` to use `?` in `main`. `-> !` means "returns nothing, but
may fail". If `main` returns an error, the program prints it and exits with
code 1:

```rt,should_panic
fn main() -> ! {
    let text = std.fs.read_to_string("settings.conf")?
    print(text)
}
```
