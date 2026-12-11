# The rt Command

`rt` is the only tool you need for daily work. It translates your `.rt` files
into the hidden `.rt/` folder and runs cargo there.

```text
rt <command> [options]
```

Every command except `new` works from any folder inside a project: `rt` walks up
until it finds `rt.toml`. Running `rt` with no command prints the help.

| Command | What it does |
|---|---|
| [`rt new`](#rt-new) | create a project |
| [`rt init`](#rt-init) | turn a cargo project into an RT project |
| [`rt run`](#rt-run) | build and run a program |
| [`rt build`](#rt-build-and-rt-check) | compile |
| [`rt check`](#rt-build-and-rt-check) | type-check without producing a binary |
| [`rt test`](#rt-test) | run tests |
| [`rt add`, `rt remove`](#rt-add-and-rt-remove) | manage dependencies |
| [`rt emit`](#rt-emit) | show the generated Rust |
| [`rt publish`](#rt-publish) | publish a library to crates.io |
| [`rt doctor`](#rt-doctor) | check the setup and say how to fix problems |
| [`rt clean`](#rt-clean) | delete the `.rt/` folder |
| `rt version`, `--version`, `-V` | print the version |
| `rt help`, `--help`, `-h` | print the help |

## Options

| Option | Applies to | Meaning |
|---|---|---|
| `--release`, `-r` | `build`, `run`, `test` | optimized build |
| `-p`, `--package <name>` | `build`, `check`, `run`, `test`, `publish` | choose a package in a workspace |
| `--bin <name>` | `run` | choose which program to start |
| `--` | `run`, `test` | everything after it goes to your program or test runner |

Other flags starting with `-` are passed on to cargo, for example
`--features x` (`-F x`), `--target <triple>`, `-j 4`, `--profile <name>` and
`--keep-going`.

In a workspace, a command run inside a member folder acts on that package only.
At the root it acts on all of them. See
[Microservices with Workspaces](microservices.md).

## rt new

```sh
rt new hello            # a program: rt.toml, src/main.rt
rt new mylib --lib      # a library: src/lib.rt with a test
rt new api --web        # a JSON API with axum, tokio and serde
```

Every new project also gets a `.gitignore` containing `.rt/`, and `AGENTS.md`
and `CLAUDE.md` files that explain RT to AI assistants. All include the
`anyhow` dependency. `rt new` refuses to overwrite an existing folder.

## rt init

In a folder with a `Cargo.toml`, `rt init` converts the project in place: every
`Cargo.toml` (at any depth, skipping hidden folders and `target/`) is renamed to
`rt.toml`, `Cargo.lock` to `rt.lock`, and `.gitignore`, `AGENTS.md` and
`CLAUDE.md` are added if missing. Your `.rs` files are not touched.

In a project that already has `rt.toml`, it only adds the missing files. Without
a `Cargo.toml` it fails; use `rt new`. See
[Porting an existing Rust project](using-rt.md#porting-an-existing-rust-project).

## rt run

```sh
rt run
rt run -- input.txt --verbose     # arguments for your program
rt run --release
rt run -p users                   # a package in a workspace
rt run --bin migrate              # a program in src/bin/
```

Builds, then starts the binary, and exits with its exit code. Plain words (not
starting with `-`) are passed to your program too; put flags for your program
after `--`. If there are several programs, `rt` lists them and asks for `--bin`
or `-p`. Panic locations are reported at `.rt` lines.

## rt build and rt check

```sh
rt check                 # fastest feedback
rt build
rt build --release       # .rt/target/release/<name>
```

Both translate every file first. Syntax errors stop there. Errors and warnings
from the Rust compiler are rewritten to point at your `.rt` lines. Binaries are
in `.rt/target/debug/` or `.rt/target/release/`.

## rt test

```sh
rt test                      # all test "..." { } blocks and Rust tests
rt test add_works            # only tests whose name contains this
rt test -- --nocapture       # options for the test runner
```

The name of `test "add works"` is `add_works`: filter with underscores.
See [Running Tests](ch11-02-running-tests.md).

## rt add and rt remove

```sh
rt add serde --features derive
rt add tokio@1 --features full
rt add proptest --dev
rt remove serde
```

The arguments are the same as for `cargo add` and `cargo remove`. `rt` updates
`rt.toml` and `rt.lock`. In a workspace, run these inside the folder of the
package; at the root they fail.

## rt emit

```sh
rt emit src/main.rt
```

Prints the Rust generated for one file of the project. See
[How RT Translates to Rust](reference-translation.md).

## rt publish

```sh
rt publish --dry-run      # build the package as crates.io would, upload nothing
rt publish
rt publish -p common      # one package of a workspace
```

Runs `cargo publish` on the generated crate. Log in first with `cargo login`,
and give `rt.toml` a `description` and a `license`. The package contains the
generated Rust, so ordinary Rust users can depend on it. It also carries your
`.rt` files in `rt-src/`, so RT projects that use it keep its struct defaults,
positional construction and enum variants. Extra flags go to cargo.

## rt doctor

```sh
rt doctor
```

Checks and prints a fix for each problem:

- cargo is installed, and rustc is 1.85 or newer;
- inside a project: the edition in each `rt.toml` is 2021 or 2024, there is an
  entry file, and there is no stray `Cargo.toml`;
- `tokio`, `serde` and `serde_json` are dependencies if your code uses them;
- every `.rt` file translates to Rust;
- `.gitignore` ignores `.rt/` and `AGENTS.md` exists.

It exits with a failure if it finds a problem; warnings alone do not.

```text
Tools
  ok    rt 0.1.0
  ok    cargo 1.95.0
  ok    rustc 1.95.0
Project at /home/me/api
  ok    package `api` (/home/me/api/rt.toml)
  ok    1 RT file(s) translate to Rust cleanly
  ok    .gitignore ignores the generated .rt/ folder
  ok    AGENTS.md explains this project to AI assistants

Everything looks good. Next: rt run
```

## rt clean

```sh
rt clean
```

Deletes `.rt/`, including compiled dependencies. The next build starts from
scratch.
