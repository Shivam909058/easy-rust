# Contributing to RT

Thanks for helping. Bug reports, examples, docs fixes and code are all welcome.

## Ground rules

- Every change goes through a pull request. CI must pass, and the maintainer
  (see `.github/CODEOWNERS`) approves every merge.
- Keep pull requests focused: one fix or feature each.
- New RT behavior needs a test, and the book updated if users will notice it.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/):
  `feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `chore:`.

## Building and testing

You need Rust (the version in `rust-toolchain.toml` installs itself through rustup).

```sh
cargo build                                   # builds the `rt` binary in target/debug/
cargo test --bins                             # unit tests (fast)
cargo test --test e2e                         # builds and runs every project in examples/
cargo test --test book                        # builds and runs every code example in the book
BOOK_FILTER=ch04 cargo test --test book       # only some chapters
cargo clippy --all-targets -- -D warnings
cargo fmt
```

The end-to-end and book tests download crates the first time.

## How the code is organized

`rt` is a translator plus a build driver. A `.rt` file goes through:

| Stage | File | Job |
|---|---|---|
| Lexing | `src/lexer.rs` | Tokens, string interpolation, newlines as statement ends |
| Parsing | `src/parser.rs` → `src/ast.rs` | Syntax tree |
| Names | `src/symbols.rs` | Structs, enums and functions per module, resolved through `use` |
| Ownership | `src/analyze.rs` | Decides, per use, whether a value is moved or cloned |
| Code generation | `src/codegen.rs` | Rust source plus a line map back to the `.rt` file |
| Project | `src/project.rs` | Mirrors the project into `.rt/`, module tree, manifests |
| Diagnostics | `src/diag.rs` | Runs cargo, maps errors and panics back to `.rt` lines |
| CLI | `src/main.rs` | `rt new`, `run`, `build`, `test`, `add`, `init`... |

A good first step for any bug: write the smallest `.rt` program that shows it,
then look at `rt emit` to see the Rust it becomes.

## Writing docs

The book lives in `book/src/` and is published with mdBook. Read
`book/STYLE.md` first: every ```rt block in the book is compiled and run by the
test suite, so examples stay correct.

Preview locally with `cargo install mdbook && mdbook serve book`.

## License of contributions

RT is licensed under MIT OR Apache-2.0. By submitting a pull request you agree
that your contribution is dual licensed the same way, without additional terms.

## Reporting security problems

Please don't open public issues for vulnerabilities; see [SECURITY.md](SECURITY.md).
