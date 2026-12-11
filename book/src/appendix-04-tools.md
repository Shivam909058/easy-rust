# D - Development Tools

`rt` has a few commands of its own, and everything else you know from Rust
still applies, because `.rt/` is a normal cargo project. This appendix covers
reading generated code, editor setup, what rust-analyzer can and cannot do with
`.rt` files, and how to run cargo tools on an RT project.

## rt emit: see the Rust

`rt emit <file.rt>` prints the Rust that one file becomes. It is the first tool
to reach for when something surprises you: a copy you did not expect, a type
error that mentions `String` where you wrote `str`, a method that moved a
value.

```sh
rt emit src/main.rt             # print to the terminal
rt emit src/main.rt | bat -l rust
rt emit src/store.rt > /tmp/store.rs
```

The output is the file as cargo compiles it: a header comment, your items as
`pub` Rust, and in a crate root (`main.rt`, `lib.rt`, files in `src/bin/`,
`tests/`, `examples/`) a small `__rt` helper module for printing. To compare a
change, emit before and after and `diff` the two files.

`rt emit` also reports syntax errors, like `rt check`. It accepts a path
relative to where you are, anywhere inside the project.

## rt check and rt doctor

- `rt check` translates every file and runs `cargo check`: errors and warnings
  with `.rt` lines and your source line, without building a binary. It is the
  command to run after every edit.
- `rt doctor` checks the toolchain (cargo, a rustc that is new enough) and the
  project (edition in `rt.toml`, crates your code needs, `.rt/` in
  `.gitignore`), and prints a fix for each problem. See [Getting
  Help](getting-help.md) and [The rt command](reference-cli.md#rt-doctor).

## Editors

RT's syntax is close enough to Rust's that Rust highlighting works well for
`.rt` files. Tell your editor to treat the extension as Rust.

**VS Code**: add this to `settings.json`:

```json
"files.associations": { "*.rt": "rust" }
```

**Neovim**: add this to your configuration (for example in LazyVim,
`lua/config/options.lua`):

```lua
vim.filetype.add({ extension = { rt = "rust" } })
```

**Other editors** have an equivalent setting for mapping a file extension to a
language. Use the one for Rust. Four spaces and a final newline match the
rest of the book; there is no `rt fmt`, so keep the layout yourself.

### What rust-analyzer does with .rt files

rust-analyzer is a Rust tool and does not understand `.rt` files. In a project
where the `.rt` files are mapped to Rust:

- Highlighting, folding, bracket matching and snippets work, because they
  depend on the file type.
- Completion, go to definition, hover types, inlay hints and rename do not
  work inside `.rt` files, since the language server never sees them as part of
  a crate. It may also underline RT-only syntax (`var`, `T?`, string
  interpolation) as errors; ignore those lines.
- For errors, use `rt check` (or a save hook that runs it). Its messages carry
  `.rt` lines, and many editors can show them as problems with a task
  definition that runs `rt check`.

If you want a language server on the generated code, open the generated
project. It is a normal cargo project:

```sh
rt check              # make sure .rt/ is up to date
code .rt              # or: nvim .rt
```

Do not edit files there: `rt` rewrites them on the next build. The server gives
you hover types and go to definition in the *generated* Rust, which helps when
you need to know what type RT inferred. In VS Code you can also keep your own
window and point the server at the generated manifest:

```json
"rust-analyzer.linkedProjects": [".rt/Cargo.toml"]
```

## Cargo tools on an RT project

`rt` wraps the everyday commands (`build`, `check`, `run`, `test`, `add`,
`remove`, `clean`). Every other cargo tool works on the generated manifest,
`.rt/Cargo.toml`, which `rt` keeps up to date. Run `rt check` first so the
generated code matches your latest edit.

| Task | Command |
|---|---|
| Dependency tree | `cargo tree --manifest-path .rt/Cargo.toml` |
| Lints | `cargo clippy --manifest-path .rt/Cargo.toml` |
| Documentation from `///` comments | `cargo doc --manifest-path .rt/Cargo.toml --no-deps --open` |
| Known vulnerabilities (needs `cargo install cargo-audit`) | `cargo audit --file rt.lock` |
| Licenses and bans (needs `cargo install cargo-deny`) | `cargo deny --manifest-path .rt/Cargo.toml check` |
| Profiling (needs `cargo install flamegraph`) | `cargo flamegraph --manifest-path .rt/Cargo.toml` |

`cargo tree`, `cargo clippy` and `cargo doc` print their results against the
generated project, so file names and line numbers refer to `.rt/` files, not
yours. This is a real `clippy` warning for an RT function that ends in
`return n * 2`:

```text
warning: unneeded `return` statement
 --> src/bin/cl.rs:3:5
  |
3 |     return n * 2
  |     ^^^^^^^^^^^^
  |
  = note: `#[warn(clippy::needless_return)]` on by default
```

The path is relative to `.rt/`. The line number is the line in the generated
file, which is usually one or two lines off from yours, because of the header
comment. Find the construct in your source with `rt emit` or by searching the
`.rt` file. Some warnings point at code RT writes on your behalf and cannot
be fixed in your source.

Dependencies of an RT workspace are in `rt.lock`, which has the format of a
`Cargo.lock`. `rt` copies it to `.rt/Cargo.lock` before each build and back
afterwards, so tools that read the lock file can read either one.

### Panics and backtraces

Panics are reported at `.rt` lines. With a backtrace requested, the frames in
your code are rewritten too; they keep the build folder in the path:

```sh
RUST_BACKTRACE=1 rt run
```

```text
thread 'main' (336878) panicked at src/main.rt:2:
index out of bounds: the len is 3 but the index is 7
stack backtrace:
   ...
   6: err::pick
             at ./.rt/src/main.rt:2
   7: err::main
             at ./.rt/src/main.rt:7
```

A debugger (`lldb`, `gdb`, `rust-lldb`) works on the binary in
`.rt/target/debug/`, and shows the generated files in `.rt/src/` as its source.
Use `rt emit` to see which line of your file each one comes from.

## Watching for changes

`rt` has no watch mode. Use a file watcher that runs `rt check` or `rt test`:

```sh
cargo install cargo-watch
cargo watch --watch src --watch rt.toml --shell "rt check"
```

or with `watchexec`:

```sh
watchexec --exts rt,toml -- rt test
```

Watch `src` and `rt.toml` and ignore `.rt/`, which the build rewrites; a watcher
on the whole folder would restart on its own output.

## Tools around cargo

| Tool | In an RT project |
|---|---|
| `rustup` | unchanged: install and update the toolchain; `rt doctor` checks the version |
| `cargo install --git https://github.com/Shivam909058/easy-rust` | installs `rt`; pin it with `--tag` or `--rev` |
| `mise`, `direnv` | unchanged: they set tool versions and environment variables, which `rt` passes on to cargo and to your program |
| `rust-toolchain.toml` | put it in the project root; cargo reads it from the working directory of the build |
| `.cargo/config.toml` | works, with the same lookup rules as cargo |
