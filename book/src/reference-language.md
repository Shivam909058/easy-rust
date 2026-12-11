# Language Reference

The complete syntax of RT, section by section. For explanations, follow the
links to the chapters; for the Rust each construct becomes, see
[How RT Translates to Rust](reference-translation.md).

## Source files and statements

Source files end in `.rt` and are UTF-8. A statement ends at the end of its
line; `;` is optional and separates statements on one line. A line continues
onto the next when it is inside `( )`, `[ ]` or a map literal, when it ends with
a binary operator or `=`, or when the next line starts with `.`, `&&`, `||`,
`and`, `or` or `+`. `else` may start a new line.

Comments are `// line` and `/* block */` (which may nest). `/// text` above an
item, field or variant is documentation, shown by `cargo doc`.

## Literals

| Kind | Examples |
|---|---|
| integer | `42`, `1_000_000`, `0xff`, `0b1010`, `0o17`, `5u8` |
| float | `3.14`, `2.5e-3`, `1.0f32` |
| bool, char | `true`, `false`, `'a'`, `'\n'`, `'\u{1F600}'` |
| string | `"hi {name}"` |
| raw string | `r"no {interpolation}"`, `r#"may contain "quotes""#` |
| bytes | `b"abc"`, `b'a'` |
| list, map, tuple | `[1, 2]`, `[0; 8]`, `{"a": 1}`, `(1, "x")` |

An integer literal with nothing to fix its type is `i32`; write
`let big: int = 3_000_000_000`.

## Keywords

See [Appendix A](appendix-01-keywords.md). A name that is a Rust keyword, such
as `type` or `gen`, is allowed and becomes a raw identifier.

## Types

| RT | Rust |
|---|---|
| `int`, `float`, `bool`, `char`, `byte` | `i64`, `f64`, `bool`, `char`, `u8` |
| `str` | `String` (`&str` in `ref` parameters and constants) |
| `list[T]`, `map[K, V]`, `set[T]` | `Vec<T>`, `HashMap<K, V>`, `HashSet<T>` |
| `T?` | `Option<T>` |
| `T!` | `anyhow::Result<T>` |
| `(A, B)` | tuple |
| `[T; N]`, `[T]` | array, slice |
| `fn(A) -> B` | `impl Fn(A) -> B` as a parameter, `fn(A) -> B` elsewhere |
| `&T`, `&mut T`, `*const T`, `*mut T` | references and raw pointers |
| `Name<A>` or `Name[A]` | generic type |
| `Box<dyn Trait>`, `impl Trait` | same |

Every Rust type works. Paths in types use `.` or `::`.

## Variables, constants and statics

```rt
const MAX_USERS = 100
const APP: str = "rt"
static GREETING: str = "hi"

fn main() {
    let name = "Ada"
    var count = 0
    count += 1
    let age: int = 36
    let (a, b) = (1, 2)
    let ages = [age]
    let Some(first) = ages.first() else {
        return
    }
    print(MAX_USERS, APP, GREETING, name, count, a, b, first)
}
```

```output
100 rt hi Ada 1 1 2 36
```

`let` is fixed, `var` can change. A constant's type may be left out when its
value is a literal. `static mut` is allowed and needs `unsafe` to use. See
[Variables](ch03-01-variables.md).

## Functions

```text
[@attr] [private | pub(crate)] [const] [async] [unsafe] [extern "C"]
fn name[<generics>](params) [-> Return] [where ...] { body }
```

The last line of the body is the return value; `return x` returns early.

| Parameter | Meaning |
|---|---|
| `x: T` | the function gets its own value; the caller keeps using theirs |
| `var x: T` | same, changeable inside |
| `mut x: T` | changes the caller's value; call as `f(mut y)` |
| `ref x: T` | read-only borrow; call as `f(ref y)` |
| `Pat(x): T` | destructures the argument |
| `self`, `mut self`, `own self` | methods: read, change, consume |

A `str` parameter accepts both literals and `str` values.

