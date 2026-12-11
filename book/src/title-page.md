# The RT Programming Language

*by The RT contributors*

RT is an easier way to write Rust. You write `.rt` files in a small, friendly
syntax, and the `rt` tool translates them into ordinary Rust and builds them
with `cargo`. What you ship is a Rust program: the same speed, the same crates,
one native binary. What you skip is the part of Rust that takes longest to
learn: lifetimes, borrow-checker errors, `String` versus `&str`, and the
boilerplate around errors, modules and derives.

This book is for programmers who know at least one language, such as Python,
JavaScript, Go or Java, and want Rust's speed and safety without Rust's
learning curve. It assumes no knowledge of Rust. If you already write Rust, it
shows you what changes and how to move a project over one file at a time.

Start with the [Introduction](introduction.md).

This version of the text assumes RT 0.1 (`rt version` prints `rt 0.1.0`) and
Rust 1.88 or later. Every example in it was compiled and run with that
version. The book's source is at <https://github.com/Shivam909058/easy-rust>.
