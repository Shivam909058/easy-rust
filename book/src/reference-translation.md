# How RT Translates to Rust

Each construct below is shown with the Rust it becomes. `rt emit <file.rt>`
prints the translation of any file of yours; the generated code also carries a
header comment and, in crate roots, a small `__rt` helper for printing.

## Types and functions

| RT | Rust |
|---|---|
| `int`, `float`, `byte` | `i64`, `f64`, `u8` |
| `str`, `list[T]`, `map[K, V]`, `set[T]` | `String`, `Vec<T>`, `HashMap<K, V>`, `HashSet<T>` |
| `T?`, `T!`, `-> !`, `-> never` | `Option<T>`, `anyhow::Result<T>`, `anyhow::Result<()>`, `!` |
| `fn f(x: int)` | `pub fn f(x: i64)` |
| `fn f(var x: int)` | `pub fn f(mut x: i64)` |
| `fn f(mut x: T)`, `f(mut y)` | `x: &mut T`, `f(&mut y)` |
| `fn f(ref x: T)`, `f(ref y)` | `x: &T`, `f(&y)` (`&str` for `str`, `&[T]` for `list[T]`) |
| `fn f(s: str)` | `s: impl Into<String>`, then `let s: String = s.into();` |
| `self`, `mut self`, `own self` | `&self`, `&mut self`, `self` |
| `private fn` | `fn` without `pub` |

## Values

| RT | Rust |
|---|---|
| `var x = 0` | `let mut x = 0;` |
| `"a {x}"` | `format!("a {}", x)`, with `x` passed through a small formatting helper from `__rt` |
| `print(a, b)` | `println!("{} {}", a, b)`, arguments passed through the same helper |
| `[1, 2]`, `{k: v}` | `vec![1, 2]`, `std::collections::HashMap::from([(k, v)])` |
| `a and not b` | `a && !b` |
| `User(name: "a")` | `User { name: "a".to_string() }` plus defaults |
| `Shape.Circle(1.0)` | `Shape::Circle { radius: 1.0 }` |
| `use a.b.C` | `use crate::a::b::C;` (`std` and crate names stay as they are: `use std.collections.HashMap` becomes `use std::collections::HashMap;`) |
| `@derive(X)` | `#[derive(Debug, Clone, PartialEq, X)]` |
| `test "adds up" { }` | `#[test] fn adds_up()` in a `#[cfg(test)]` module |
| `@should_panic` or `@ignore` above a `test` | the same attribute on that `#[test]` function |

## Copies and moves

A variable handed over is cloned, except at its last use, where it is moved:

```rt
fn show(names: list[str]) {
    print(names.len())
}

fn main() {
    let names: list[str] = ["a"]
    show(names)
    show(names)
}
```

```output
1
1
```

```rust
let names: Vec<String> = vec!["a".to_string()];
show(names.clone());
show(names);
```

Inside loops and closures, a variable from outside is always cloned. Fields and
indexes are cloned when handed over. Numbers, `bool` and `char` are copied
without `clone()`.

## Structs and methods

```rt,ignore
struct Counter {
    count: int

    fn tick(mut self) {
        self.count += 1
    }
}
```

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Counter {
    pub count: i64,
}
impl Counter {
    pub fn tick(&mut self) {
        self.count += 1;
    }
}
```

## Errors

```rt,ignore
fn half(n: int) -> int! {
    if n % 2 != 0 {
        return Err("{n} is odd")
    }
    n / 2
}
```

The `return` becomes `Err(anyhow::anyhow!(..))` with the formatted message, and
the last line becomes `Ok(n / 2)`. `?` is Rust's `?`.

## Maps

| RT | Rust |
|---|---|
| `m[k]` | `m[&k].clone()` |
| `m[k] = v` | `m.insert(k, v)` |
| `m[k] += v` | `*m.entry(k).or_default() += v` |
| `xs[i]` with `i: int` | `xs[i as usize].clone()` |

## Passed through unchanged

Macro arguments, `rust { }` blocks, `.rs` files, `extern "C" { }` bodies and
`macro_rules!` bodies are Rust already and are copied as written.