```rt
fn total(ref items: list[int]) -> int {
    items.iter().sum()
}

fn double(mut n: int) {
    n *= 2
}

fn shout(var word: str) -> str {
    word.push('!')
    word
}

fn main() {
    let items = [1, 2, 3]
    var n = total(ref items)
    double(mut n)
    print(n, shout("go"))
}
```

```output
12 go!
```

`fn main` is the entry point of a program. `async fn main` runs on tokio, and
`fn main() -> !` may use `?`: an error is printed and the exit code is 1.
See [Functions](ch03-03-functions.md) and
[Borrowing](ch04-03-borrowing.md).

## Control flow

```rt
fn main() {
    let n: int = 7
    let size = if n > 5 { "big" } else { "small" }
    for i in 0..3 {
        print(i, size)
    }
    var k = 3
    while k > 0 {
        k -= 1
    }
    let found = loop {
        k += 1
        if k == 4 {
            break k * 10
        }
    }
    'outer: for a in 1..=3 {
        for b in 1..=3 {
            if b > a {
                continue 'outer
            }
        }
    }
    let early = 'block: {
        if found > 0 {
            break 'block "yes"
        }
        "no"
    }
    let maybe: int? = Some(found)
    if let Some(v) = maybe && v > 10 {
        print(v, early)
    }
}
```

```output
0 big
1 big
2 big
40 yes
```

`if`, `match`, `loop` and blocks are expressions. `while let` and `let else`
work as in Rust. See [Control Flow](ch03-05-control-flow.md).

## Operators

Rust's operators and precedence, plus `and`, `or`, `not`. `a as T` casts. `e?`
passes on an error or `None`. `e.await` waits for a future. Comparing or adding
an `int` with a `usize` (such as `i < xs.len()`) inserts the cast. See
[Appendix B](appendix-02-operators.md).

## Strings and interpolation

`{expression}` inside a string inserts its value; `{x:spec}` uses Rust's format
spec (`.2`, `>8`, `04`, `?`, `#?`); `{{` and `}}` are braces. A value without
`Display` is printed with its `Debug` form.

```rt
fn main() {
    let price: float = 3.5
    let tags = ["a", "b"]
    print("{price:.2}|{7:>3}|{tags}|{{ok}}")
}
```

```output
3.50|  7|["a", "b"]|{ok}
```

A plain literal is a `&str`. It becomes an owned `str` where one is needed: a
`str` type annotation, struct field or return value, list and map elements,
`push` and `insert` arguments, `var x = "..."`. Elsewhere write
`"text".to_string()`. `a + b` joins text when one side is a `str`. See
[Strings](ch08-02-strings.md).

## Structs

```text
@derive(..)
struct Name<T> {
    field: Type
    field2: Type = default        // may be left out when building
    private field3: Type?         // T? defaults to None
    fn method(self) { }
}
struct Meters(float)              // tuple struct
struct Marker                     // unit struct
```

```rt
struct User {
    name: str
    age: int = 0
    note: str?

    fn new(name: str) -> User {
        User(name: name)
    }

    fn birthday(mut self) {
        self.age += 1
    }
}

struct Meters(float)

fn main() {
    var a = User.new("Ada")
    a.birthday()
    let b = User("Bo", 3, None)
    let c = User(..b, name: "Cy")
    let User(name, age, ..) = c
    print(a.age, name, age, Meters(2.5).0)
}
```

```output
1 Cy 3 2.5
```

Fields and methods are public unless `private`. A struct with private fields can
only be built in its own module. `union` is declared like a struct. See
[Structs](ch05-00-structs.md).

## Enums

```rt
enum Shape {
    Circle(radius: float)
    Pair(int, int)
    Empty

    fn describe(self) -> str {
        match self {
            Circle(r) => "circle {r}"
            Pair(a, b) => "pair {a} {b}"
            Empty => "empty"
        }
    }
}

enum Code {
    Ok = 200
    Missing = 404
}

fn main() {
    for s in [Shape.Circle(1.0), Shape.Pair(1, 2), Empty] {
        print(s.describe())
    }
    print(Code.Missing as int)
}
```

