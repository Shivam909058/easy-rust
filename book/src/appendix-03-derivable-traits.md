# C - Derivable Traits

In Rust you write `#[derive(Debug, Clone, PartialEq)]` above almost every struct
and enum. RT writes those three for you, when they can work, and lets you add
others with `@derive(...)`. This appendix says exactly when RT derives what,
how to add more, and how to turn the automatic ones off.

## What RT derives for you

Every struct and enum gets `Debug`, `Clone` and `PartialEq`, each one only if
**every field** supports it:

| Trait | What you get | Needed for |
|---|---|---|
| `Debug` | printing with `print(x)`, `"{x:?}"` and `"{x:#?}"`; `assert_eq` messages | almost everything |
| `Clone` | `x.clone()`; RT's own copies when you use a value again | passing a value on and keeping it |
| `PartialEq` | `==` and `!=`; `assert_eq` | comparing and testing |

Here two structs get all three, because every field is a number, a `str`, an
`Option`, a list, or another struct that has them:

```rt
struct Point {
    x: float
    y: float
}

struct Segment {
    start: Point
    end: Point
    label: str?
    marks: list[int]
}

fn main() {
    let a = Point(x: 0.0, y: 0.0)
    let b = Point(x: 3.0, y: 4.0)
    let s = Segment(start: a, end: b, label: Some("hyp"), marks: [1, 2])
    let t = s
    print(s == t)
    print(t)
    print(Point(x: 3.0, y: 4.0) == b)
}
```

```output
true
Segment { start: Point { x: 0.0, y: 0.0 }, end: Point { x: 3.0, y: 4.0 }, label: Some("hyp"), marks: [1, 2] }
true
```

`let t = s` needs `Clone`, because `s` is used again on the next line, and
`print(t)` needs `Debug`. The generated code starts each type with the line
RT worked out:

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
    pub start: Point,
    pub end: Point,
    pub label: Option<String>,
    pub marks: Vec<i64>,
}
```

### When a field blocks a derive

RT checks each trait separately for each field type. A trait is dropped for the
whole struct as soon as one field cannot have it:

| Field type | `Debug` | `Clone` | `PartialEq` |
|---|---|---|---|
| `int`, `float`, `bool`, `char`, `byte` and the other number types | yes | yes | yes |
| `str`, `String` | yes | yes | yes |
| `list[T]`, `map[K, V]`, `set[T]`, `Vec`, `HashMap`, `HashSet`, `BTreeMap`, `BTreeSet`, `VecDeque`, `Option`, `T?`, `Box<T>`, tuples, arrays, slices | yes, if the element types have it | yes, if the element types have it | yes, if the element types have it |
| `Rc<T>`, `Arc<T>` | if `T` has it | always | if `T` has it |
| another struct or enum of yours | what that type got | what that type got | what that type got |
| a type parameter `T` of the struct | yes | yes | yes |
| a reference `&T` | if `T` has it | always | if `T` has it |
| `fn(A) -> B` | yes | yes | yes |
| `Mutex`, `RwLock`, `AtomicBool`, `AtomicI64`, `AtomicU64`, `AtomicUsize`, `Receiver`, `JoinHandle`, `File`, `TcpListener`, `TcpStream`, `OnceLock` | yes | **no** | **no** |
| a type whose name ends in `Error` (`io::Error`, `anyhow::Error`, ...) | yes | **no** | **no** |
| `T!` (a `Result`) | yes | **no** | **no** |
| any other type RT does not know, such as `Instant` or `Router` | assumed | assumed | **no** |
| `Box<dyn Trait>` | **no** | **no** | **no** |

"Assumed" means RT cannot see the type's definition, so it guesses that the
type has `Debug` and `Clone` and not `PartialEq`. If the guess is wrong the
Rust compiler tells you, and `@noderive` (below) is the fix.

A struct that holds a lock cannot be copied, so RT leaves `Clone` off, and a
program that tries to copy it is rejected:

```rt,compile_fail
use std.sync.Mutex

struct Counter {
    hits: Mutex<int>
}

fn main() {
    let c = Counter(hits: Mutex.new(0))
    let copy = c.clone()
    print(copy.hits.lock().unwrap())
}
```

```text
error[E0599]: no method named `clone` found for struct `Counter` in the current scope
  --> src/main.rt:9
  |
9 |     let copy = c.clone()
  |     ^ method not found in `Counter`
```

The same rule explains the `no method named clone` error that appears when
RT must copy a variable it cannot: [Troubleshooting](appendix-05-faq.md)
shows the fixes.

## Adding derives with @derive

`@derive(A, B)` adds traits to the automatic ones. Paths use dots:
`@derive(thiserror.Error)` is `#[derive(thiserror::Error)]`. These are the
standard traits you may add:

