# Privacy

Modules do more than organize code: they decide what code outside of them may
use. A module can offer a few functions and types and keep the rest, the
helpers and the details that may change, to itself. Then you can rewrite the
inside without breaking anyone, and a reader of the module knows which parts
matter.

## Public by default, private on request

Rust makes every item private unless you write `pub`. Application code tends to
share most of what it defines, so RT turns this around: **items, fields and
methods are public, and you write `private` in front of the few that should
stay inside.** In the generated Rust, everything gets `pub` except what you
marked.

Here is `src/config.rt` of the inventory service, the whole file. `Config` and
its `from_env` function are public, and `env_or`, a helper that only this file
needs, is not:

```rt,ignore
use std.time.Duration

// Settings come from environment variables, with defaults for local development.
struct Config {
    port: u16
    report_every: Duration
    low_stock_below: int

    fn from_env() -> Config! {
        let port = env_or("PORT", "3000").parse()?
        let secs: u64 = env_or("REPORT_SECS", "30").parse()?
        let below = env_or("LOW_STOCK_BELOW", "5").parse()?
        Config(port: port, report_every: Duration.from_secs(secs), low_stock_below: below)
    }
}

private fn env_or(key: str, default: str) -> str {
    std.env.var(key).unwrap_or(default)
}
```

`private` can go in front of functions, structs, enums, constants, struct
fields and methods. The variants of an enum are as visible as the enum itself.

## Who can see a private item

A private item belongs to the module that defines it. That module can use it,
and so can the modules inside it, its children. Nobody else can:

| Code in... | Can use a private item of module `M` |
|---|---|
| `M` itself | yes |
| a child of `M` | yes |
| the parent of `M` | no |
| a sibling of `M` | no |
| another package or crate | no |

A private item that nothing in its module uses is reported as unused, which
is how you find dead helpers. Public items are not reported, because other
code might use them.

Take the `geometry` package from [Paths and use](ch07-03-paths-and-use.md) and
add a private function to the end of `src/shapes.rt`:

```rt,ignore
// src/shapes.rt
private fn hidden() -> int {
    7
}
```

The child module `shapes.round` may use it, through `super`:

```rt,ignore
// src/shapes/round.rt
use super.hidden

fn describe() -> str {
    "round shapes {hidden()}"
}
```

Calling `shapes.round.describe()` from `main` now gives `round shapes 7`. But
`main.rt` is not inside `shapes`, so it cannot import the helper:

```rt,ignore
// src/main.rt
use shapes.hidden

fn main() {
    print(hidden())
}
```

```text
error[E0603]: function `hidden` is private
  --> src/main.rt:1
  |
1 | use shapes.hidden
  | ^ private function
  = note: the function `hidden` is defined here (src/shapes.rt:13)
```

The rule works in the other direction, too: a parent cannot reach into a
child's private items. If `round.rt` had a `private fn helper()`, then
`round.helper()` in `shapes.rt` and `super.round.helper()` in `flat.rt` would
both give the same `E0603` error. A module's privates are for that module and
its descendants only.

## Private fields and methods

On a struct, `private` hides a field or a method. [Defining and Instantiating
Structs](ch05-01-defining-structs.md#private-fields) showed fields; methods
work the same way. Other modules call the public methods, which keep the rules
of the type, and cannot touch the private parts directly. In `src/bank.rt`:

```rt,ignore
struct Account {
    owner: str
    private balance: float = 0.0

    fn new(owner: str) -> Account {
        Account(owner: owner)
    }

    fn deposit(mut self, amount: float) {
        if amount > 0.0 {
            self.balance += amount
        }
    }

    private fn audit(self) -> bool {
        self.balance >= 0.0
    }

    fn is_healthy(self) -> bool {
        self.audit()
    }
}
```

`is_healthy` is public and calls the private `audit`. Another module that
tries `audit` itself is stopped:

```rt,ignore
// src/main.rt
use bank.Account

fn main() {
    var acc = Account.new("Ana")
    acc.deposit(25.0)
    print(acc.is_healthy())
    print(acc.audit())
}
```

```text
error[E0624]: method `audit` is private
  --> src/main.rt:7
  |
7 |     print(acc.audit())
  |     ^ private method
  = note: private method defined here (src/bank.rt:15)
```

Reading `acc.balance` or assigning to it fails the same way, with `E0616`. The
module that owns a struct decides how it can be created and changed, which is
why such a module usually offers a function like `Account.new`.

## Tests see private items

A `test` block is placed inside the module it is written in, so it counts as a
child and may call that module's private functions. That makes it easy to test
a helper directly:

```rt,test
private fn clamp(n: int) -> int {
    if n < 0 { 0 } else { n }
}

fn fee(n: int) -> int {
    clamp(n) * 2
}

test "fee never goes negative" {
    assert_eq(clamp(-5), 0)
    assert_eq(fee(3), 6)
}
```

Integration tests in `tests/` are a different crate, so they see only what is
public, exactly like a user of your library would.

## The surface of a library

Everything in a library that is not `private` can be used by its tests, by
other binaries in the package and by packages that depend on it, under the
package's name: `use inventory.routes.router`. To offer a tidier surface, keep
the inner modules private where you can, and re-export the few items you want
people to use with `pub use` in `src/lib.rt`:

```rt,ignore
// src/lib.rt
pub use routes.router
pub use state.AppState
```

Code outside the library can then write `use inventory.router`. If you later
move `router` to another module, only the `pub use` line changes. (The real
`inventory` does not do this; its tests import from the modules directly.)

## Summary

- A package holds crates: `src/main.rt` is a program, `src/lib.rt` a library,
  `src/bin/*.rt` more programs, and `tests/*.rt` integration tests. `rt.toml`
  lists the dependencies, and workspaces group several packages.
- Every `.rt` file is a module, and folders nest. There are no `mod`
  declarations; `rt` generates them. A module's children are available by name
  inside it (`items.list`).
- `use a.b.C` imports an item. Groups (`{C, D}`), globs (`*`), aliases (`as`)
  and re-exports (`pub use`) work like in Rust. `crate` starts at the root and
  `super` at the parent. Dots and `::` both write paths.
- Everything is public unless marked `private`. A private item is visible in
  its module and the modules inside it, never in the parent, a sibling or
  another crate.

Next, the standard library's most used types: lists, text, maps and sets, in
[Common Collections](ch08-00-collections.md).
