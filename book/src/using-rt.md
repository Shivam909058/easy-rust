# Using RT: New Projects and Porting Rust

This chapter is the practical guide to working with `rt`. The first half
starts a project from nothing: installing, creating, building, testing and
releasing. The second half takes an existing Rust project and moves it to RT
one file at a time, with the Rust and RT files building side by side the
whole way. Every command and output here comes from a real run.

## Install

RT needs a Rust toolchain, because `rt` hands the generated code to `cargo`.
Install Rust with [rustup](https://rustup.rs) if you don't have it (RT needs
Rust 1.88 or newer):

```console
$ curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then install `rt` from the repository:

```console
$ cargo install --git https://github.com/Shivam909058/easy-rust
```

Or download a prebuilt binary (you still need Rust: `rt` calls `cargo`). Pick
your system: `aarch64-apple-darwin` (Apple silicon), `x86_64-apple-darwin`
(Intel Mac), `x86_64-unknown-linux-gnu` or `aarch64-unknown-linux-gnu`:

```console
$ curl -sSfL https://github.com/Shivam909058/easy-rust/releases/latest/download/rt-aarch64-apple-darwin.tar.gz | tar -xz
$ sudo mv rt /usr/local/bin/
```

All binaries and their checksums are on the [releases page](https://github.com/Shivam909058/easy-rust/releases).

Check that it works:

```console
$ rt version
rt 0.1.0
```

RT's syntax is close enough to Rust that Rust highlighting works well. In VS
Code, add this to `settings.json`:

```json
"files.associations": { "*.rt": "rust" }
```

In Neovim:

```lua
vim.filetype.add({ extension = { rt = "rust" } })
```

rust-analyzer does not read `.rt` files. `rt check` gives you the compiler's
errors, mapped to your `.rt` lines, and `rt emit` shows the Rust a file turns
into.

## Start a new project

```console
$ rt new hello
Created RT project `hello`

    cd hello
    rt run

$ cd hello
$ rt run
    Updating crates.io index
     Locking 1 package to latest Rust 1.95.0 compatible version
   Compiling anyhow v1.0.105
   Compiling hello v0.1.0 (/…/hello/.rt)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.92s
