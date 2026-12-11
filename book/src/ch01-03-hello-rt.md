# Hello, rt!

`rt` is RT's build tool and project manager. It plays the part that `cargo`
plays for Rust, and underneath it uses `cargo`. It creates projects, builds and
runs them, checks them for errors, runs tests, and manages dependencies. This
section creates a project with it and tours the commands you will use most.

## Creating a project with rt new

Go to the folder where you keep your code and ask `rt` for a new project:

```console
$ rt new hello_rt
Created RT project `hello_rt`

    cd hello_rt
    rt run

$ cd hello_rt
```

`rt new` made a folder with three files in it:

```text
hello_rt/
├── .gitignore
├── rt.toml
└── src/
    └── main.rt
```

`rt.toml` is the manifest, the same one you wrote by hand in the last section,
plus a dependencies section:

```toml
[package]
name = "hello_rt"
version = "0.1.0"
edition = "2024"

[dependencies]
anyhow = "1.0"
```

The `[dependencies]` section lists the crates your program uses. `rt new` adds
`anyhow` because RT's error type, `T!`, is built on it, and so are the tests
you will write in [Chapter 11](ch11-00-testing.md). You will add your own
dependencies in [Chapter 2](ch02-00-guessing-game.md).

`.gitignore` contains one line, `.rt/`, which keeps the generated folder out of
version control. `rt new` does not create a git repository; run `git init`
yourself when you want one.

`src/main.rt` already holds a program:

```rt
// Run me with: rt run
fn main() {
    let name = "RT"
    print("Hello from {name}!")
}
```

```output
Hello from RT!
```

## Building and running

Run it:

```console
$ rt run
    Updating crates.io index
     Locking 1 package to latest Rust 1.95.0 compatible version
   Compiling anyhow v1.0.105
   Compiling hello_rt v0.1.0 (/…/hello_rt/.rt)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.60s
Hello from RT!
```

The first build downloads and compiles the dependencies. Run it again and
nothing is left to compile:

```console
$ rt run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.01s
Hello from RT!
```

Two things now exist in the project that were not there before:

```text
hello_rt/
├── .gitignore
├── .rt/            generated Rust project and build output
├── rt.lock
├── rt.toml
└── src/
    └── main.rt
```

`rt.lock` records the exact version of every dependency. Commit it, so that
everyone who builds the program gets the same versions.

`.rt/` is where `rt` writes the Rust it generates, in a normal cargo project,
and where cargo puts the compiled program. Never edit it and never commit it:
`rt` overwrites it every time, and `rt clean` deletes it. It is rebuilt the
next time you run something.

`rt run` builds and then runs. To only build, use `rt build`. It leaves the
program at `.rt/target/debug/hello_rt`, and you can run it yourself:

```console
$ rt build
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.01s
$ ./.rt/target/debug/hello_rt
Hello from RT!
```

You can run `rt` from any folder inside a project, not only the top one. It
walks up the folders until it finds `rt.toml`.

## Checking without building

While you write code, you mostly want to know whether it is correct, not to
run it. `rt check` does everything except produce a program, which makes it
faster than `rt build`:

```console
$ rt check
    Checking hello_rt v0.1.0 (/…/hello_rt/.rt)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.03s
```

Many RT programmers run `rt check` after every few edits, and `rt run` when
they want to see the program do something.

## Errors point at your code

When something is wrong, `rt` reports it against your `.rt` file and your
line numbers, not the generated Rust. This program puts text where a number
is declared:

```rt,compile_fail
fn main() {
    let total: int = "ten"
    print(total)
}
```

```text
error[E0308]: mismatched types
  --> src/main.rt:2
  |
2 |     let total: int = "ten"
  |     ^ expected `i64`, found `&str`
  = note: expected due to this (src/main.rt:2)

error: could not compile `hello_rt` (bin "hello_rt") due to 1 previous error
```

The message comes from the Rust compiler, so it uses Rust's names: `i64` is
RT's `int`, and `&str` is a piece of text written directly in the code.
[Data Types](ch03-02-data-types.md) lists the names. Mistakes in RT's own
syntax are reported by `rt` itself, before Rust is involved, with the line and
column. Panics at run time, such as an index out of bounds, also name your
`.rt` file and line.

## Building for release

The builds above are *debug* builds: they compile fast and run slowly, and
they check for integer overflow. When you want speed, because you are timing
the program or shipping it, build for release:

```console
$ rt build --release
   Compiling anyhow v1.0.105
   Compiling hello_rt v0.1.0 (/…/hello_rt/.rt)
    Finished `release` profile [optimized] target(s) in 0.90s
```

This takes longer to compile and produces a faster program, at
`.rt/target/release/hello_rt`. `rt run --release` builds and runs it in one
step. [Chapter 14](ch14-01-release-profiles.md) shows how to tune the release
profile.

## Reading the generated Rust

`rt emit` prints the Rust that `rt` generates for one file, without building
anything. It is the best way to learn what RT does:

```console
$ rt emit src/main.rt
```

The first lines of its output for `hello_rt` are:

```rust
fn main() {
    let name = "RT";
    println!("Hello from {}!", name);
}
```

The same Rust is in `.rt/src/main.rs` after any build. You will see
`rt emit` output throughout this book, and
[Chapter 4](ch04-06-seeing-what-rt-does.md) teaches you to read it.

## The other commands

You have used `new`, `run`, `build`, `check` and `emit`. These are the rest,
with the chapter that introduces each:

| Command | What it does | Chapter |
|---|---|---|
| `rt test [filter]` | Runs the `test "..." { }` blocks | [11](ch11-00-testing.md) |
| `rt add <crate>` | Adds a dependency to `rt.toml` | [2](ch02-00-guessing-game.md), [14](ch14-02-crates.md) |
| `rt remove <crate>` | Removes a dependency | [14](ch14-02-crates.md) |
| `rt run -- args` | Runs the program with command line arguments | [12](ch12-01-arguments.md) |
| `rt init` | Turns an existing cargo project into an RT project | [Using RT](using-rt.md) |
| `rt clean` | Deletes the `.rt/` folder | |
| `rt help` | Lists the commands | |

[The rt Command](reference-cli.md) describes every command and option.

## Summary

You installed RT and met the tool you will work with every day:

- An RT project is a folder with an `rt.toml` manifest and your code in
  `src/`. `rt new` creates one, with a program in `src/main.rt`.
- `rt run` builds and runs, `rt build` only builds, and `rt check` only checks.
  Add `--release` to build for speed.
- `rt` translates your `.rt` files into Rust in the hidden `.rt/` folder and
  builds that with cargo. `rt emit` shows the Rust.
- Errors and panics are reported against your `.rt` lines.

Next, you will use these commands to build a game.
