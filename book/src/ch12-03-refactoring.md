# Refactoring for Modularity and Errors

Four things are worth improving before we add features:

1. `main` does too much. A function should do one thing.
2. `query` and `file_path` are settings, not logic. They belong together in a
   struct with clear names.
3. A missing argument should produce a helpful message, not a crash.
4. Errors from reading the file should be reported in one place.

A common shape for command line programs solves all four:

- Split the program into `src/main.rt` and `src/lib.rt`.
- Keep the argument parsing in `main.rt` while it is small.
- When the logic grows, move it to `lib.rt` so that it can be tested.
- `main` should only call the library and report errors.

## Grouping the settings

A struct with a function that builds it from the arguments gives the pieces a
name:

```rt
struct Config {
    query: str
    file_path: str

    fn build(ref args: list[str]) -> Config {
        let query = args[1].clone()
        let file_path = args[2].clone()
        Config(query: query, file_path: file_path)
    }
}

fn main() {
    let args: list[str] = ["minigrep", "frog", "poem.txt"]
    let config = Config.build(ref args)
    print("{config.query} in {config.file_path}")
}
```

```output
frog in poem.txt
```

The example uses a fixed list so that it runs anywhere. In the project, write
`let args: list[str] = std.env.args().collect()`.

The function is called `build`, not `new`, on purpose. People expect `new` to
never fail, and we are about to make this function fail.

## Returning an error instead of crashing

Make `build` return `Config!` ("a `Config`, or an error") and check the number
of arguments first:

```rt
struct Config {
    query: str
    file_path: str

    fn build(ref args: list[str]) -> Config! {
        if args.len() < 3 {
            return Err("not enough arguments")
        }
        let query = args[1].clone()
        let file_path = args[2].clone()
        Config(query: query, file_path: file_path)
    }
}

fn main() {
    let args: list[str] = ["minigrep", "frog"]
    match Config.build(ref args) {
        Ok(config) => print("{config.query} in {config.file_path}")
        Err(e) => print("problem: {e}")
    }
}
```

```output
problem: not enough arguments
```

Compare this with the Rust version of the same function. There, you write
`Result<Config, &'static str>`, wrap the success in `Ok(...)` and the failure in
`Err(...)`. In RT, `Err("...")` makes the error from any text, and the last line
`Config(...)` is wrapped in `Ok` for you.

## Reporting the error from main

If `main` simply returned the error, the user would see a technical dump.
Instead, `main` handles the `Err` itself and prints a message of our choosing.
`unwrap_or_else` runs a closure when the result is an error. A
closure is a small function written inline between `|` characters; the next
chapter covers them.

```rt,no_run
struct Config {
    query: str
    file_path: str

    fn build(ref args: list[str]) -> Config! {
        if args.len() < 3 {
            return Err("not enough arguments")
        }
        let query = args[1].clone()
        let file_path = args[2].clone()
        Config(query: query, file_path: file_path)
    }
}

fn main() {
    let args: list[str] = std.env.args().collect()

    let config = Config.build(ref args).unwrap_or_else(|err| {
        print("Problem parsing arguments: {err}")
        std.process.exit(1)
    })

    print("Searching for {config.query}")
    print("In file {config.file_path}")
}
```

```sh
rt run
```

```text
Problem parsing arguments: not enough arguments
```

`std.process.exit(1)` stops the program at once with exit code 1, which is the
convention for "something went wrong". Shell scripts and CI systems check that
code. The closure never returns a `Config` on that path, so the types still add
up.

## Extracting run

Now pull the program's real work out of `main`. `run` takes the `Config`,
reads the file and prints it. It returns `-> !`, so a failure in reading
goes back to the caller with `?`:

```rt,no_run
use std.fs

struct Config {
    query: str
    file_path: str

    fn build(ref args: list[str]) -> Config! {
        if args.len() < 3 {
            return Err("not enough arguments")
        }
        let query = args[1].clone()
        let file_path = args[2].clone()
        Config(query: query, file_path: file_path)
    }
}

fn run(ref config: Config) -> ! {
    let contents = fs.read_to_string(ref config.file_path)?
    print("With text:\n{contents}")
}

fn main() {
    let args: list[str] = std.env.args().collect()

    let config = Config.build(ref args).unwrap_or_else(|err| {
        print("Problem parsing arguments: {err}")
        std.process.exit(1)
    })

    if let Err(e) = run(ref config) {
        print("Application error: {e}")
        std.process.exit(1)
    }
}
```

We use `if let Err(e)` instead of `unwrap_or_else` here because `run` returns
nothing on success, so there is no value to unwrap. `main` now does three small
things: collect the arguments, build the config, run. Every failure ends with a
message and exit code 1.

Run with a missing file:

```sh
rt run -- frog nothere.txt
```

```text
Application error: No such file or directory (os error 2)
```

## Moving code into a library

So far everything is in `main.rt`. Move everything except `main` into
`src/lib.rt`. A package with both `src/main.rt` and `src/lib.rt` is a library
and a program that uses it; they share the package's name. `rt new` made
`src/main.rt` for you; create `src/lib.rt` yourself.

`src/lib.rt`:

```rt,ignore
use std.fs

struct Config {
    query: str
    file_path: str

    fn build(ref args: list[str]) -> Config! {
        if args.len() < 3 {
            return Err("not enough arguments")
        }
        let query = args[1].clone()
        let file_path = args[2].clone()
        Config(query: query, file_path: file_path)
    }
}

fn run(ref config: Config) -> ! {
    let contents = fs.read_to_string(ref config.file_path)?
    print("With text:\n{contents}")
}
```

`src/main.rt`:

```rt,ignore
use minigrep.{Config, run}

fn main() {
    let args: list[str] = std.env.args().collect()

    let config = Config.build(ref args).unwrap_or_else(|err| {
        print("Problem parsing arguments: {err}")
        std.process.exit(1)
    })

    if let Err(e) = run(ref config) {
        print("Application error: {e}")
        std.process.exit(1)
    }
}
```

Everything in a `.rt` file is public by default, so `main.rt` can import
`Config` and `run` from the library with `use minigrep.{...}`. See
[paths and use](ch07-03-paths-and-use.md) and [privacy](ch07-04-privacy.md).
The library can have tests, which is what the next section needs. The code was
moved, not changed, so the program behaves as before.