```output
circle 1
pair 1 2
empty
404
```

A variant may be written without the enum name when exactly one enum the file
can see has it; otherwise write `Color.Red`. See
[Enums](ch06-00-enums.md).

## Patterns

Literals, ranges (`1..=5`), `a | b`, tuples, structs, slices (`[first, ..]`),
`_`, `..` and guards (`if cond`). `match` on a `str` accepts string
literals.

Arms are separated by newlines (commas allowed). `n @ 1..=9` binds the value
while testing it. A list can be matched by length and position:

```rt
fn describe(items: list[int]) -> str {
    match items {
        [] => "empty"
        [x] => "just {x}"
        [first, .., last] => "{first} to {last}"
    }
}

fn main() {
    print(describe([]))
    print(describe([5]))
    print(describe([1, 2, 3]))
}
```

```output
empty
just 5
1 to 3
```

See [Patterns](ch19-00-patterns.md).

## Traits, impls and generics

```rt
trait Area {
    fn area(self) -> float
    fn describe(self) -> str {
        "area {self.area():.1}"
    }
}

struct Square(float)

impl Area for Square {
    fn area(self) -> float {
        self.0 * self.0
    }
}

fn largest<T: PartialOrd>(items: list[T]) -> T {
    var best = items[0]
    for x in items {
        if x > best {
            best = x
        }
    }
    best
}

fn main() {
    let shapes: list[Box<dyn Area>] = [Box.new(Square(2.0))]
    for s in shapes.iter() {
        print(s.describe())
    }
    print(largest([3, 9, 2]))
}
```

```output
area 4.0
9
```

Also: supertraits (`trait A: B`), associated types and constants, `where`
clauses, `impl Type { }` blocks. Generic type parameters get a `Clone` bound.
See [Generics and Traits](ch10-00-generics-traits.md) and
[Advanced Traits](ch20-02-advanced-traits.md).

## Optional values and errors

| Syntax | Meaning |
|---|---|
| `-> T?` | return `Some(x)` or `None` |
| `-> T!` | may fail; return the plain value on success |
| `-> !` | may fail, returns nothing |
| `return Err("text {x}")` | fail with a message |
| `e?` | pass the error or `None` to the caller |
| `opt.ok_or("text")?` | turn a missing value into an error |
| `Result<T, E>` | typed errors; success values are wrapped in `Ok` too |

```rt
fn half(n: int) -> int! {
    if n % 2 != 0 {
        return Err("{n} is odd")
    }
    n / 2
}

fn first_even(ref xs: list[int]) -> int? {
    xs.iter().find(|x| *x % 2 == 0).copied()
}

fn main() -> ! {
    print(half(first_even(ref [3, 8]).ok_or("none")?)?)
    match half(3) {
        Ok(n) => print(n)
        Err(e) => print("failed: {e}")
    }
}
```

```output
4
failed: 3 is odd
```

`T!` needs the `anyhow` crate. Closures do not wrap in `Ok`. See
[Error Handling](ch09-00-error-handling.md).

## Collections and indexing

| Syntax | Meaning |
|---|---|
| `[a, b]`, `[]`, `[x; n]` | list |
| `{k: v}`, `{}` | map; the key is an expression |
| `let s: set[T] = [a, b]` | set |
| `xs[i]`, `xs[a..b]` | element, slice |
| `m[k]` | lookup; panics if missing |
| `m[k] = v`, `m[k] += v` | insert; add, starting from the default |

```rt
fn main() {
    var ages: map[str, int] = {"ada": 36}
    ages["ada"] += 1
    ages["bo"] = 5
    let seen: set[int] = [1, 1, 2]
    let xs = [10, 20, 30]
    print(ages["ada"], ages.get("zed"), seen.len(), xs[1..3])
}
```

```output
37 None 2 [20, 30]
```

RT knows a variable is a map from its type, a map literal, or a struct field of
map type; otherwise use `insert` and `get`. See
[Collections](ch08-00-collections.md).

