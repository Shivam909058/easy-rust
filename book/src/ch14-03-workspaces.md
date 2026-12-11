# Workspaces

When a project grows, you may want to split it into several packages: a library
of shared code and a few programs that use it, for example. A *workspace* is a
set of packages that are built together, with one `rt.lock` and one build folder.

## Creating a workspace

Make a folder with an `rt.toml` that has a `[workspace]` section instead of
`[package]`:

```toml
[workspace]
members = ["adder", "add_one"]
resolver = "3"
```

Then create the members inside it:

```sh
rt new add_one --lib
rt new adder
```

The layout is:

```text
add/
├── rt.toml        [workspace]
├── add_one/
│   ├── rt.toml
│   └── src/lib.rt
└── adder/
    ├── rt.toml
    └── src/main.rt
```

## Depending on another member

Members don't see each other automatically. Add a path dependency to
`adder/rt.toml`:

```toml
[dependencies]
add_one = { path = "../add_one" }
```

Put a function in the library, with a test:

```rt,ignore
// add_one/src/lib.rt
fn add_one(x: int) -> int {
    x + 1
}

test "adds one" {
    assert_eq(add_one(2), 3)
}
```

And use it from the program:

```rt,ignore
// adder/src/main.rt
use add_one.add_one

fn main() {
    let n = 10
    print("{n} plus one is {add_one(n)}")
}
```

From the workspace folder:

```sh
rt run -p adder      # prints: 10 plus one is 11
rt test              # tests every member
rt test -p add_one   # tests one member
rt build --release   # builds every member
```

Inside a member's folder, `rt run`, `rt test` and `rt add` apply to that package
only.

## Sharing dependency versions

All members share one `rt.lock`. To state a version in one place too, list it in
the root `rt.toml`:

```toml
[workspace.dependencies]
anyhow = "1.0"
```

and refer to it from a member:

```toml
[dependencies]
anyhow = { workspace = true }
```

A member can only use the crates listed in its own `[dependencies]`.

The repository of RT has a bigger example in `examples/shop`: two services that
share a library. [Microservices with Workspaces](microservices.md) builds on
the same idea. Each member is published separately, with `rt publish -p <name>`.
