# RT — Rust, without the hard parts

RT is an easier way to write Rust. You write `.rt` files with a small, friendly
syntax; `rt` translates them to ordinary Rust and builds them with `cargo`.
The program you ship **is** a Rust program: same speed, same crates (tokio, axum,
serde, sqlx...), same single binary. You just never have to look at the Rust.

```rust
// src/main.rt
struct User {
    name: str
    age: int
    email: str?            // optional
    tags: list[str] = []   // has a default, so it can be left out

    fn greet(self) -> str {
        "Hi, I'm {self.name}"
    }
}

fn parse_age(text: str) -> int! {        // int!  = an int, or an error
    let n: int = text.trim().parse()?    // ?     = pass the error up
    if n < 0 {
        return Err("age can't be negative: {n}")
    }
    n
}

fn main() -> ! {
    let alice = User(name: "Alice", age: 30, email: None)
    let team = [alice, User("Bob", 25, Some("bob@x.dev"))]
    print(alice.greet())                 // alice is still usable: values are copied, never "moved away"
    print("team size: {team.len()}, age: {parse_age(" 42 ")?}")
}
```

No lifetimes, no `&` vs `&mut` puzzles, no `String` vs `&str`, no "value moved"
errors, no `mod` declarations, no `#[derive]` boilerplate, no semicolons.

## Why

Rust is fast and safe, but most of the effort of writing it goes into the
borrow checker, string types, error plumbing and boilerplate. RT makes those
decisions for you, in ways you can predict:

| You write (RT) | RT generates (Rust) |
|---|---|
| `let`, `var` | `let`, `let mut` |
| `int`, `float`, `str`, `list[T]`, `map[K, V]`, `T?`, `T!` | `i64`, `f64`, `String`, `Vec<T>`, `HashMap<K, V>`, `Option<T>`, `anyhow::Result<T>` |
| `"Hi {user.name}!"` | `format!("Hi {}!", user.name)` |
| `f(user)` then using `user` again | `f(user.clone())`, then a move on the last use |
| `fn rename(mut u: User)` / `rename(mut u)` | `fn rename(u: &mut User)` / `rename(&mut u)` |
| `User(name: "A", age: 3)` | `User { name: "A".to_string(), age: 3, email: None, tags: Vec::new() }` |
| `struct User { ... }` | `#[derive(Debug, Clone, PartialEq)] pub struct User { ... }` |
| `src/models/user.rt` | `pub mod models;` + `pub mod user;` wired up for you |
| `async fn main()` | `#[tokio::main] async fn main()` |

Anything RT doesn't cover, you can still write as Rust: `rust { ... }` blocks,
Rust macros (`json!(...)`), Rust types (`Arc<Mutex<T>>`, `&str`) and any crate.

## Install

