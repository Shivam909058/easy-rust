# Writing the RT book

How chapters of *The RT Programming Language* are written and checked. Every
contributor (human or not) follows this.

## Readers

Programmers who know at least one language (Python, JavaScript, Go, Java...)
and want Rust's speed and safety without Rust's difficulty. Some come from Rust
and want to know what changes. Assume no Rust knowledge in "Learn RT" chapters.

## What a chapter looks like

- One `#` heading per file, matching its title in `src/SUMMARY.md`.
- Open with a short paragraph: what this chapter is about and why it matters.
- Teach with small, complete, runnable programs, each followed by its output.
- Explain *why*, not only *how*. When Rust makes something hard (ownership,
  lifetimes, `String` vs `&str`), say what problem Rust solves, then show how RT
  solves the same problem more simply, and what it costs.
- Where it helps, show the Rust that RT generates in a ```rust block (get it
  with `rt emit`, copy it exactly, trim it if needed). Readers learn that there
  is no magic.
- End a chapter's last section with a short "Summary".
- Link related chapters with relative links: `[structs](ch05-00-structs.md)`.

The Rust Book (<https://doc.rust-lang.org/book/>) is the topic map: cover the
same ground, in the same order, for RT. Write your own text and your own
examples; do not copy its prose.

## Voice

Plain, friendly, direct. Second person ("you"). Short paragraphs. Active verbs.
No emoji, no hype ("blazingly", "magic", "simply", "just"), no apologies, no
TODOs. Sentence case headings. Keep lines of prose reasonably short.

## Code blocks are tests

`tests/book.rs` extracts every ```rt block, builds it with the real `rt`, runs
it and compares stdout with the ```output block after it. Run it for your files:

```sh
BOOK_FILTER=ch04 cargo test --test book -- --nocapture       # from the repo root
BOOK_FILTER=ch04,ch05 cargo test --test book -- --nocapture  # several
```

The first run compiles dependencies (a few minutes); later runs are fast.

| Info string | Meaning |
|---|---|
| ```` ```rt ```` | A full program with `fn main`. Must build without warnings and exit with 0. If an ```` ```output ```` block follows, stdout must match it exactly. |
| ```` ```rt,no_run ```` | Must build; not run. For servers, network calls, endless loops, sleeps. |
| ```` ```rt,should_panic ```` | Must build; running it must fail (panic or error exit). |
| ```` ```rt,test ```` | Contains `test "..." { }` blocks, which must pass. `fn main` optional. |
| ```` ```rt,compile_fail ```` | Must NOT compile: shows a mistake on purpose. Say what the error is in the text. |
| ```` ```rt,warnings ```` | Add to a flag list when a warning is the point of the example. |
| ```` ```rt,ignore ```` | Not checked. Only for fragments that cannot stand alone (multi-file layouts, a single function shown in isolation). Prefer complete programs. |
| ```` ```stdin ```` | Optional, between the code and its output: text fed to the program. |
| ```` ```output ```` | What the program prints. |
| ```` ```rust ```` / ```` ```sh ```` / ```` ```toml ```` / ```` ```text ```` | Not checked. Generated Rust, shell commands, manifests, error messages. |

Rules for examples:

- Output must be deterministic: no random numbers, clock times, thread
  interleaving or `HashMap` iteration order in an ```output block. Sort, or use
  `BTreeMap`, or print single lookups.
- Available crates in examples: `anyhow`, `thiserror`, `rand` 0.9
  (`rand::rng().random_range(1..=100)`, `use rand.Rng`), `serde` (derive),
  `serde_json`, `tokio` (full). Nothing else.
- Each block is compiled on its own as a separate program.
- No compiler warnings (unused variables, unused imports...).

If an example fails because `rt` itself is wrong (your RT code is correct but
the generated Rust is not), do not edit `src/` or `tests/`. Write the example
another way that works, and report the bug with a minimal snippet.

## RT, exactly

The full rules are in the book's [Language Reference](src/reference-language.md)
and [How RT Translates to Rust](src/reference-translation.md), plus these
features:

- **Typed results:** a function returning `Result<T, E>` (or an alias like
  `io::Result<T>`) gets the same `Ok(..)` wrapping as `T!`: return the plain
  value. `Err(MyError.NotFound)` stays as written. A `Result<(), E>` function
  whose body ends in a statement gets `Ok(())` added.
- **Defaults and JSON:** in a struct with `@derive(Deserialize)`, fields with
  `= default` use that default when missing from the input. `T?` fields default
  to `None`.
- **`rust { ... }` as a value:** `let n = rust { (1..=10).sum::<i64>() }`.
- **Doc comments:** `/// text` above an item, field or variant becomes Rust
  documentation (`cargo doc`).
- **Names per module:** structs, enums and functions are looked up through the
  file's own items and its `use` imports, so two modules can define the same
  name. A bare variant (`Red`) must belong to exactly one enum the file can see,
  otherwise `rt` reports an error asking for `Color.Red`.
- **Child modules by name:** in `routes.rt`, `items.list` refers to the function
  `list` in `routes/items.rt`.
- **`match` without bindings** (`NotFound(_) => ..`) reads the value in place;
  with bindings, the value is copied as usual.
- **Mixing Rust and RT:** plain `.rs` files in `src/` (and `tests/`, `examples/`)
  are used as they are. RT files get their `mod` lines generated; Rust files
  declare their own (`mod utils;`) as usual.
- **`rt init`:** in an existing cargo project, renames every `Cargo.toml` to
  `rt.toml` (and `Cargo.lock` to `rt.lock`) and adds `.rt/` to `.gitignore`.
  The Rust files keep building; convert them one at a time.
- **Extras are linked into the build:** package-level folders and files that are
  not source (`migrations/`, `.sqlx/`, `proto/`, `static/`, `templates/`,
  `.env*`) are visible to compile-time macros and build scripts.
- **Cargo flags pass through:** `rt build --features x`, `rt test --keep-going`,
  `--target`, `-j 4`.
- **`main`** in a crate root is the program entry; `async fn main` gets
  `#[tokio::main]` (needs the `tokio` crate).
- Inside Rust macros (`json!`, `write!`, `tracing::info!`, `vec!`) the contents
  are Rust: no RT string interpolation, no RT conversions.
- **The rest of Rust, in RT syntax:** `unsafe { }`, `unsafe fn/impl/trait`,
  `*const T` / `*mut T` and `&raw const x`, `static mut`, `extern "C" fn`,
  `pub(crate)`, `const fn`, `#![allow(..)]`, `@allow(..)` on a statement,
  `let x = { ... }`, `'a: { break 'a v }`, `type Item` / `const N: int` in
  traits, `<Rhs = Self>`, `if let Some(x) = a && x > 3`, `[int; 3]` arrays,
  `-> never`, `async |x| ..`, `mod name { }` (names inside use `super.x` for
  the parent), `union`. The bodies of `extern "C" { }` blocks and
  `macro_rules!` are Rust, kept as written.

When in doubt, try it: create a scratch project outside the repository with
`target/debug/rt new <dir>`, write the program, `rt run` it and look at `rt emit`.