## Closures

`|x| x * 2`, `|a: int| -> int { a }`, `move |x| ..`, `async |x| ..`. Iterator
closures receive references, so write `filter(|x| *x > 2)`. A closure that ends
in a value returns it; end the line with `;` to discard it. See
[Closures](ch13-01-closures.md).

## Async

`async fn`, `async { }`, `async move { }`, `e.await`, `async test "..." { }`.
Add tokio with `rt add tokio --features full`. See
[Async and Await](ch17-00-async.md).

## Modules, paths and use

Every `.rt` file is a module: `src/a.rt` is `a`, `src/a/b.rt` is `a.b`. There
are no `mod` lines. Modules belong to `src/lib.rt` if it exists, otherwise to
`src/main.rt`; `src/bin/`, `tests/` and `examples/` files are separate
programs.

```rt,ignore
use models.user.User
use models.order.{Order, Status}
use std.collections.BTreeMap
use db.*
use models.user as account
pub use models.user.User
```

In a path, `a.b` means `a::b` when `a` is a module, an imported module, a
dependency, `std`, `crate`, `super`, a capitalized type name, an RT type word or
`Self`. A local variable with the same name wins. `::` is always accepted. In
`routes.rt`, `items.list` names `list` in `routes/items.rt`.

You can also write an inline module with `mod name { }`; names inside use
`super.x` for the parent. See [Modules](ch07-00-modules.md).

## Built-in functions

| Function | Does |
|---|---|
| `print(a, b)`, `eprint(a)` | print to stdout or stderr, space-separated |
| `panic("..")`, `todo()`, `unreachable()` | stop the program |
| `assert(c)`, `assert(c, "msg")`, `assert_eq(a, b)`, `assert_ne(a, b)` | checks |
| `dbg(x)` | print a value with its location, and return it |
| `int(x)`, `float(x)`, `str(x)` | convert |

Your own function or import with the same name hides a built-in.

## Tests

```rt,ignore
fn add(a: int, b: int) -> int {
    a + b
}

test "adds" {
    assert_eq(add(2, 2), 4)
}

async test "async code" {
    assert_eq(add(1, 1), 2)
}
```

Tests may use `?`. Integration tests go in `tests/*.rt`. See
[Testing](ch11-00-testing.md).

## Attributes and derives

`@name`, `@name(args)`, `@a.b(args)` mean `#[name]`; `#[..]` also works, as do
`#![..]` at the top of a file. Attributes go on items, fields, variants and
statements. Structs and enums derive `Debug`, `Clone` and `PartialEq` when
every field supports them; `@derive` adds more and `@noderive` turns the
automatic ones off. In a struct deriving `Deserialize`, `= default` fields and
`T?` fields may be missing from the input. See
[Derivable Traits](appendix-03-derivable-traits.md).

## Macros

`name!(..)`, `name![..]`, `name!{..}` and `a.b.name!(..)` pass their contents to
Rust unchanged: no RT interpolation or conversions inside. `macro_rules!`
defines macros, with a Rust body. See [Macros](ch20-05-macros.md).

## Unsafe, FFI and Rust blocks

`unsafe { }`, `unsafe fn`, `unsafe impl`, `unsafe trait`, `&raw const x`,
`static mut`, `extern "C" fn` and `extern "C" { }` work as in Rust (the body of
`extern "C" { }` is Rust). `rust { }` embeds Rust as items, statements or a
value, and `.rs` files may sit beside `.rt` files. See
[Writing Rust Inside RT](ch20-01-rust-blocks.md).

## Limits

RT translates syntax using only local type information. Consequently:

- Type errors come from the Rust compiler, shown at your `.rt` line with Rust
  type names.
- Method arguments are not converted, except for the storing methods above.
- Closures do not get `Ok` wrapping.
- `<Type as Trait>.f()` calls a trait's function for a type, and a bare `..`
  as an argument means the whole range (`v.drain(..)`).