Needs a Rust toolchain ([rustup](https://rustup.rs), Rust 1.88+).

```sh
cargo install --git https://github.com/Shivam909058/easy-rust    # installs the `rt` command
rt version
```

Or download a prebuilt binary (you still need Rust: `rt` calls `cargo`). Pick
your system: `aarch64-apple-darwin` (Apple silicon), `x86_64-apple-darwin`
(Intel Mac), `x86_64-unknown-linux-gnu` or `aarch64-unknown-linux-gnu`:

```sh
curl -sSfL https://github.com/Shivam909058/easy-rust/releases/latest/download/rt-aarch64-apple-darwin.tar.gz | tar -xz
sudo mv rt /usr/local/bin/
```

All binaries and their checksums are on the [releases page](https://github.com/Shivam909058/easy-rust/releases).

If something is not working, run `rt doctor`: it checks the toolchain and the
project and prints a fix for each problem.

## Quick start

```sh
rt new hello          # or: rt new api --web   (JSON API with axum)
cd hello
rt run
```

```
hello/
├── rt.toml       # project manifest (Cargo.toml format: name, version, dependencies)
├── rt.lock       # pinned dependency versions; commit it
├── src/
│   └── main.rt   # your code
└── .rt/          # generated Rust + build output (hidden, git-ignored)
```

## Commands

| Command | What it does |
|---|---|
| `rt new <name> [--lib \| --web]` | Create a project |
| `rt init` | Turn the cargo project in this folder into an RT project (Rust files keep working) |
| `rt run [-- args]` | Build and run |
| `rt build [--release]` | Compile; the binary lands in `.rt/target/{debug,release}/` |
| `rt check` | Fast type-check, no binary |
| `rt test [filter]` | Run `test "..." { }` blocks |
| `rt add <crate> [--features x]` / `rt remove <crate>` | Manage dependencies |
| `rt emit <file.rt>` | Show the Rust generated for a file |
| `rt publish [--dry-run]` | Publish an RT library to crates.io |
| `rt doctor` | Check the setup and the project, with a fix for each problem |
| `rt clean` | Delete `.rt/` |

Compiler errors and panics point at your `.rt` files and lines:

```
error[E0308]: mismatched types
  --> src/main.rt:6
  |
6 |     let total: int = "ten"
  |     ^ expected `i64`, found `&str`
```

## Documentation

The website, <https://Shivam909058.github.io/easy-rust/>, has everything:

- **[The RT book](https://Shivam909058.github.io/easy-rust/book/)**: the whole language, chapter by
  chapter, following the structure of the Rust book. Every example in it is compiled and run
  in CI. Source: [`book/src/`](book/src/SUMMARY.md).
- **[Build a production service](https://Shivam909058.github.io/easy-rust/production.html)**: an HTTP
  API with configuration, typed errors, shared state, a background worker, logging, graceful
  shutdown, tests, Docker and CI, built step by step.
- **[Using RT](https://Shivam909058.github.io/easy-rust/using-rt.html)**: starting new projects, and
  porting existing Rust code file by file.
- **[Coming from Rust](https://Shivam909058.github.io/easy-rust/book/coming-from-rust.html)**: how each
  Rust habit looks in RT.
- **[Writing and publishing RT packages](https://Shivam909058.github.io/easy-rust/book/packages.html)**.
- **[Language reference](https://Shivam909058.github.io/easy-rust/book/reference-language.html)**,
  [the `rt` command](https://Shivam909058.github.io/easy-rust/book/reference-cli.html) and
  [troubleshooting](https://Shivam909058.github.io/easy-rust/book/appendix-05-faq.html).

## RT packages

A library written in RT is a normal package. Another project uses it with a
`path` dependency, in a workspace, or from crates.io after `rt publish`, and its
structs, defaults, enums and functions work like your own code. Rust projects can
use a published RT library too: what is published is plain Rust (with the RT
files alongside, for RT users).

```toml
[dependencies]
mylog = { path = "../mylog" }
```

See [Writing and publishing RT packages](https://Shivam909058.github.io/easy-rust/book/packages.html).

## Getting help

- `rt doctor` checks your setup and project and says how to fix problems.
- Every project has an `AGENTS.md` (and a `CLAUDE.md`): ask your AI assistant
  about an error and it knows how RT works.
- [Open an issue](https://github.com/Shivam909058/easy-rust/issues/new/choose).

## Porting existing Rust

```sh
cd my-rust-project
rt init      # Cargo.toml → rt.toml; your .rs files keep building as they are
rt run
```

Then convert one file at a time: rename `x.rs` to `x.rt` and switch it to RT syntax.
Plain `.rs` and `.rt` files can live side by side in the same crate.

## Examples

| Example | Shows |
|---|---|
| [`examples/tour`](examples/tour) | Structs, enums, match, errors, collections, closures, tests |
| [`examples/features`](examples/features) | Traits, generics, async tasks, macros, serde, raw Rust |
| [`examples/todo-api`](examples/todo-api) | A JSON REST service with axum (what `rt new --web` creates) |
| [`examples/shop`](examples/shop) | A workspace: two services sharing one library |
| [`examples/inventory`](examples/inventory) | A production-style service: config, typed errors, store, background worker, graceful shutdown, integration tests |

## Status

RT is young (0.1). It translates syntax with local type information rather than
a full type checker, so a few Rust rules still show through; the
[book's reference section](book/src/reference-language.md) lists them. The
generated code is always plain Rust you can read with `rt emit`.

## Contributing

Pull requests are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md). Every change
is reviewed by the maintainer before it merges. Report security problems
privately, as described in [SECURITY.md](SECURITY.md).

## License

RT is free and open source, licensed under either of

- [Apache License, Version 2.0](LICENSE-APACHE)
- [MIT license](LICENSE-MIT)

at your option. Unless you explicitly state otherwise, any contribution you
intentionally submit for inclusion in RT, as defined in the Apache-2.0
license, is dual licensed as above, without any additional terms or conditions.
