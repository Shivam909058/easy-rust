# Getting Help

When something doesn't work, three tools get you unstuck quickly: `rt doctor`,
the error messages themselves, and your AI assistant.

## rt doctor

`rt doctor` checks your toolchain and the project you are in, and prints a fix
for every problem it finds:

```text
$ rt doctor
Tools
  ok    rt 0.1.0
  ok    cargo 1.95.0 (f2d3ce0bd 2026-03-21)
  ok    rustc 1.95.0 (59807616e 2026-04-14)
Project at /home/ana/demo
  ok    package `demo` (/home/ana/demo/rt.toml)
  FAIL  `demo`: async code needs tokio, but `tokio` is not in rt.toml
        fix: rt add tokio --features full
  FAIL  1 problem(s) in RT code; first: src/main.rt:3: expected an expression, found `}`
        fix: `rt check` shows all of them with the source line
  warn  no AGENTS.md: AI assistants won't know this is an RT project
        fix: rt init

2 problem(s), 1 warning(s). Apply the fixes above, then run rt doctor again.
```

It checks that cargo and a recent enough Rust (1.85 or newer) are installed,
that `rt.toml` has an edition, that the crates your code uses (tokio, serde,
serde_json, anyhow) are listed, that every `.rt` file translates, and that
`.rt/` is git-ignored. It exits with a failure code when something is wrong,
so you can run it in CI too.

## Reading errors

Errors point at your `.rt` file and line, with your source line underneath.
The message comes from the Rust compiler, so it uses Rust's type names:

| Rust says | In RT |
|---|---|
| `i64`, `f64` | `int`, `float` |
| `String` | `str` |
| `&str` | a text literal like `"abc"` |
| `Vec<T>`, `HashMap<K, V>` | `list[T]`, `map[K, V]` |
| `Option<T>` | `T?` |
| `anyhow::Result<T>` | `T!` |

If a message is still unclear, `rt emit src/file.rt` prints the Rust that RT
generated, so you can read the error against it. Panics are reported at `.rt`
lines as well. [Appendix E](appendix-05-faq.md) lists common errors and their
fixes.

## Your AI assistant knows RT

Every project created by `rt new`, or converted with `rt init`, contains an
`AGENTS.md` file: a short guide that tells AI coding assistants (Claude Code,
Codex, Cursor, Copilot and others) what RT is, which commands to run, how to
read the errors, the fixes for common problems, and how to write RT. Claude
Code reads it through the `CLAUDE.md` file next to it.

So when you are stuck, ask your assistant in the project folder, for example
"rt check fails, fix it". It will run `rt doctor` and `rt check` and work from
there. If your project doesn't have these files yet, `rt init` adds them
without touching anything else.

## Reporting a bug

If valid RT produces Rust that doesn't compile, or a program behaves differently
from what the RT code says, please open an issue with the smallest `.rt`
program that shows it and the output of `rt emit`. Security problems are
reported privately; see the repository's security policy.
