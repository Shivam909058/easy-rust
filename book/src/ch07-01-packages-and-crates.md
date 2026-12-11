# Packages and Crates

A *crate* is the smallest unit the compiler builds, and it comes in two kinds.
A *binary crate* has a `main` function and builds into a program you can run. A
*library crate* has no `main`; it offers functions, structs and enums to other
code. A *package* is a folder with an `rt.toml` that describes one or more
crates and the dependencies they need.

## A new package

`rt new` creates a package with a binary crate:

```sh
rt new hello
```

```text
hello/
├── rt.toml
├── .gitignore
└── src/
    └── main.rt
```

`src/main.rt` is the *crate root* of the binary crate, the file the compiler
starts from:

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

`rt.toml` is the package's manifest. It uses Cargo's format, so everything Cargo
supports works here: features, profiles, git and path dependencies.

```toml
[package]
name = "hello"
version = "0.1.0"
edition = "2024"

[dependencies]
anyhow = "1.0"
```

The package name becomes the program's name. Every new package depends on
`anyhow`, the crate behind `T!` results ([Chapter 9](ch09-00-error-handling.md)).
The first build also creates `rt.lock`, which pins the exact version of every
dependency. Commit it, so everyone builds the same program.

You never edit the Rust that RT generates. It lives in the hidden folder `.rt/`
next to `rt.toml`, along with the build output, and `.gitignore` already lists
it. [Seeing What RT Does](ch04-06-seeing-what-rt-does.md) shows how to read it.

## Which file is which crate

The place of a file decides what it is:

| File | What it is |
|---|---|
| `src/main.rt` | the binary crate, named after the package |
| `src/lib.rt` | the library crate, named after the package |
| `src/bin/tool.rt` | one more binary crate, run with `rt run --bin tool` |
| `tests/api.rt` | an integration test: its own program, which uses the library |
| `examples/demo.rt` | an extra example program |

A package can have at most one library crate and as many binary crates as you
like. Every other `.rt` file in `src/` is a module of the main crate (the
library, if there is one), which the [next section](ch07-02-modules-are-files.md)
explains. When a package has more than one program, choose one with
`rt run --bin <name>`.

`rt new hello --lib` creates a package with `src/lib.rt` instead of
`src/main.rt`, and `rt test` runs its tests:

```rt,test
// Run the tests with: rt test
fn add(a: int, b: int) -> int {
    a + b
}

test "add works" {
    assert_eq(add(2, 3), 5)
}
```

`rt new hello --web` creates a small JSON service with axum, tokio and serde.

## A library and a program together

Services usually have both crates: `src/lib.rt` holds the code, `src/main.rt`
is a thin starter that wires it up and runs it, and `tests/` calls the library
directly, without starting a server. This is the layout of the inventory
service ([`examples/inventory`](https://github.com/Shivam909058/easy-rust/tree/main/examples/inventory)):

```text
inventory/
├── rt.toml
├── src/
│   ├── lib.rt
│   ├── main.rt
│   ├── config.rt
│   ├── error.rt
│   ├── models.rt
│   ├── routes.rt
│   ├── routes/
│   │   ├── health.rt
│   │   └── items.rt
│   ├── state.rt
│   ├── store.rt
│   └── worker.rt
└── tests/
    └── api.rt
```

`src/lib.rt` has no code of its own here. It exists to say "the modules in
`src/` form a library":

```rt,ignore
// The inventory service as a library: `main.rt` starts it, `tests/` call it directly.
// Every file in src/ is a module of this library; nothing needs to be declared.
```

With a `lib.rt`, the modules belong to the library, and `main.rt` reaches
them with plain `use config.Config`, as if they were its own. Code outside the
library crate, namely `tests/` and `src/bin/`, names the library by the package
name. These are the first imports of `tests/api.rt`:

```rt,ignore
use axum.Router
use axum.body.Body
use axum.http.{Request, StatusCode}
use http_body_util.BodyExt
use serde_json.{json, Value}
use tower.ServiceExt
use inventory.routes.router
use inventory.state.AppState
```

The last two lines import from `inventory`, the library; the others come from
dependencies. [Test Organization](ch11-03-test-organization.md) shows how
integration tests are written.

## Crates from crates.io

Other people's crates are dependencies. Add one with `rt add`, which edits
`rt.toml` and `rt.lock` for you:

```sh
rt add serde --features derive
```

```toml
[dependencies]
anyhow = "1.0"
serde = { version = "1.0.230", features = ["derive"] }
```

In code, a dependency's name starts a path like any module's does:
`use serde.Serialize`, or `tokio.spawn(...)` with no `use` at all. Crates with a
dash in their name use an underscore in code: the `tracing-subscriber` crate is
`tracing_subscriber`. [Using and Sharing Crates](ch14-02-crates.md) covers
versions, features and publishing.

## Workspaces

When one repository holds several packages that belong together, a *workspace*
builds them as one. A workspace is a folder whose `rt.toml` lists its members.
This is [`examples/shop`](https://github.com/Shivam909058/easy-rust/tree/main/examples/shop):
two services sharing one library.

```text
shop/
├── rt.toml
├── libs/
│   └── common/
│       ├── rt.toml
│       └── src/
│           ├── lib.rt
│           └── ids.rt
└── services/
    ├── users/
    │   ├── rt.toml
    │   └── src/main.rt
    └── orders/
        ├── rt.toml
        └── src/main.rt
```

```toml
# A workspace: several services + shared libraries, built together.
[workspace]
members = ["libs/common", "services/users", "services/orders"]
resolver = "3"
```

Every member is an ordinary package. The services depend on `common` with a
path dependency in their `rt.toml` and use it like any crate. In the
workspace folder, `rt build` and `rt test` cover all packages, and
`rt run -p users` runs one service. All members share one build cache and one
`rt.lock`. [Workspaces](ch14-03-workspaces.md) goes through the details.

## Mixing RT and Rust

A package may contain plain `.rs` files next to `.rt` files. RT uses them as
they are, so they declare their own modules (`mod utils;`) the usual way. That
lets you port a Rust project one file at a time; `rt init` starts the process
in an existing cargo project. [Using RT](using-rt.md) describes the steps.
