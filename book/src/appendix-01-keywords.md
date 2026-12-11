# A - Keywords

The words below mean something to the RT parser. Treat every word in the first
two tables as reserved: do not use it as the name of a variable, function,
field or parameter. A few of them are accepted as names in some positions, but
the Rust that RT generates then fails to build or means something else.

## Keywords RT uses

| Keyword | Used for | Example |
|---|---|---|
| `fn` | declaring a function; the function type `fn(A) -> B` | `fn add(a: int, b: int) -> int` |
| `let` | an unchangeable variable | `let total = 0` |
| `var` | a changeable variable; a parameter that is changeable inside the function | `var count = 0`, `fn f(var n: int)` |
| `const`, `static` | constants and statics | `const MAX = 10` |
| `struct` | a struct | `struct User { name: str }` |
| `enum` | an enum | `enum Color { Red, Green }` |
| `trait` | a trait | `trait Shape { fn area(self) -> float }` |
| `impl` | implementing a trait or adding methods; the type `impl Trait` | `impl Shape for Square { }` |
| `type` | a type alias | `type Id = int` |
| `use` | importing names | `use std.collections.HashMap` |
| `pub` | accepted before an item; items are public already, and `pub use` re-exports | `pub use models.User` |
| `private` | keeps an item, field or method out of other modules | `private fn helper()` |
| `if`, `else` | conditions, usable as a value | `if n > 0 { "pos" } else { "neg" }` |
| `match` | pattern matching | `match n { 0 => "zero", _ => "other" }` |
| `while`, `for`, `in`, `loop` | loops | `for i in 0..3 { }` |
| `break`, `continue` | leaving or skipping a loop turn, with an optional label | `break 'outer`, `break value` |
| `return` | returning early | `return Err("bad")` |
| `as` | a cast; a rename in `use` | `x as float`, `use a.b as c` |
| `and`, `or`, `not` | `&&`, `\|\|`, `!` | `a and not b` |
| `true`, `false` | the two `bool` values | `let ok = true` |
| `async`, `await` | async functions and blocks; `.await` after an expression | `async fn f()`, `f().await` |
| `move` | a closure or async block that owns what it captures | `move \|\| x + 1` |
| `mut` | a parameter that changes the caller's value; a `mut self` method; `mut x` at a call site; `&mut` types | `fn f(mut n: int)`, `f(mut n)` |
| `ref` | a read-only parameter; `ref x` at a call site; `ref` in patterns | `fn f(ref xs: list[int])`, `f(ref xs)` |
| `self`, `Self` | the value a method works on; the type being defined | `self.name`, `Self(x: 0)` |
| `where` | trait bounds after a signature | `where T: Clone` |
| `dyn` | trait objects | `Box<dyn Shape>` |
| `crate`, `super` | path starts in `use` lines and paths | `use super.helpers.f` |

RT also has `mod name { }`, `union`, `unsafe`, `extern "C"` and `macro_rules!`,
written as in Rust. See [Coming from Rust](coming-from-rust.md).

## Words that count only in one place

These words are keywords in one position and ordinary names everywhere else.

| Word | Where it counts | Example |
|---|---|---|
| `own` | before `self` in a parameter list: the method takes the value itself | `fn finish(own self) -> str` |
| `test` | at the start of an item, followed by a string: a test block | `test "adds" { }` |
| `rust` | before `{`: a block of plain Rust | `rust { pub fn f() { } }` |

`async test "name" { }` is a test block that runs on tokio.

## Rust keywords that are not RT keywords

Words such as `gen`, `box` or `try` mean nothing to RT, so you may
use them as names. When a name is a Rust keyword, RT writes it as a *raw
identifier* (`r#type`), so the generated Rust builds:

```rt
struct Event {
    type: str
    gen: int
    mod: int
}

fn describe(box: int) -> str {
    "box {box}"
}

fn main() {
    let e = Event(type: "click", gen: 2, mod: 3)
    let try = e.gen + e.mod
    print(e.type, try, describe(7))
}
```

```output
click 5 box 7
```

The generated struct shows the raw identifiers:

```rust
pub struct Event {
    pub r#type: String,
    pub r#gen: i64,
    pub r#mod: i64,
}
```

serde sees the plain name, so a JSON field `"type"` maps to a field called
`type`. These Rust keywords are written as raw identifiers when you use them as
names:

```text
abstract  become  box  do  extern  final  gen  macro  mod  override  priv
try  type  typeof  union  unsafe  unsized  virtual  yield
```

`type` is on the list because it is also an RT keyword that only counts at the
start of an item or statement: `type: str` is a fine field and `let type = 1`
a fine variable, but a statement that begins with `type` is a type alias.
`self`, `Self`, `crate` and `super` are never made raw.
