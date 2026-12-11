# Changelog

All notable changes to RT. The format follows [Keep a Changelog](https://keepachangelog.com/)
and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed

- A closure body can be an assignment: `|| count += 1`.
- Text built with `{}` can be passed to `push_str` and other methods that
  borrow text: `s.push_str("line {i}")`.

## [0.1.0] - 2026-12-11

### Added

- The RT language: values instead of borrows (moves on last use, clones before),
  `int`/`float`/`str`/`list[T]`/`map[K, V]`/`set[T]`/`T?`/`T!` types, string
  interpolation, structs with methods and field defaults, enums with data and
  bare variant names, `match`, traits and generics, closures, async/await,
  `test "..." { }` blocks, `rust { }` blocks for inline Rust.
- `rt` command: `new` (`--lib`, `--web`), `init` (convert a cargo project),
  `run`, `build`, `check`, `test`, `add`, `remove`, `emit`, `clean`.
- Projects, workspaces and mixed `.rs`/`.rt` crates built through a hidden
  cargo project in `.rt/`; compiler errors and panics reported at `.rt` lines.
- Typed `Result<T, E>` returns are wrapped in `Ok` like `T!`; struct field
  defaults also apply when deserializing; per-module name resolution.
- The RT book with every example compiled and run in CI, and the example
  projects `tour`, `features`, `todo-api`, `shop` and `inventory`.
- RT packages: use an RT library by `path` (even outside the project), in a
  workspace or from crates.io, with its struct defaults, enums and functions;
  `rt publish` uploads the generated crate with the RT files in `rt-src/`.
- `rt doctor`: checks the toolchain and the project and prints a fix for each problem.
- Every project gets an `AGENTS.md` (and a `CLAUDE.md` pointing to it) so AI
  assistants know how RT works; `rt init` adds them to existing projects.
- Dual license: MIT OR Apache-2.0.
- Prebuilt `rt` binaries for Linux and macOS (x86-64 and ARM64) on each release.
- The rest of Rust in RT syntax: `unsafe`, raw pointers (`*const T`,
  `&raw const x`), `static mut`, `extern "C"` blocks and functions,
  `macro_rules!`, `#![...]`, attributes on statements, block expressions and
  labeled blocks, associated types and consts, generic defaults, `const fn`,
  `pub(crate)`, let chains, fixed-size arrays, `never`, `async` closures,
  inline `mod`, `union`.

### Fixed

- Methods declared `own self` no longer take away a receiver that is used again.
- `dbg(x)` no longer moves `x`; `dbg(ref x)` borrows.
- A `move` closure's own copy of a variable can be changed inside the closure.
- A value is no longer moved while a view of it (`line.trim()`, `xs.iter()`) is still used.
- Rust methods that read text or look up keys (`contains`, `split`, `get`...) borrow their argument.
- `Err("...")` works in `-> !` functions; `+=` works on `var s = ""` text.
- A block on its own line is an inner scope; `Marker()` builds a unit struct;
  positional patterns and constructors match variables named after fields.
- RT files in a crate whose root is still Rust can use string interpolation.
- `rt add anyhow` works in a project that needs anyhow.
- Errors inside interpolated strings point at the `.rt` line.
- `list.get(i)`, `list.remove(i)` and other position methods take an `int`;
  `map.get(key)` works with a text variable.
- A method declared `own self` on one type no longer makes same-named methods of
  other types copy their receiver.
- `x @ 1..=9` patterns, `self: Box<Self>`, `v.drain(..)`, `<T as Trait>.f()`,
  assignments as `match` arms, `@from` on enum fields, `mod name` (for
  `tests/common/`), and attributes such as `@should_panic` on `test` blocks.
- `match` on a list with `[]` / `[first, ..]` patterns.
- `rt add -p <package>` in a workspace; `rt test --test <name>`; `rt new` refuses
  Rust keywords as names.