Hello from RT!
```

The first build downloads and compiles the dependencies; later builds only
compile what changed. This is the program `rt new` wrote in `src/main.rt`:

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

Two other templates:

- `rt new mathlib --lib` creates a library, `src/lib.rt`, with a function and a
  test. Run it with `rt test`.
- `rt new api --web` creates a JSON API with axum, tokio and serde. It is
  where [Building a Production Service](production.md) starts.

## Project layout

```text
hello/
├── rt.toml        the manifest: name, version, dependencies (Cargo.toml format)
├── rt.lock        exact dependency versions
├── .gitignore     contains .rt/
├── src/
│   └── main.rt    your code
└── .rt/           generated Rust and build output; never edit, never commit
```

As the project grows:

- Every `.rt` file in `src/` is a module named after its path:
  `src/models/user.rt` is `models.user`. There are no `mod` declarations to
  write; `use models.user.User` imports from it.
- If there is a `src/lib.rt`, the modules belong to the library and
  `src/main.rt` uses them like any other code would. Use this layout for
  services: integration tests in `tests/` can then reach the same modules.
- `src/bin/*.rt` are extra programs (`rt run --bin name`), and `tests/*.rt` are
  integration tests.
- Commit `rt.toml` and `rt.lock`. Never commit `.rt/`.

## Everyday commands

| Command | What it does |
|---|---|
| `rt new <name> [--lib \| --web]` | Create a project |
| `rt init` | Turn the cargo project in this folder into an RT project |
| `rt check` | Type-check without building a binary: the fastest feedback |
| `rt run [-- args]` | Build and run the program |
| `rt build [--release]` | Build; binaries land in `.rt/target/debug/` or `.rt/target/release/` |
| `rt test [filter]` | Run the `test "..." { }` blocks and `tests/` |
| `rt add <crate>` / `rt remove <crate>` | Change dependencies |
| `rt emit <file.rt>` | Print the Rust generated for one file |
| `rt clean` | Delete `.rt/` |
| `rt version`, `rt help` | |

`rt` works from any folder inside a project. In a workspace, `-p <package>`
picks a package and `--bin <name>` picks a program. Cargo flags pass through:
`rt build --features x`, `rt test --keep-going`, `--target`, `-j 4`.

A typical loop is `rt check` while you write, `rt run` or `rt test` to try it,
and `rt emit src/file.rt` whenever you want to see what RT made of your code.

## Add crates

Any crate from crates.io works, with the same options as `cargo add`:

```console
$ rt add serde --features derive
$ rt add reqwest --features json
$ rt add --dev tower --features util
$ rt remove reqwest
```

`rt add` picks the newest compatible version, writes it to `rt.toml` and
updates `rt.lock`. Then use the crate like a module: `use serde.Serialize`,
`serde_json.to_string(ref value)?`. `rt.toml` is in `Cargo.toml` format, so
git and path dependencies, features, `[profile.*]` and `[[bin]]` sections all
work as they do in cargo.

## Write tests

Tests are `test "..." { }` blocks, next to the code they test or in `tests/`.
They may use `?`; an error fails the test with its message.

```rt,test
fn slug(title: str) -> str {
    title.trim().to_lowercase().replace(" ", "-")
}

test "spaces become dashes" {
    assert_eq(slug(" Hello World "), "hello-world")
}

test "parsing can fail" {
    let n: int = "42".parse()?
    assert_eq(n, 42)
    assert("x1".parse::<int>().is_err())
}
```

`rt test` runs them all, and `rt test spaces` runs only the tests whose name
contains `spaces`. `async test "..." { }` runs on a tokio runtime. More in
[Writing Automated Tests](ch11-00-testing.md).

## Release builds

```console
$ rt build --release
```

The optimized program is `.rt/target/release/<name>`: one native binary that
runs without `rt` or Rust installed. Tune it with cargo's profile settings in
`rt.toml`:

```toml
[profile.release]
lto = true
codegen-units = 1
```

For a container image and CI, see
[Building a Production Service](production.md#ship-it-in-a-container).

## Porting an existing Rust project

You don't have to rewrite anything to start using RT. `rt init` turns a cargo
project into an RT project in place: it renames `Cargo.toml` to `rt.toml` (and
`Cargo.lock` to `rt.lock`) and adds `.rt/` to `.gitignore`. Your `.rs` files
are not touched and keep building. Then you convert files to `.rt` one at a
time, building and testing after each one, and stop whenever you like: a
crate can mix `.rs` and `.rt` files for as long as you want.

The rest of this chapter ports a small project end to end.

### The project before

`legacy` is an ordinary cargo program with two modules: `pricing` computes an
order total and has a unit test, and `report` formats the result.

```console
$ cargo new legacy
    Creating binary (application) `legacy` package
note: see more `Cargo.toml` keys and their definitions at https://doc.rust-lang.org/cargo/reference/manifest.html
$ cd legacy
```

<!-- file: src/main.rs -->
```rust
mod pricing;
mod report;

use pricing::{LineItem, total_cents};

fn main() {
    let cart = vec![
        LineItem { sku: "bolt".to_string(), unit_cents: 25, qty: 40 },
        LineItem { sku: "nut".to_string(), unit_cents: 5, qty: 100 },
        LineItem { sku: "hinge".to_string(), unit_cents: 150, qty: 4 },
    ];
    let total = total_cents(&cart, 10);
    println!("{}", report::render(&cart, total));
}
```

<!-- file: src/pricing.rs -->
```rust
#[derive(Debug, Clone)]
pub struct LineItem {
    pub sku: String,
    pub unit_cents: u64,
    pub qty: u32,
}

/// Sum of all lines minus a percentage discount, in whole cents.
pub fn total_cents(items: &[LineItem], discount_pct: u64) -> u64 {
    let gross: u64 = items.iter().map(|i| i.unit_cents * i.qty as u64).sum();
    gross - gross * discount_pct / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_the_discount() {
        let items = vec![LineItem { sku: "a".into(), unit_cents: 1000, qty: 3 }];
        assert_eq!(total_cents(&items, 10), 2700);
    }
}
```

<!-- file: src/report.rs -->
```rust
use crate::pricing::LineItem;

pub fn render(items: &[LineItem], total_cents: u64) -> String {
    let mut out = String::new();
    for item in items {
        out.push_str(&format!("{:<6}{:>4} x {}\n", item.sku, item.qty, money(item.unit_cents)));
    }
    out.push_str(&format!("total: {}", money(total_cents)));
    out
}

fn money(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}
```

```console
$ cargo run
   Compiling legacy v0.1.0 (/…/legacy)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.42s
     Running `target/debug/legacy`
bolt    40 x $0.25
nut    100 x $0.05
hinge    4 x $1.50
total: $18.90
```

### Step 1: `rt init`

```console
$ rt init
  Cargo.toml -> rt.toml

This is now an RT project. Your .rs files build as they are:

    rt build

Convert one file at a time: rename x.rs to x.rt and switch it to RT syntax
(`rt emit x.rt` shows the Rust it becomes). The old target/ folder can be deleted.
```

Nothing else changed. The same program and the same test now build through
`rt`:

```console
$ rt run
   Compiling legacy v0.1.0 (/…/legacy/.rt)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.16s
bolt    40 x $0.25
nut    100 x $0.05
hinge    4 x $1.50
total: $18.90
$ rt test
   Compiling legacy v0.1.0 (/…/legacy/.rt)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.12s

running 1 test
.
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Commit this step on its own. It is the point you can always return to.

### Step 2: add `anyhow`

RT's error types (`T!`, a `main` that uses `?`) and `test` blocks are built on
the `anyhow` crate. Projects made with `rt new` have it; a ported project
usually doesn't, so add it before converting any file. (If you convert first,
`rt` stops and asks for it, and in rt 0.1 `rt add` stops with the same message;
then add the line `anyhow = "1.0"` under `[dependencies]` in `rt.toml` by
hand.)

```console
$ rt add anyhow
    Updating crates.io index
      Adding anyhow v1.0.105 to dependencies
             Features:
             + std
             - backtrace
    Updating crates.io index
     Locking 1 package to latest Rust 1.95.0 compatible version
      Adding anyhow v1.0.105
```

### Step 3: convert the crate root

Start with the crate root, `src/main.rs` (or `src/lib.rs` for a library). It is
usually short, and once it is RT, `rt` writes the `mod` lines for the whole
crate. Rename it to `src/main.rt` and change the syntax:

<!-- file: src/main.rt -->
```rt,ignore
use pricing.{LineItem, total_cents}

fn main() {
    let cart = [
        LineItem(sku: "bolt".to_string(), unit_cents: 25, qty: 40),
        LineItem(sku: "nut".to_string(), unit_cents: 5, qty: 100),
        LineItem(sku: "hinge".to_string(), unit_cents: 150, qty: 4),
    ]
    let total = total_cents(ref cart, 10)
    print(report.render(ref cart, total))
}
```

- The `mod pricing;` and `mod report;` lines are gone: RT declares a module
  for every file in `src/`, whether it is `.rs` or `.rt`.
- `vec![...]` is a list literal `[...]`, and `&cart` is `ref cart`: a
  read-only borrow, so `cart` is not copied.
- `LineItem` is still defined in Rust, in `pricing.rs`. RT knows the field
  types of structs written in RT, but not of Rust structs, so a text field of
  a Rust struct still needs `"bolt".to_string()`. Once `pricing` is RT too,
  `LineItem(sku: "bolt", ...)` is enough.

```console
$ rt run
   Compiling anyhow v1.0.105
   Compiling legacy v0.1.0 (/…/legacy/.rt)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.69s
bolt    40 x $0.25
nut    100 x $0.05
hinge    4 x $1.50
total: $18.90
```

### Step 4: convert a module

Now `report.rs`. Rename it to `report.rt` and rewrite it; the Rust version is
repeated here so you can compare:

<!-- file: src/report.rs (before) -->
```rust
use crate::pricing::LineItem;

pub fn render(items: &[LineItem], total_cents: u64) -> String {
    let mut out = String::new();
    for item in items {
        out.push_str(&format!("{:<6}{:>4} x {}\n", item.sku, item.qty, money(item.unit_cents)));
    }
    out.push_str(&format!("total: {}", money(total_cents)));
    out
}

fn money(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}
```

<!-- file: src/report.rt (after) -->
```rt,ignore
use pricing.LineItem

fn render(ref items: list[LineItem], total_cents: u64) -> str {
    var out: str = ""
    for item in items {
        out += "{item.sku:<6}{item.qty:>4} x {money(item.unit_cents)}\n"
    }
    out += "total: {money(total_cents)}"
    out
}

private fn money(cents: u64) -> str {
    "${cents / 100}.{cents % 100:02}"
}

test "money pads the cents" {
    assert_eq(money(5), "$0.05")
    assert_eq(money(1890), "$18.90")
}
```

- `use crate::pricing::LineItem;` becomes `use pricing.LineItem`: paths use
  dots, and modules of your crate need no `crate::`.
- `pub` is gone: functions are public unless marked `private`.
- `items: &[LineItem]` becomes `ref items: list[LineItem]`, and `String`
  becomes `str`.
- `out.push_str(&format!(...))` becomes `out += "..."` with the values written
  inside the string. `out` is declared as `str` so `+=` appends text.
- The test sits next to the code it tests. The Rust test in `pricing.rs` keeps
  working too.

```console
$ rt run
   Compiling legacy v0.1.0 (/…/legacy/.rt)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
bolt    40 x $0.25
nut    100 x $0.05
hinge    4 x $1.50
total: $18.90
$ rt test
   Compiling legacy v0.1.0 (/…/legacy/.rt)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.14s

running 2 tests
..
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Same output, and two tests now: the Rust one in `pricing.rs` and the RT one in
`report.rt`. `rt emit` shows the Rust that `report.rt` became, next to the
hand-written version above:

```console
$ rt emit src/report.rt
// Generated by rt from RT source. Edit the .rt file, not this one.
#[allow(unused_imports)]
use crate::__rt::{RtDebug as _, RtDisplay as _};
use crate::pricing::LineItem;
pub fn render(items: &[LineItem], total_cents: u64) -> String {
    let mut out: String = "".to_string();
    for item in items.iter() {
        out += &format!("{:<6}{:>4} x {}\n", (&&crate::__rt::Show(&item.sku)).rt_fmt(), (&&crate::__rt::Show(&item.qty)).rt_fmt(), money(item.unit_cents.clone()));
    }
    out += &format!("total: {}", money(total_cents));
    out
}
fn money(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

#[cfg(test)]
mod rt_tests {
    #[allow(unused_imports)]
    use super::*;
    #[test]
    fn money_pads_the_cents() -> anyhow::Result<()> {
        assert_eq!(money(5), "$0.05");
        assert_eq!(money(1890), "$18.90");
        Ok(())
    }
}
```

The project is now mixed: `main.rt` and `report.rt` are RT, `pricing.rs` is
Rust.

```console
$ ls src .rt/src
src:
main.rt
pricing.rs
report.rt

.rt/src:
main.rs
pricing.rs
report.rs
```

### How mixed crates work

- `.rs` files in `src/`, `tests/`, `examples/` and `benches/` are copied into
  `.rt/` as they are. `.rt` files are translated to `.rs` files at the same
  path.
- RT files get their `mod` lines generated. Rust files declare their own: a
  Rust file with child modules keeps its `mod child;` lines, exactly as in
  cargo.
- A module comes from one file: `report.rs` and `report.rt` side by side is an
  error that asks you to keep one.
- RT code can use anything from Rust files (`use pricing.LineItem`), and Rust
  code can use anything RT defines; RT items are `pub` by default.
- RT knows the types it defines. For types defined in Rust, write the
  conversions RT would otherwise add, such as `.to_string()` for text fields.
- Convert the crate root first. In rt 0.1, RT modules expect a small helper
  that RT puts in the crate root; if the root is still `main.rs` or `lib.rs`,
  you may see `could not find __rt in the crate root`.

### Porting a workspace

A workspace ports the same way: `rt init` at its root converts every
`Cargo.toml` it finds, at any depth, and `Cargo.lock` with them:

```console
$ rt init
  Cargo.toml -> rt.toml
  services/api/Cargo.toml -> services/api/rt.toml
  crates/billing/Cargo.toml -> crates/billing/rt.toml

This is now an RT project. Your .rs files build as they are:

    rt build

Convert one file at a time: rename x.rs to x.rt and switch it to RT syntax
(`rt emit x.rt` shows the Rust it becomes). The old target/ folder can be deleted.
$ rt run -p api
   Compiling billing v0.1.0 (/…/platform/.rt/crates/billing)
   Compiling api v0.1.0 (/…/platform/.rt/services/api)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.25s
total: 1550
```

Path dependencies between members keep working, and all members share one
`rt.lock` and one build cache. Port one crate at a time, starting with the
libraries that others depend on, and run `rt test` at the workspace root after
each file. `rt add` and `rt run` act on the package of the folder you are in,
or on the one you pick with `-p`. See
[Microservices with Workspaces](microservices.md).

### Rust to RT cheat sheet

| Rust | RT |
|---|---|
| `let mut x = 0;` | `var x = 0` |
| `i64`, `f64`, `String`, `Vec<T>`, `HashMap<K, V>` | `int`, `float`, `str`, `list[T]`, `map[K, V]` |
| `Option<T>`, `anyhow::Result<T>` | `T?`, `T!` |
| `fn main() -> anyhow::Result<()>` | `fn main() -> !` |
| `vec![1, 2]`, `HashMap::from([(k, v)])` | `[1, 2]`, `{k: v}` |
| `format!("{} has {}", a, b)` | `"{a} has {b}"` |
| `println!("{}", x)` | `print(x)` |
| `struct P { x: i64 }` with methods in `impl P { }` | `struct P { x: int }` with the methods inside its braces |
| `#[derive(Debug, Clone, PartialEq)]` | nothing: added when the fields allow it |
| `#[derive(Serialize)]` | `@derive(Serialize)` |
| `P { x: 1 }`, `P::new()` | `P(x: 1)`, `P.new()` |
| `&self`, `&mut self`, `self` | `self`, `mut self`, `own self` |
| `fn f(x: &T)` / `f(&x)` | `fn f(ref x: T)` / `f(ref x)` |
| `fn f(x: &mut T)` / `f(&mut x)` | `fn f(mut x: T)` / `f(mut x)` |
| `fn f(s: &str)` | `fn f(s: str)` (accepts literals and `str` values) |
| `x.clone()` before using `x` again | nothing: RT copies, then moves on the last use |
| `Ok(x)` at the end of a function | `x` |
| `Err(anyhow!("bad {}", n))` | `Err("bad {n}")` in a `T!` function |
| `use crate::a::b::C;` | `use a.b.C` |
| `mod a;` | nothing: files are modules |
| `Shape::Circle { r }` | `Shape.Circle(r)`, or `Circle(r)` |
| `&&`, `\|\|`, `!` | `and`, `or`, `not` (the Rust forms work too) |
| `#[test] fn adds() { ... }` | `test "adds" { ... }` |
| `#[tokio::main] async fn main()` | `async fn main()` |
| anything else | a `rust { ... }` block, or a `.rs` file |

Here most of the table is in one program:

```rt
// Common Rust constructs, written in RT.
struct Account {
    owner: str
    balance: int = 0

    fn deposit(mut self, amount: int) -> int! {
        if amount <= 0 {
            return Err("deposit must be positive, got {amount}")
        }
        self.balance += amount
        self.balance
    }
}

enum Event {
    Opened(owner: str)
    Deposited(amount: int)
    Closed
}

fn describe(ref event: Event) -> str {
    match event {
        Opened(owner) => "opened by {owner}"
        Deposited(amount) => "deposit of {amount}"
        Closed => "closed"
    }
}

fn find(ref accounts: list[Account], owner: str) -> Account? {
    accounts.iter().find(|a| a.owner == owner).cloned()
}

fn add_interest(mut balance: int, percent: int) {
    balance += balance * percent / 100
}

fn main() -> ! {
    var acc = Account(owner: "Ana")
    acc.deposit(500)?
    if let Err(e) = acc.deposit(-5) {
        print("rejected: {e}")
    }
    var total = acc.balance
    add_interest(mut total, 10)
    print("{acc.owner} has {acc.balance}, {total} with interest")

    let events = [Event.Opened("Ana"), Event.Deposited(500), Event.Closed]
    for e in events {
        print(describe(ref e))
    }

    let accounts = [acc, Account(owner: "Bo", balance: 75)]
    match find(ref accounts, "Bo") {
        Some(a) => print("found {a.owner}")
        None => print("no account for Bo")
    }
    let big: list[str] = accounts.iter().filter(|a| a.balance > 100).map(|a| a.owner).collect()
    print("balances over 100: {big}")

    var seen: map[str, int] = {}
    for name in ["Ana", "Bo", "Ana"] {
        seen[name] += 1
    }
    print("Ana appears {seen["Ana"]} times")
}
```

```output
rejected: deposit must be positive, got -5
Ana has 500, 550 with interest
opened by Ana
deposit of 500
closed
found Bo
balances over 100: ["Ana"]
Ana appears 2 times
```

### What to keep in Rust

Not everything should move. Keep these as `.rs` files, or in `rust { }`
blocks inside an RT file:

- Code built on `unsafe`, FFI and raw pointers. RT has no `unsafe`; Rust's
  rules and tools (Miri, sanitizers) apply to it directly.
- Macro definitions: `macro_rules!` and procedural macros. RT uses macros but
  does not define them.
- Hot loops written around borrowing, where you decided exactly which
  references are taken. RT's copies are predictable, but a function you
  already tuned gains nothing from a rewrite.
- Libraries whose API is built on lifetimes, such as types that hold
  references (`Parser<'a>`).
- Generated code (protobuf, bindgen, build scripts' output).

A `rust { }` block keeps a piece of Rust inside an RT file:

```rt
rust {
    macro_rules! square {
        ($x:expr) => {
            $x * $x
        };
    }
}

fn main() {
    let n = 7
    print(square!(n))
}
```

```output
49
```

See [Writing Rust Inside RT](ch20-01-rust-blocks.md) for more.

### Migration checklist

1. Start from a clean working tree with passing tests (`cargo test`).
2. Run `rt init`, then `rt build` and `rt test`. Commit.
3. Run `rt add anyhow` if `rt.toml` does not have it.
4. Delete the old `target/` folder; `rt` builds in `.rt/target/`.
5. Update scripts, the Dockerfile and CI: `cargo build` becomes `rt build`,
   `cargo test` becomes `rt test`, and binaries move to
   `.rt/target/<profile>/`.
6. Convert the crate root (`main.rs` or `lib.rs`) first.
7. Convert one module at a time, leaves first. After each one, run `rt test`
   and read `rt emit` for anything surprising. Commit.
8. Leave `unsafe`, macro definitions and tuned hot paths in Rust.
9. Compare the release build's speed and size with the original before you
   ship it.

### Going back

Nothing about RT is a one-way door. The `.rt/` folder is a normal cargo
project: copy it without its `target/` folder and you have the whole program
as Rust, which builds and tests with plain cargo:

```console
$ rsync -a --exclude target legacy/.rt/ back/
$ cd back && cargo run
   Compiling anyhow v1.0.105
   Compiling legacy v0.1.0 (/…/back)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.65s
     Running `target/debug/legacy`
bolt    40 x $0.25
nut    100 x $0.05
hinge    4 x $1.50
total: $18.90
```

The generated files are readable Rust with a header comment, and the crate
root carries RT's small formatting helper module. If you never converted any
file, going back is even shorter: rename `rt.toml` to `Cargo.toml` and
`rt.lock` to `Cargo.lock`.

## Summary

- Install Rust, then `rt`. `rt new` starts a program, a library (`--lib`) or a
  web API (`--web`).
- You edit `.rt` files and `rt.toml`; `rt` writes the Rust in `.rt/` and runs
  cargo.
- `rt check`, `rt run`, `rt test`, `rt build --release`, and `rt emit` to see
  the Rust.
- `rt init` ports a cargo project or workspace in place. Add `anyhow`, convert
  the crate root, then the modules one at a time.
- `.rs` and `.rt` files live side by side in one crate. Keep `unsafe` code and
  macro definitions in Rust.
- The generated `.rt/` folder is plain cargo, so you can always go back.
