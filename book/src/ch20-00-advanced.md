# Advanced Features

You can write most programs with what the earlier chapters cover. This chapter
collects the tools you reach for now and then: writing plain Rust where RT has
no syntax of its own, the more precise parts of traits and types, functions
that take or return other functions, and macros.

You do not need to learn these in order, or all at once. Come back when you
meet one.

- [Writing Rust Inside RT](ch20-01-rust-blocks.md): `rust { }` blocks and `.rs`
  files, the way out when you need something RT does not spell itself.
- [Advanced Traits](ch20-02-advanced-traits.md): associated types, operator
  overloading, methods with the same name, supertraits and newtypes.
- [Advanced Types](ch20-03-advanced-types.md): newtypes, type aliases, `never`
  and unsized types.
- [Advanced Functions and Closures](ch20-04-advanced-functions.md): function
  pointers and returning closures.
- [Macros](ch20-05-macros.md): using them, and writing your own.

The Rust Book's chapter on advanced features starts with `unsafe`. RT has the
same `unsafe`, written the same way, and the first section below shows it
together with the other escape hatches.
