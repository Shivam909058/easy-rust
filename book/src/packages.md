# Writing and Publishing RT Packages

A library written in RT is a package like any other: other RT projects use it,
Rust projects use it, and you can publish it on [crates.io](https://crates.io).
This page shows the three ways to share one: a folder next to your project, a
workspace, and crates.io.

## A library in RT

Create a library with `rt new --lib`:

```sh
rt new --lib mylog
```

Everything in `src/lib.rt` (and in the modules next to it) is the library. Items
are public unless they are marked `private`:

```rt,ignore
// mylog/src/lib.rt
enum Level {
    Info
    Warn
}

struct Logger {
    name: str
    level: Level = Info
    max: int = 3

    fn log(self, msg: str) -> str {
        "[{self.name}] {msg}"
    }
}

struct Pair(int, int)

fn greet(who: str) -> str {
    "hello {who}"
}
```

Run its tests with `rt test`, as in any RT project.

## Using it from another project

Add it as a `path` dependency in the other project's `rt.toml`. The folder can be
anywhere: inside the project, next to it, or elsewhere on your disk.

```toml
[dependencies]
mylog = { path = "../mylog" }
```

Then use it like code of your own project:

```rt,ignore
// app/src/main.rt
use mylog.{Logger, Level}

fn main() {
    let l = Logger("app")
    print(l.log("up"), l.level, l.max)
    let w = Logger(name: "w", level: Warn)
    print(w.level, mylog.Pair(1, 2).1)
}
```

It prints:

```text
[app] up Info 3
Warn 2
```

Everything RT does for your own structs and enums works for the library's too:

- `Logger("app")` fills `level` and `max` from their defaults. A default is
  computed where the struct is defined, so `level: Level = Info` works even
  though the app never imports `Info`.
- `Warn` is found in `Level` without writing `Level.Warn`.
- `mylog.Pair(1, 2)` builds a tuple struct; `mylog.greet("rt")` calls a function.
- `print(l.level)` shows `Info`: RT added `Debug` to the enum.

`rt run` translates the library too (into its own hidden `.rt/` folder) and
builds both. If the library has an error, the message points at the library's
`.rt` file and line.

## Several packages in one repository

A workspace keeps related packages together: shared libraries and the services
or tools that use them. The root `rt.toml` lists the members:

```toml
[workspace]
members = ["libs/*", "services/*"]
resolver = "3"
```

Members use each other with `path` dependencies, or through
`[workspace.dependencies]` and `name = { workspace = true }`. See
[Workspaces](ch14-03-workspaces.md) and
[Microservices with Workspaces](microservices.md).

## Publishing on crates.io

Log in to crates.io once with `cargo login`, then check and publish:

```sh
rt publish --dry-run    # builds the package exactly as it will be uploaded
rt publish
```

In a workspace, pick the package with `rt publish -p mylog`. The usual
crates.io rules apply: `rt.toml` needs a `description` and a `license`, and every
`path` dependency also needs a `version`.

What gets published:

- **The generated Rust crate.** Rust projects use it with cargo like any crate;
  they never need `rt`.
- **The RT files, in `rt-src/`.** When an RT project depends on your crate from
  crates.io (`rt add mylog`), `rt` reads them, so struct defaults, short enum
  variant names and the other RT conveniences work there too.

## Using Rust crates

The other direction needs nothing special: every crate on crates.io works in RT.
Add it with `rt add`, then call it with `.` paths. `ref p` lends `p` to a
function that takes a reference:

```sh
rt add serde --features derive
rt add serde_json
```

```rt
use serde.Serialize

@derive(Serialize)
struct Point {
    x: int
    y: int
}

fn main() -> ! {
    let p = Point(1, 2)
    print(serde_json.to_string(ref p)?)
}
```

```output
{"x":1,"y":2}
```

## Summary

- An RT library is an RT project with `src/lib.rt`; others use it with a `path`
  dependency, from anywhere on disk, with all of RT's conveniences.
- A workspace holds several packages that share code.
- `rt publish` puts the library on crates.io for both Rust and RT users.
