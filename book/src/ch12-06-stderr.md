# Writing Error Messages to Standard Error

So far every message, results and errors alike, went through `print`. That
works on a screen, but it breaks down when the output goes somewhere else.

A terminal program has two output streams:

- *standard output* (stdout) for the program's results, written by `print`;
- *standard error* (stderr) for diagnostics and errors, written by `eprint`.

Both show up on the screen by default. The difference matters when a user
redirects stdout to a file:

```sh
rt run > output.txt
```

Here the user did not give any arguments, so we expect the "not enough
arguments" error. With the current code, that message is in `output.txt` and the
screen shows nothing. Not what anyone wants: error messages should stay on the
screen.

## Printing errors with eprint

`eprint` works like `print` but writes to stderr. Change both places in `main`
that report an error:

```rt,should_panic
fn run() -> ! {
    let text = std.fs.read_to_string("no/such/file")?
    print(text)
}

fn main() {
    if let Err(e) = run() {
        eprint("Application error: {e}")
        std.process.exit(1)
    }
}
```

The program ends with exit code 1, so this block counts as a failing program
for the book's test; that is the point of it.

Run it with stdout redirected into a file:

```sh
rt run > output.txt
```

```text
Application error: No such file or directory (os error 2)
```

The error appears on the screen, and `output.txt` stays empty. Now a run that
succeeds:

```sh
rt run -- frog poem.txt > output.txt
```

The screen shows nothing, and `output.txt` holds:

```text
How public, like a frog
```

`print` wrote to the file, `eprint` writes to the screen. Scripts rely on this:
a pipeline such as `minigrep frog poem.txt | sort` should sort the matches, not
the error messages.

## Exit codes

Notice that both error paths call `std.process.exit(1)`. The exit code is how a
shell script knows what happened. By convention 0 means success and anything
else means failure. After a run in a POSIX shell you can see it with `echo $?`.

## The finished project

Here is the whole `minigrep` as it stands. `src/lib.rt`:

```rt,ignore
use std.env
use std.fs

struct Config {
    query: str
    file_path: str
    ignore_case: bool

    fn build(ref args: list[str]) -> Config! {
        if args.len() < 3 {
            return Err("not enough arguments")
        }
        let query = args[1].clone()
        let file_path = args[2].clone()
        let ignore_case = env.var("IGNORE_CASE").is_ok()
        Config(query: query, file_path: file_path, ignore_case: ignore_case)
    }
}

fn run(ref config: Config) -> ! {
    let contents = fs.read_to_string(ref config.file_path)?

    let results = if config.ignore_case {
        search_case_insensitive(ref config.query, ref contents)
    } else {
        search(ref config.query, ref contents)
    }

    for line in results {
        print(line)
    }
}

fn search(ref query: str, ref contents: str) -> list[str] {
    var results: list[str] = []
    for line in contents.lines() {
        if line.contains(query) {
            results.push(line.to_string())
        }
    }
    results
}

fn search_case_insensitive(ref query: str, ref contents: str) -> list[str] {
    let query = query.to_lowercase()
    var results: list[str] = []
    for line in contents.lines() {
        if line.to_lowercase().contains(ref query) {
            results.push(line.to_string())
        }
    }
    results
}
```

`src/main.rt`:

```rt,ignore
use minigrep.{Config, run}

fn main() {
    let args: list[str] = std.env.args().collect()

    let config = Config.build(ref args).unwrap_or_else(|err| {
        eprint("Problem parsing arguments: {err}")
        std.process.exit(1)
    })

    if let Err(e) = run(ref config) {
        eprint("Application error: {e}")
        std.process.exit(1)
    }
}
```

Add the `test` blocks from the last two sections at the bottom of `lib.rt` and
`rt test` checks both search functions.

## Summary

In this chapter you built a real command line tool. You read arguments and an
environment variable, read a file, and moved the logic into a library with tests.
Errors are values: `Config.build` and `run` return them, and only `main`
decides to print a message to stderr and exit with a failing code.

It also reviewed ideas from earlier chapters: ownership and borrowing in the
`ref` parameters, structs for the settings, `T!` for failure, and modules for
the library. The next chapter adds two language features that make code like
`search` shorter: [closures and iterators](ch13-00-functional-features.md).
