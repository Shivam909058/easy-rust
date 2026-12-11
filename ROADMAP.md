# Roadmap

RT's goal: everything Rust can do, with easier syntax.

## Done: native syntax for the rest of Rust

`unsafe` blocks, functions, impls and traits; raw pointers and `&raw const x`;
`static mut`; `extern "C"` blocks and functions; `macro_rules!`; `#![...]` and
attributes on statements; block expressions and labeled blocks; associated
types and consts in traits; generic defaults; `const fn`; `pub(crate)`; let
chains; fixed-size arrays; `never`; `async` closures; inline `mod`; `union`.

## Done: RT packages

Libraries in pure RT: used by `path`, in a workspace or from crates.io (their
RT files travel in `rt-src/`), published with `rt publish`.

## Later

- RT packages used through `git` dependencies read their RT names too (today the
  RT conveniences work for `path` and crates.io dependencies).