| Trait | Gives you | The fields must be |
|---|---|---|
| `Eq` | `Eq`, needed by `HashMap` and `HashSet` keys with `Hash` | `Eq`: no `float` |
| `Hash` | use as a key in `map[K, V]` or an element of `set[T]` | `Hash`: no `float` |
| `PartialOrd` | `<`, `<=`, `>`, `>=` | `PartialOrd` |
| `Ord` | sorting with `sort()`, `max()`, `BTreeMap` keys | `Ord`: no `float` |
| `Default` | `Point.default()`, all fields zero or empty | `Default` |
| `Copy` | the value is copied bit by bit, so using it again never needs a real clone | `Copy`: no `str`, no list |

`PartialOrd` and `Ord` compare field by field, in the order the fields are
written. Derive them with `Eq` and `PartialEq` (which RT adds already):

```rt
@derive(Hash, Eq, PartialOrd, Ord)
struct Version {
    major: int
    minor: int
}

@derive(Default, Copy)
struct Point {
    x: int
    y: int
}

fn main() {
    let a = Version(major: 1, minor: 2)
    let b = Version(major: 1, minor: 10)
    print(a < b, a == a.clone())
    let p = Point(x: 1, y: 2)
    let q = p
    print(p, q, Point.default())
}
```

```output
true true
Point { x: 1, y: 2 } Point { x: 1, y: 2 } Point { x: 0, y: 0 }
```

The attribute list RT writes keeps the automatic traits first:

```rust
#[derive(Debug, Clone, PartialEq, Hash, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: i64,
    pub minor: i64,
}
```

RT never adds `Eq`, `Hash`, `Ord`, `Default` or `Copy` by itself. `Default`
is the one you may not need: a field's `= default` value in the struct
declaration already fills fields that you leave out when you build a value.

### serde

`Serialize` and `Deserialize` come from the `serde` crate (`rt add serde
--features derive`) and are added with `@derive` too. In a struct that derives
`Deserialize`, a field with a default uses it when the input leaves the field
out, and a `T?` field becomes `None`:

```rt
use serde.{Deserialize, Serialize}

@derive(Serialize, Deserialize)
struct Settings {
    name: str
    retries: int = 3
    verbose: bool = false
    proxy: str?
}

fn main() -> ! {
    let s: Settings = serde_json.from_str(r#"{"name": "api"}"#)?
    print(s)
    print(serde_json.to_string(ref s)?)
}
```

```output
Settings { name: "api", retries: 3, verbose: false, proxy: None }
{"name":"api","retries":3,"verbose":false,"proxy":null}
```

RT writes a small function per default (`rt_default_Settings_retries`) and
points `#[serde(default = "...")]` at it. This applies to structs without type
parameters. Field attributes work as in Rust, with `@` for `#`:
`@serde(rename = "type") kind: str`.

## Turning the automatic derives off with @noderive

`@noderive` removes all three automatic derives from one type. Use it when you
want your own `impl`, or when the guess about an external type was wrong. Add
`@derive(...)` next to it for the traits you still want:

```rt
@noderive
@derive(Debug)
struct Temperature {
    celsius: float
    note: str
}

impl PartialEq for Temperature {
    fn eq(self, ref other: Temperature) -> bool {
        self.celsius == other.celsius
    }
}

fn main() {
    let a = Temperature(celsius: 21.5, note: "kitchen")
    let b = Temperature(celsius: 21.5, note: "garden")
    print(a == b, a.note, b.note)
    print(a)
}
```

```output
true kitchen garden
Temperature { celsius: 21.5, note: "kitchen" }
```

Two readings are equal here although their notes differ, which a derived
`PartialEq` would not allow. Without `Clone`, RT can no longer copy a
`Temperature` for you, so use `ref` parameters or `.iter()` when you pass one
around.

## Other traits

Traits that are not derivable, such as `Display`, `Iterator` and `Drop`, are
written as `impl` blocks, with RT's usual syntax:

```rt
use std.fmt

struct Meters(float)

impl fmt.Display for Meters {
    fn fmt(self, f: &mut fmt.Formatter) -> fmt.Result {
        write!(f, "{}m", self.0)
    }
}

fn main() {
    print(Meters(2.5))
}
```

```output
2.5m
```

[Traits: Shared Behavior](ch10-02-traits.md) covers them, and
[Defining and Instantiating Structs](ch05-01-defining-structs.md) shows how the
derived traits appear in daily use.
