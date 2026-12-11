# Macros

A *macro* is code that writes code, expanded while the program compiles. You
can tell one by the `!` after its name: `vec!`, `format!`, `write!`,
`assert!`. A macro can do what a function cannot: take any number of arguments,
define items, or check a format string at compile time.

RT does not translate what is between a macro's brackets. The contents are
Rust, passed through unchanged. That means no RT string interpolation and no RT
conversions inside them; use `{}` placeholders as Rust does.

```rt
use serde_json.json

fn main() {
    let items = vec![1, 2, 3]
    let line = format!("{} items", items.len())
    let doc = json!({"ok": true, "count": 3})
    print(line)
    print(doc)
}
```

```output
3 items
{"count":3,"ok":true}
```

You rarely need `format!` or `println!` in RT: `"{items.len()} items"` and
`print` do the same job.

## Writing a declarative macro

`macro_rules!` matches the shape of its input and produces code. Its body is
Rust, kept as written. This one takes one or more values and returns the
largest:

```rt
macro_rules! largest {
    ($a:expr) => { $a };
    ($a:expr, $($rest:expr),+) => {
        std::cmp::max($a, largest!($($rest),+))
    };
}

fn main() {
    print(largest!(4))
    print(largest!(1, 9, 3))
}
```

```output
4
9
```

Each rule is a pattern and an expansion. `$a:expr` captures an expression,
and `$($rest:expr),+` captures one or more of them separated by commas.
Define a macro above the code that uses it in the same file.

## Procedural macros

Derives such as `@derive(Serialize)`, attributes such as `@tokio.test` and
function-like macros such as `sqlx.query!` are *procedural macros*: Rust
programs that run inside the compiler. Using them from RT needs nothing
special:

```rt
use serde.Serialize

@derive(Serialize)
struct User {
    name: str
}

fn main() -> ! {
    let u = User(name: "Ada")
    print(serde_json.to_string(ref u)?)
}
```

```output
{"name":"Ada"}
```

Writing one takes a separate library crate with `proc-macro = true` and the
`syn` and `quote` crates. Write that crate in Rust: put `.rs` files in a
[workspace](ch14-03-workspaces.md) member, and depend on it from your RT
packages by path. The Rust Book's
[macro chapter](https://doc.rust-lang.org/book/ch20-05-macros.html) applies as
it stands.

## Summary

Use macros as in Rust, remembering that their contents are Rust. Define simple
ones with `macro_rules!`. Procedural macros are Rust crates that RT code uses
like any other.
