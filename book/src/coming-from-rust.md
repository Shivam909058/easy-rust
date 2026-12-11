# Coming from Rust

RT is Rust with a lighter syntax. The types, the ownership model underneath,
the crates and the compiler are the ones you know. The difference is that RT
decides where to move, clone and borrow from how you declare parameters, so
most of the annotations you write by hand disappear.

This page is the quick orientation. [Using RT](using-rt.md) walks through
porting a project, [How RT Translates to Rust](reference-translation.md) shows
the generated code construct by construct.

## Rust to RT

| Rust | RT |
|---|---|
| `let x = 1;` | `let x = 1` |
| `let mut x = 1;` | `var x = 1` |
| `i64`, `f64`, `String`, `u8` | `int`, `float`, `str`, `byte` (all Rust names work too) |
| `Vec<T>`, `HashMap<K, V>`, `HashSet<T>` | `list[T]`, `map[K, V]`, `set[T]` |
| `Option<T>` | `T?` |
| `anyhow::Result<T>` | `T!` |
| `-> anyhow::Result<()>` | `-> !` |
| `-> !` (never returns) | `-> never` |
| `fn f(x: T)` | `fn f(x: T)` (the caller keeps a copy) |
| `fn f(mut x: T)` | `fn f(var x: T)` |
| `fn f(x: &mut T)`, `f(&mut y)` | `fn f(mut x: T)`, `f(mut y)` |
| `fn f(x: &T)`, `f(&y)` | `fn f(ref x: T)`, `f(ref y)` |
| `&self`, `&mut self`, `self` | `self`, `mut self`, `own self` |
| `User { name: n, age: 3 }` | `User(name: n, age: 3)` or `User(n, 3)` |
| `User { age: 4, ..base }` | `User(..base, age: 4)` |
| `Shape::Circle { r: 1.0 }` | `Shape.Circle(1.0)` |
| `a::b::c()` | `a.b.c()` (`::` is accepted) |
| `mod a;` | nothing: files are modules |
| `format!("{} of {}", n, total)` | `"{n} of {total}"` |
| `println!("{:?}", x)` | `print(x)` |
| `#[derive(Serialize)]` | `@derive(Serialize)` |
| `impl P { fn f(&self) {} }` | methods inside `struct P { }` (a separate `impl` also works) |

A plain parameter is the one to notice. In Rust, `fn f(x: T)` takes ownership
and the caller loses the value. In RT, the caller keeps using it: RT passes a
clone if the variable is used again and moves it if this is the last use. `var`
and `mut` also differ: `var x: T` is Rust's `mut x: T`, while RT's `mut x: T`
is a mutable *borrow*.

## What RT does for you

```rt
struct Report {
    title: str
    lines: list[str] = []

    fn record(mut self, line: str) {
        self.lines.push(line)
    }
}

fn render(report: Report) -> str {
    "{report.title}: {report.lines.len()} lines"
}

fn load(text: str) -> Report! {
    if text.is_empty() {
        return Err("nothing to load")
    }
    var report = Report(title: "log")
    for line in text.lines() {
        report.record(line.to_string())
    }
    report
}

fn main() -> ! {
    let r = load("a\nb")?
    print(render(r))
    print(render(r))
    print(r == r)
}
```

```output
log: 2 lines
log: 2 lines
true
```

- **Move on last use, clone before.** The first `render(r)` clones, the second
  is not the last use either (`r == r` follows), so it clones too.
- **Ok wrapping.** `report` is returned as `Ok(report)`.
- **Derives.** `Debug`, `Clone` and `PartialEq` are added when every field
  supports them. See [Derivable Traits](appendix-03-derivable-traits.md).
- **Clone bounds.** Generic parameters get `T: Clone`.
- **Literals.** `Report(title: "log")` converts to `String`.
- **Strings and numbers.** Interpolation in any string, and `int`/`usize`
  casts in comparisons and indexes.

The price is that a clone can be hidden. Clones show up in `rt emit`.

## Keeping control

- `ref x: T` and `mut x: T` borrow instead of copying. Use them for large
  values read often and for values the callee changes.
- `&T`, `&mut T`, `&x`, `Box<dyn Trait>`, lifetimes, turbofish and `where`
  clauses are written as in Rust.
- `rt emit file.rt` shows exactly what was generated.
- [`rust { }` blocks and `.rs` files](ch20-01-rust-blocks.md) take over where
  you want to write Rust itself.

## Native Rust features

These are RT syntax, so no escape hatch is needed:

| Feature | RT form |
|---|---|
| unsafe code | `unsafe { }`, `unsafe fn`, `unsafe impl`, `unsafe trait` |
| raw pointers | `*const T`, `*mut T`, `&raw const x` |
| globals | `static mut` |
| FFI | `extern "C" fn`, `extern "C" { }` (body is Rust) |
| visibility | `private`, `pub(crate)` |
| const evaluation | `const fn` |
| attributes | `@allow(..)` on items and statements, `#![allow(..)]` |
| blocks as values | `let x = { ... }`, `'a: { break 'a v }` |
| traits | `type Item`, `const N: int`, `<Rhs = Self>` |
| conditions | `if let Some(x) = a && x > 3` |
| types | `[int; 3]`, `-> never`, `union` |
| closures | `async \|x\| ..` |
| modules | `mod name { }` (inside, `super.x` is the parent) |
| macros | `macro_rules!` (body is Rust) |

A few of them in one program:

```rt
const fn square(n: int) -> int {
    n * n
}

static mut CALLS: int = 0

mod shapes {
    fn sides() -> [int; 3] {
        [3, 4, 5]
    }
}

fn main() {
    let found = 'search: {
        for n in shapes.sides() {
            if square(n) > 10 {
                break 'search n
            }
        }
        0
    }
    unsafe {
        CALLS += 1
    }
    let calls = unsafe { CALLS }
    let maybe: int? = Some(found)
    if let Some(n) = maybe && n > 3 {
        print("first big side {n}, calls {calls}")
    }
}
```

```output
first big side 4, calls 1
```

Not everything in Rust has an RT spelling. The fully qualified form
`<Type as Trait>::f()` and full ranges as arguments, such as `v.drain(..)`, are
two examples: write them in a `rust { }` block.

## Porting a project

`rt init` converts a cargo project in place: every `Cargo.toml` becomes
`rt.toml`, `Cargo.lock` becomes `rt.lock`, and `.rt/` is added to
`.gitignore`. Your `.rs` files build unchanged, so you can convert one file at a
time by renaming it to `.rt`.

```sh
rt init
rt build
rt test
```

[Porting an existing Rust project](using-rt.md#porting-an-existing-rust-project)
shows each step, and [what to keep in Rust](using-rt.md#what-to-keep-in-rust).

## Summary

Write the Rust you mean, with less punctuation. Plain parameters copy, `ref` and
`mut` borrow, `T!` and `T?` replace `Result` and `Option`, files are modules,
and `rt emit` and `rust { }` are there when you want the details.
