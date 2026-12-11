# Introduction

Welcome to *The RT Programming Language*, a book about writing fast, reliable
programs without fighting the compiler.

RT is a language that compiles to Rust. You write `.rt` files, and the `rt`
tool (the language is *RT*, the command is `rt`) translates each one into
plain Rust and hands the result to `cargo`. Your program is a Rust program: it
is compiled ahead of time, has no garbage collector, ships as one binary and
can use any crate from crates.io. The difference is in what you write. Here is
a small RT program:

```rt
struct Task {
    title: str
    done: bool = false
}

fn parse_task(line: str) -> Task! {
    let title = line.trim()
    if title.is_empty() {
        return Err("a task needs a title")
    }
    Task(title: title.to_string())
}

fn main() -> ! {
    let first = parse_task("write the book")?
    let tasks = [first, Task(title: "ship it", done: true)]
    print("{first.title} is done: {first.done}")
    for task in tasks {
        print("- {task.title} ({task.done})")
    }
    match parse_task("   ") {
        Ok(_) => print("unexpected")
        Err(e) => print("error: {e}")
    }
}
```

```output
write the book is done: false
- write the book (false)
- ship it (true)
error: a task needs a title
```

You can read it as you would read Python or Go. A struct has a field with a
default value. A function that can fail returns `Task!`, "a `Task`, or an
error", and `?` passes an error up to the caller. Text can contain `{values}`.
There are no lifetimes, no `&` or `&mut`, no `String` versus `&str`, no
semicolons and no `mod` declarations.

Look closely at one thing. `first` goes into the list `tasks`, and the next
line still uses it. In Rust that would not compile, because putting `first`
into the list *moves* it away. In RT, handing a value over gives the receiver
its own copy, and `rt` writes the Rust that makes it so:

```rust
    let tasks = vec![first.clone(), Task { title: "ship it".to_string(), done: true }];
```

That one line is the idea behind the whole language. RT decides, for every
use of every value, whether the Rust needs a move or a copy, and writes it for
you. [Chapter 4](ch04-00-ownership.md) explains the rules.

## What RT costs

Nothing is free, so here is what you give up in exchange:

- **Copies.** A value you use again is copied. `rt` skips the copy on the last
  use, and `ref` and `mut` let you share or change a value in place, but a
  careless program can copy more than the same Rust would.
- **Rust's type checker.** RT has no type checker of its own. It
  translates your code using local type information, and the Rust compiler
  reports your type errors, in Rust's words (`i64` for `int`, `&str` for a
  text literal). `rt` maps errors back to your `.rt` lines, and the book
  explains the names.
- **A Rust toolchain.** `rt` needs Rust installed, and Rust's compile times
  apply.
- **Youth.** RT is at version 0.1. A few Rust rules still show through, and
  the book points them out where they matter.

You keep every escape hatch. `rt emit` shows the Rust for any file. A
`rust { ... }` block puts hand-written Rust inside an RT file. Rust and RT
files can sit in the same project, so you can move code over one file at a
time.

## Who RT is for

RT is for programmers who want a compiled language with Rust's performance and
safety, and who would rather spend their time on the program than on the
borrow checker. If you write services, command-line tools or data pipelines in
Python, JavaScript, Go or Java, RT lets you ship one fast binary with the
tools you already know how to use.

It is also for people who already write Rust and want less ceremony. `rt init`
turns an existing cargo project into an RT project, your `.rs` files keep
building, and you convert them when it suits you.

## Who this book is for

You should know how to program: variables, functions, loops and data
structures, in any language. You do not need to know Rust. Where RT works
differently from languages you may know, the text explains what problem is
being solved and what the solution costs. Where Rust makes something hard,
such as ownership or lifetimes, the text says what Rust is protecting you from
before it shows you how RT handles it.

If you already know Rust, start with [Coming from Rust](coming-from-rust.md),
then use the other chapters as you need them.

## How this book is organized

The book has four parts.

**Learn RT** teaches the language, in the order of the official Rust book, so
you can read the two side by side.

- [Chapter 1](ch01-00-getting-started.md) installs RT and runs a first
  program.
- [Chapter 2](ch02-00-guessing-game.md) builds a number-guessing game.
- [Chapter 3](ch03-00-common-concepts.md) covers what every language has:
  variables, types, functions, comments and control flow.
- [Chapter 4](ch04-00-ownership.md) is the one that sets RT apart. It explains
  how values are moved and copied, and how to share them when copying is too
  slow. Read it slowly.
- Chapters 5 to 11 cover structs, enums, modules, collections, error
  handling, generics and traits, and tests.
- [Chapter 12](ch12-00-io-project.md) and
  [Chapter 21](ch21-00-web-server.md) are projects that put the earlier
  chapters to work.
- The rest covers closures and iterators, crates, smart pointers,
  concurrency, async, object-oriented features, patterns and advanced
  features.

**Build with RT** is about whole programs.
[Building a Production Service](production.md) builds an HTTP API with
configuration, typed errors, shared state, logging, tests and Docker.
[Microservices with Workspaces](microservices.md) splits a system into
several packages. [Using RT](using-rt.md) covers new projects and porting
Rust, and [Coming from Rust](coming-from-rust.md) maps Rust habits to RT.

**Reference** has the exact rules: [The rt Command](reference-cli.md), the
[Language Reference](reference-language.md), and
[How RT Translates to Rust](reference-translation.md).

**Appendix** holds [keywords](appendix-01-keywords.md),
[operators](appendix-02-operators.md),
[derivable traits](appendix-03-derivable-traits.md),
[development tools](appendix-04-tools.md) and a
[troubleshooting guide](appendix-05-faq.md).

Read Learn RT in order the first time, because each chapter uses what came
before. The other parts can be read in any order.

## Conventions

- Every code block marked `rt` is a complete program. Put it in `src/main.rt`
  of a project ([Chapter 1](ch01-03-hello-rt.md) shows how) and run it with
  `rt run`.
- What a program prints is shown right after it, in an output block. When a
  program reads input, the lines you type are shown in a block between the
  program and its output.
- All of these programs are compiled and run automatically whenever the book
  is built, and what they print is compared with the output shown. Programs
  that start servers or wait forever are compiled but not run.
- Some examples are wrong on purpose. The text says so and shows the error
  message, shortened to the lines that matter.
- A `rust` block shows the Rust that `rt` generates, copied from `rt emit` and
  trimmed to the relevant lines. You do not need to read Rust to follow the
  book. The blocks are there so you can see that nothing is hidden.
- In terminal sessions, lines that start with `$` are what you type. The other
  lines are what the program prints.

## Source and feedback

The book is open source. Its text lives in `book/src` in the repository at
<https://github.com/Shivam909058/easy-rust>. If you find a mistake, or an example that
does not behave as described, please open an issue or send a pull request
there.
