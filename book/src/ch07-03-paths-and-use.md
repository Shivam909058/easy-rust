# Paths and use

A *path* names an item: `models.Item`, `routes.items.list`, `std.cmp.max`. The
`use` keyword brings a path into scope under a short name, so you can write
`Item` instead of `models.Item`. RT writes paths with dots, where Rust uses
`::`; the `::` spelling is accepted too.

## Where a path starts

The first name tells RT where to look:

| First name | Where the path starts | Example |
|---|---|---|
| a top-level module | the root of the package | `state.AppState`, `shapes.round.describe()` |
| `crate` | the root, spelled out | `crate.util.double(1)` |
| `super` | the parent of the current module | `use super.Kind` |
| a child module | the current module | `health.check`, in `routes.rt` |
| `std`, or a crate from `rt.toml` | that crate | `std.time.Instant`, `tokio.spawn` |
| a type | the type's functions and variants | `Instant.now()`, `Direction.North` |

The standard library needs no entry in `rt.toml`; every other crate does. When a
first name could be a module or a variable, the variable wins, so a local
named `items` hides the module `items` inside that function.

Here is a program that uses paths and `use` with the standard library:

```rt
use std.cmp.max as bigger
use std.collections.{BTreeMap, HashSet}
use std.f64.consts.PI

fn main() {
    var ranks: BTreeMap<str, int> = BTreeMap.new()
    ranks.insert("b", 2)
    ranks.insert("a", 1)
    let seen: HashSet<int> = HashSet.new()
    print(ranks, seen.len())
    print(bigger(3, 9), std.cmp.min(3, 9), std::cmp::min(4, 2))
    print("{PI:.3}")
}
```

```output
{"a": 1, "b": 2} 0
9 3 2
3.142
```

`std.cmp.min(3, 9)` needs no `use` at all: a path works wherever you write it.
`use` only saves typing, and it makes the imports of a file easy to scan.

## The forms of use

| RT | Rust it becomes | Brings in |
|---|---|---|
| `use models.Item` | `use crate::models::Item;` | one item |
| `use models.{Item, Page}` | `use crate::models::{Item, Page};` | several items of one module |
| `use shapes.{round.Circle, flat.Rect}` | `use crate::shapes::{round::Circle, flat::Rect};` | items from submodules |
| `use util.*` | `use crate::util::*;` | everything public in `util` |
| `use shapes.Rect as Box` | `use crate::shapes::Rect as Box;` | one item under another name |
| `pub use round.Circle` | `pub use round::Circle;` | the item, and re-exports it |
| `use super.Kind` | `use super::Kind;` | an item of the parent module |

These are the imports at the top of `src/routes/items.rt` in the inventory
service, the first line from the `axum` crate, the fifth from this package:

```rt,ignore
use axum.Json
use axum.extract.{Path, Query, State}
use axum.http.StatusCode
use error.AppError
use models.{Item, NewItem, ItemPatch, Page}
use state.AppState
```

A common style, which `inventory` follows: import types (`AppError`, `Item`)
and call functions through their module (`items.list`, `health.check`). Seeing
`items.list` tells the reader where to find the function; a bare `list` would
not.

## A tour of the forms

This small package uses most of the forms. Its layout and files:

```text
geometry/
├── rt.toml
└── src/
    ├── main.rt
    ├── util.rt
    ├── shapes.rt
    └── shapes/
        ├── round.rt
        └── flat.rt
```

```rt,ignore
// src/util.rt
fn double(n: int) -> int {
    n * 2
}

fn triple(n: int) -> int {
    n * 3
}
```

```rt,ignore
// src/shapes.rt
pub use round.Circle
pub use flat.Rect

enum Kind {
    Round
    Flat
}

fn count() -> int {
    round.sides() + flat.sides()
}
```

```rt,ignore
// src/shapes/round.rt
use super.Kind

struct Circle {
    radius: float
}

fn kind() -> Kind {
    Kind.Round
}

fn describe() -> str {
    "round shapes"
}

fn sides() -> int {
    0
}
```

```rt,ignore
// src/shapes/flat.rt
use crate.util.double

struct Rect {
    w: float
    h: float
}

fn describe() -> str {
    "flat shapes"
}

fn sides() -> int {
    double(2)
}
```

```rt,ignore
// src/main.rt
use shapes.{Circle, Rect as Box}
use util.*

fn main() {
    let c = Circle(radius: 2.0)
    let b = Box(w: 2.0, h: 3.0)
    print(c.radius, b.w * b.h)
    print(shapes.round.describe(), shapes.flat.describe())
    print(shapes.count(), shapes.round.kind())
    print(double(4), util.triple(2), crate.util.double(1))
}
```

```text
2 6
round shapes flat shapes
4 Round
8 6 2
```

Follow the paths one by one:

- `round.sides()` in `shapes.rt` starts at a child module, `round`.
- `use super.Kind` in `round.rt` reaches up to the parent, `shapes`, which
  defines `Kind`. `use crate.util.double` in `flat.rt` starts at the root.
- `pub use round.Circle` makes `Circle` part of the module `shapes`, so `main.rt`
  can write `shapes.Circle` and never needs to know that it lives in
  `shapes/round.rt`. Re-exporting lets you reorganize files without breaking
  the code that uses them.
- `describe` and `sides` exist twice, in `round` and in `flat`. Every module is
  its own namespace, and calls like `shapes.round.describe()` say which one.
- `use util.*` brings `double` and `triple` in, and `Rect as Box` renames an
  item that would clash with a name you already have.

`rt` turns every path into a full Rust path. In the generated `main.rs`,
`shapes.round.describe()` is `crate::shapes::round::describe()`:

```rust
use crate::shapes::{Circle, Rect as Box};
use crate::util::*;
// round.rs
use super::Kind;
// flat.rs
use crate::util::double;
```

## Enum variants and use

The shortcut from [Defining an Enum](ch06-01-defining-an-enum.md), writing `Red`
for `Color.Red`, looks at the enums the file can see: those defined in it, and
those it imports with `use`. In the inventory service, `src/error.rt` defines
`AppError` and matches its variants by their short names:

```rt,ignore
        let status = match self {
            NotFound(_) => StatusCode.NOT_FOUND
            Invalid(_) => StatusCode.BAD_REQUEST
            Internal(_) => StatusCode.INTERNAL_SERVER_ERROR
        }
```

while `src/routes/items.rt` imports the enum with `use error.AppError` and
writes the full name where it builds a variant:

```rt,ignore
    if input.name.trim().is_empty() {
        return Err(AppError.Invalid("name must not be empty"))
    }
```

Only the enums a file can see count. If `main.rt` imports `Color` but not
`Light`, then `Red` means `Color.Red` there, even though another module has a
`Light.Red`. If a file can see two enums with a variant `Red`, `rt` stops and
asks you to write `Color.Red`:

```text
error: `Red` is a variant of several enums (Color, Light); write which one, e.g. `Color.Red`
```

If the file imports neither, and several enums in the package have a `Red`, `rt`
asks you to import the one you mean:

```text
error: `Red` is a variant of several enums (Light, Color); import the one you mean or write e.g. `Light.Red`
```
