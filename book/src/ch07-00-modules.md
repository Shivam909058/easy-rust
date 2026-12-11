# Packages, Crates and Modules

A program that fits in one file is easy to keep in your head. A bigger one
needs structure: a place for the database code, another for the HTTP handlers,
and a way to say which parts other code may touch. This chapter is about that
structure. RT uses Rust's names for its pieces:

- A *package* is a folder with an `rt.toml` file. It is what `rt new` creates
  and what you build, test and ship.
- A *crate* is one thing the compiler builds: a program (a *binary crate*) or
  a library that other code can use (a *library crate*). A package holds one
  or more crates.
- A *module* is a named group of items, such as functions, structs and enums,
  inside a crate. Modules organize code and decide what is private.
- A *path* is the name of an item, such as `routes.items.list`.

Here RT is simpler than Rust. In Rust you declare each module with a `mod` line
and keep those lines in step with your files. In RT there is nothing to
declare: **every `.rt` file is a module, and folders nest.** `rt` writes the
`mod` lines when it translates your code.

```text
src/
├── main.rt            the program
├── models.rt          module `models`
├── routes.rt          module `routes`
└── routes/
    └── items.rt       module `routes.items`
```

Using a module's items from another file takes one `use` line per name, with
dots between the parts. These are the first lines of `src/main.rt` in the
inventory service, a complete project that this chapter and
[Building a Production Service](production.md) use for examples
([`examples/inventory`](https://github.com/Shivam909058/easy-rust/tree/main/examples/inventory)):

```rt,ignore
use config.Config
use routes.router
use state.AppState
use worker.low_stock_reporter
use tracing_subscriber.EnvFilter
```

The first four lines name modules of this project (`config`, `routes`, `state`,
`worker`); the last names an item from a dependency, the `tracing-subscriber`
crate.

The chapter has four sections:

- [Packages and Crates](ch07-01-packages-and-crates.md) explains `rt.toml`, the
  files that make a program or a library, and how several packages form a
  workspace.
- [Modules Are Files](ch07-02-modules-are-files.md) shows how files and folders
  become modules, and what `rt` generates for them.
- [Paths and use](ch07-03-paths-and-use.md) covers naming items: paths, `use`
  with groups, globs and aliases, `crate`, `super` and re-exports.
- [Privacy](ch07-04-privacy.md) explains what `private` hides and from whom.
