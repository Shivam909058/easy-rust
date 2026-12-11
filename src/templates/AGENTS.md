# AGENTS.md

Guidance for AI coding assistants (Claude Code, Codex, Cursor, Copilot and
others) working in this project. People are welcome to read it too.

## This project is written in RT

RT is a language that compiles to Rust. You write `.rt` files; the `rt` command
translates them into Rust in the hidden `.rt/` folder and builds that with
cargo. The program that runs is ordinary Rust.

- Edit `.rt` files and `rt.toml`. Never edit anything inside `.rt/`: it is
  regenerated on every build.
- `rt.toml` is the manifest, in `Cargo.toml` format. `rt.lock` pins versions.
- Plain `.rs` files may sit next to `.rt` files. They are normal Rust and
  declare their own `mod`s; RT files get theirs automatically.
- Full documentation: https://Shivam909058.github.io/easy-rust/book/ (language
  reference: `reference-language.html`, Rust to RT: `coming-from-rust.html`,
  troubleshooting: `appendix-05-faq.html`, publishing libraries: `packages.html`).

## Commands

| Task | Command |
|---|---|
| Check the setup and the project | `rt doctor` |
| Type-check quickly | `rt check` |
| Build and run | `rt run`, or `rt run -- args` |
| Run tests | `rt test`, or `rt test name_filter` |
| Add a crate | `rt add serde --features derive` |
| Show the Rust a file becomes | `rt emit src/main.rt` |
| Release build | `rt build --release` (binary in `.rt/target/release/`) |
| Publish a library | `rt publish --dry-run`, then `rt publish` |

In a workspace, pick a package with `-p <name>` or run the command inside its folder.

## When something fails

1. Run `rt doctor` and apply the fixes it prints.
2. Run `rt check`. Errors point at `.rt` files and lines and show the RT source
   line. The message comes from the Rust compiler and uses Rust names:
   `i64` is `int`, `f64` is `float`, `String` is `str`, `Vec<T>` is `list[T]`,
   `HashMap<K, V>` is `map[K, V]`, `Option<T>` is `T?`, `anyhow::Result<T>` is `T!`.
3. If the error is unclear, run `rt emit <file.rt>` and read the error against
   the generated Rust.
4. Panics are reported at `.rt` lines too (`panicked at src/main.rt:12`).

## Common errors and fixes

| Error | Fix |
|---|---|
| `expected String, found &str` | Text literals are constants; stored text is `str`. Give the variable a type (`let s: str = "x"`) or write `"x".to_string()`. |
| `... need the anyhow crate` | `rt add anyhow` |
| `` `Red` is a variant of several enums `` | Write the enum name: `Color.Red`. |
| `no method named clone` | A value is used again after being handed over, and its type can't be copied (locks, files, sockets). Pass it as `ref x` / `mut x`, or share it with `Arc`. |
| `cannot borrow ... as mutable` | Declare the variable with `var`. For a parameter that changes the caller's value use `mut x: T` and call `f(mut x)`. |
| `future cannot be sent between threads safely` | A lock guard is still alive at an `.await`. Finish using it in a separate function or before the await. |
| `cannot find ... in this scope` | Add a `use`: modules are files, so `src/models/user.rt` is `use models.user.User`. |
| `several programs found` | `rt run --bin <name>` or `rt run -p <package>`. |
| `field ... is private` | A struct with `private` fields can only be built in its own module; add a constructor function there. |
| `use of moved value` in generated code | RT should copy values that are used again. Work around it with `.clone()` and report it as an rt bug with the `rt emit` output. |

## Writing RT (summary)

```rust
use models.user.User              // modules are files; std and crates work the same way
let x = 5                         // fixed
var count = 0                     // changeable
let name: str = "Ada"
print("hi {name}, next is {count + 1}")   // {x:.2} and other format specs work

fn add(a: int, b: int) -> int {   // the last line is the result
    a + b
}
fn parse(text: str) -> int! {     // T! = may fail; ? passes errors up
    text.trim().parse()?
}
fn find(id: int) -> User? {       // T? = may be missing: return Some(u) or None
    None
}

struct Account {
    owner: str
    balance: float = 0.0          // field default
    note: str?                    // optional, defaults to None

    fn deposit(mut self, amount: float) {   // mut self: changes the value
        self.balance += amount
    }
}
let acc = Account(owner: "Ann")   // or Account("Ann", 10.0, None)

enum Shape {
    Circle(r: float)
    Square(side: float)
}
let area = match shape {
    Circle(r) => 3.14 * r * r
    Square(s) => s * s
}

var ages: map[str, int] = {}
ages["ann"] += 1
for x in [1, 2, 3] {
    print(x)
}

test "adds" {
    assert_eq(add(1, 2), 3)
}
```

- Values are copied when they are used again and moved on their last use, so
  there are no borrow-checker errors. Use `ref x: T` parameters to read big
  values without copying, and `mut x: T` to change the caller's value.
- `async fn main` needs tokio (`rt add tokio --features full`).
- Inside Rust macros (`json!`, `vec!`, `tracing::info!`) write Rust syntax.
- Everything else in Rust has RT syntax too: `unsafe`, raw pointers, `extern "C"`,
  `macro_rules!`, `const fn`, `pub(crate)`, labeled blocks, let chains.
- `rust { ... }` embeds plain Rust when you prefer to write it as Rust.
- Use an RT library like any package: `mylog = { path = "../mylog" }`, then
  `use mylog.Logger`. Its struct defaults and enum variants work as your own do.

## Rules for assistants

- Write RT in `.rt` files, not Rust: no semicolons, `let`/`var`, `"text {x}"`,
  `T!` with `?`, structs built as `User(name: "a")`.
- Don't add `.clone()` or `&` by hand unless an error asks for it; RT handles
  copies.
- After a change, run `rt check`, then `rt test`.
- Ask before adding dependencies; add them with `rt add`.
- Don't edit `.rt/`, don't hand-edit `rt.lock`, and don't turn `rt.toml` into a
  `Cargo.toml`.
- If `rt` produces Rust that doesn't compile for valid RT, say so, include the
  `rt emit` output, and suggest reporting it at
  https://github.com/Shivam909058/easy-rust/issues.
