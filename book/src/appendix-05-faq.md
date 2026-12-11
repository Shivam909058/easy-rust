# E - Troubleshooting and FAQ

## Start here

1. Run `rt doctor` and apply the fixes it prints.
2. Run `rt check`. Errors point at your `.rt` lines. They come from the Rust
   compiler, so `i64` means `int`, `String` means `str`, `Vec<T>` means
   `list[T]`, `Option<T>` means `T?` and `anyhow::Result<T>` means `T!`.
3. If an error is unclear, read `rt emit <file.rt>` next to it.

## Common errors

| Error | Fix |
|---|---|
| `no rt.toml found` | run inside a project, or `rt new <name>` |
| `expected String, found &str` | give the variable a type (`let s: str = "x"`) or write `"x".to_string()` |
| `... need the anyhow crate` | `rt add anyhow` |
| `Red` is a variant of several enums | write `Color.Red` |
| `no method named clone` | the value cannot be copied (lock, file, socket): pass it as `ref x` or `mut x`, or share it with `Arc` |
| `cannot borrow ... as mutable` | declare it with `var`; to change the caller's value use `mut x: T` and `f(mut x)` |
| `future cannot be sent between threads safely` | a lock guard is alive at an `.await`; release it first |
| `cannot find ... in this scope` | add a `use` |
| `several programs found` | `rt run --bin <name>` or `rt run -p <package>` |
| `field ... is private` | build the struct in its own module, through a constructor function |
| `use of moved value` | add `.clone()` and report it as an `rt` bug with the `rt emit` output |

## Questions

**Is RT slower than Rust?** It compiles to Rust. The difference is the clones RT
inserts; use `ref` parameters on large values in hot paths.

**Can I use any crate?** Yes, with `rt add`.

**Where is the binary?** In `.rt/target/debug/` or `.rt/target/release/`.

**Should I commit `.rt/`?** No. Commit `rt.toml` and `rt.lock`.

**Does rust-analyzer work on `.rt` files?** No. See
[Development Tools](appendix-04-tools.md).

**The build looks stale or strange.** Run `rt clean`, then build again.
