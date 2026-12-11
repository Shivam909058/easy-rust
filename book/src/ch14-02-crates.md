# Using and Sharing Crates

A *crate* is a Rust library or program. [crates.io](https://crates.io) is the
public registry where people publish them, and every one of them works in RT.

## Adding a dependency

```sh
rt add serde_json
rt add serde --features derive
rt remove serde_json
```

`rt add` finds the latest compatible version and writes it to the
`[dependencies]` section of `rt.toml`. The exact versions that were picked are
recorded in `rt.lock`. Commit that file, so that everyone builds with the same
versions.

Then use the crate like a module:

```rt
use serde.Serialize

@derive(Serialize)
struct Book {
    title: str
    pages: int
}

fn main() -> ! {
    let book = Book("RT", 300)
    print(serde_json.to_string(ref book)?)
}
```

```output
{"title":"RT","pages":300}
```

The documentation of every published crate is on [docs.rs](https://docs.rs). It
is written for Rust, so read `::` as `.` and `Vec<T>` as `list[T]`.

## Documenting your library

Comments starting with `///` document the item, field or variant below them.
They become ordinary Rust documentation, so your users see them on docs.rs.

```rt
/// Returns the area of a rectangle.
fn area(width: float, height: float) -> float {
    width * height
}

fn main() {
    print(area(3.0, 4.0))
}
```

```output
12
```

## Choosing what is public

Items in RT are public unless you write `private` before them. Before you share a
library, mark the helpers `private`: whatever stays public is a promise to your
users.

To give users a shorter path than your folder layout, re-export an item with
`pub use` in `src/lib.rt`:

```rt,ignore
// src/lib.rt
pub use shapes.round.Circle    // users write `use mylib.Circle`
```

## Using your library from another project

An RT library is a normal package (`rt new mylog --lib`). Another RT project can
use it with a *path dependency*, wherever the folder is, inside the project or
outside it:

```toml
[dependencies]
mylog = { path = "../mylog" }
```

Its structs (including field defaults), enums (including bare variant names),
tuple structs and functions work as if they were your own:

```rt,ignore
use mylog.{Logger, Level}

fn main() {
    let log = Logger("app")          // the other fields have defaults
    let pair = mylog.Pair(1, 2)
    print(log.level, pair.0)
}
```

## Publishing to crates.io

You need a crates.io account and a token, given to cargo once with
`cargo login`. crates.io also requires a description and a license:

```toml
[package]
name = "mylog"
version = "0.1.0"
edition = "2024"
description = "A tiny logger"
license = "MIT"
```

Then check the package, and publish it:

```sh
rt publish --dry-run   # builds the package without uploading
rt publish
```

The published crate is plain generated Rust, so Rust projects use it with cargo
like any other crate. It also carries your RT files in `rt-src/`, so RT projects
that depend on it get the same conveniences as with a path dependency (field
defaults, enum variants).

A published version is permanent: you cannot overwrite it. To release a change,
raise `version` and publish again. If a version is badly broken, *yank* it with
`cargo yank --version 0.1.0 mylog`. Yanking stops new projects from picking that
version; projects that already have it in their lock file keep working.

For a longer walkthrough, see
[Writing and Publishing RT Packages](packages.md).
