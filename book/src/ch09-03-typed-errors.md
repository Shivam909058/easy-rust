# Typed Errors

`T!` can carry any error. That is what a program usually wants: pass the error
up, add context, print it. A library, or any code whose caller reacts
differently to different failures, wants errors the caller can tell apart. For
that, define an error type and return Rust's `Result<T, E>`.

## An error enum

```rt
enum BankError {
    Insufficient(missing: int)
    Frozen
}

fn withdraw(balance: int, amount: int, frozen: bool) -> Result<int, BankError> {
    if frozen {
        return Err(BankError.Frozen)
    }
    if amount > balance {
        return Err(BankError.Insufficient(amount - balance))
    }
    balance - amount
}

fn main() {
    for amount in [30, 80] {
        match withdraw(50, amount, false) {
            Ok(left) => print("left: {left}")
            Err(BankError.Insufficient(m)) => print("short by {m}")
            Err(BankError.Frozen) => print("account is frozen")
        }
    }
}
```

```output
left: 20
short by 30
```

As with `T!`, you return the plain value on success and RT wraps it in `Ok`.
`Err(...)` is written as it is. Because `match` must cover every variant,
adding a new kind of error makes the compiler point at every place that needs
to handle it.

## Making it a real error with thiserror

An enum like the one above cannot be turned into a `T!` error with `?`: it
lacks a message and does not implement Rust's `Error` trait. The `thiserror`
crate writes both for you. Add it with `rt add thiserror`:

```rt
use thiserror.Error

@derive(Error)
enum ConfigError {
    @error("missing key {0}")
    Missing(str),
    @error("{key} is not a number")
    NotNumber(key: str),
}

fn port(ref text: str) -> Result<int, ConfigError> {
    let Some(value) = text.strip_prefix("port=") else {
        return Err(ConfigError.Missing("port"))
    }
    match value.parse::<int>() {
        Ok(n) => Ok(n)
        Err(_) => Err(ConfigError.NotNumber(key: "port"))
    }
}

fn start(ref text: str) -> ! {
    let n = port(ref text)?
    print("listening on {n}")
}

fn main() {
    for text in ["port=80", "port=abc", "host=x"] {
        if let Err(e) = start(ref text) {
            print("error: {e}")
        }
    }
}
```

```output
listening on 80
error: port is not a number
error: missing key port
```

`@error("...")` sets the message each variant prints. Because `ConfigError` is
now a real error, `?` in `start` converts it into a `T!` error automatically.

## Wrapping other errors

A typed error often wraps errors from other code. Give the variant a field for
the original error and mark it `@from`. thiserror then writes the conversion, so
`?` turns the original error into your variant by itself:

```rt
use thiserror.Error

@derive(Debug, Error)
@noderive
enum LoadError {
    @error("cannot read the file: {0}")
    Io(@from std.io.Error),
    @error("bad number: {0}")
    Parse(@from std.num.ParseIntError),
}

fn load(ref path: str) -> Result<int, LoadError> {
    let text = std.fs.read_to_string(path)?
    let n = text.trim().parse::<int>()?
    n
}

fn main() {
    match load(ref "no/such/file") {
        Ok(n) => print(n)
        Err(e) => print(e)
    }
}
```

```output
cannot read the file: No such file or directory (os error 2)
```

Each `?` here sees a different error type, an I/O error on the first line and a
parse error on the second, and `@from` supplies both conversions. A type can
have only one `@from` variant per source error type.

`std.io.Error` cannot be cloned or compared, so this enum turns off RT's
automatic derives with `@noderive` and asks for `Debug` and `Error` itself.

### The alternative: map_err

Without `@from`, convert by hand with `map_err`, which changes the error inside
a result and leaves a success alone. It is useful when the same source error
should become different variants depending on where it happened:

```rt
use thiserror.Error

@derive(Debug, Error)
@noderive
enum LoadError {
    @error("cannot read the file")
    Io(std.io.Error),
    @error("bad number")
    Parse(std.num.ParseIntError),
}

fn load(ref path: str) -> Result<int, LoadError> {
    let text = std.fs.read_to_string(path).map_err(LoadError.Io)?
    let n = text.trim().parse::<int>().map_err(LoadError.Parse)?
    n
}

fn main() {
    match load(ref "no/such/file") {
        Ok(n) => print(n)
        Err(e) => print(e)
    }
}
```

```output
cannot read the file
```

## Which one to use

| Use | When |
|---|---|
| `T!` | applications: you report errors, rarely branch on their kind |
| `Result<T, MyError>` | libraries, or when callers act on each kind |

The two mix well: typed errors inside, `T!` at the top of the program.
