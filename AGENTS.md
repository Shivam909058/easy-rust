# AGENTS.md

Guidance for AI coding assistants working on this repository: the RT compiler
(`rt`), its book and its website.

If you are helping someone *use* RT in their own project, the guide for that is
[`src/templates/AGENTS.md`](src/templates/AGENTS.md); `rt new` and `rt init`
copy it into every RT project.

## Build and test

```sh
cargo build                                  # target/debug/rt
cargo test --bins                            # unit tests (fast)
cargo test --test e2e                        # builds and runs every project in examples/
cargo test --test book                       # builds and runs every ```rt example in book/src/
BOOK_FILTER=ch04 cargo test --test book      # only some chapters
cargo clippy --all-targets -- -D warnings
cargo fmt
```

All of these must pass before a change is done. The e2e and book tests download
crates on the first run.

## How rt works

| Stage | File |
|---|---|
| Tokens, string interpolation, newlines | `src/lexer.rs` |
| Syntax tree | `src/parser.rs`, `src/ast.rs` |
| Names per module (`use` resolution, derives) | `src/symbols.rs` |
| Ownership: move on last use, clone before | `src/analyze.rs` |
| Rust code + line maps back to `.rt` | `src/codegen.rs` |
| Project layout, `.rt/` mirror, module tree | `src/project.rs` |
| Running cargo, mapping errors and panics | `src/diag.rs` |
| Command line (`new`, `init`, `run`, `doctor`...) | `src/main.rs`, `src/doctor.rs` |

To debug a translation, write the smallest `.rt` program that shows it and run
`target/debug/rt emit` on it.

## Rules

- Every behavior change gets a test: a unit test next to the code (codegen
  tests assert on the generated Rust), and for user-visible behavior an
  example in `examples/` or the book.
- Generated Rust must compile without warnings; the book test fails on warnings.
- The book is documentation and tests at once: follow `book/STYLE.md`.
- `site/production.html` and `site/using-rt.html` present the same content as
  `book/src/production.md` and `book/src/using-rt.md`: change them together.
- Never edit generated output: `examples/*/.rt/`, `site/book/`, `target/`.
- No new dependencies without the maintainer's agreement.
- Commits use Conventional Commits; every pull request is approved by the
  maintainer (`.github/CODEOWNERS`).
