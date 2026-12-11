# Microservices with Workspaces

Several services in one repository usually share something: the shape of a
request, an error type, a way to format ids. A *workspace* lets them share it as
ordinary code, build together and keep one set of dependency versions.

This page uses two projects from the repository: `examples/shop`, a workspace
with a shared library and two programs, and `examples/inventory`, the axum
service built in [Building a Production Service](production.md).
[Workspaces](ch14-03-workspaces.md) introduces the idea.

## Layout

```text
shop/
├── rt.toml                  the workspace: lists the members
├── rt.lock                  one lockfile for all of them
├── libs/
│   └── common/
│       ├── rt.toml
│       └── src/
│           ├── lib.rt       shared types
│           └── ids.rt       module common.ids
└── services/
    ├── users/
    │   ├── rt.toml
    │   └── src/main.rt
    └── orders/
        ├── rt.toml
        └── src/main.rt
```

The root `rt.toml` has no `[package]`, only the member list:

```toml
[workspace]
members = ["libs/common", "services/users", "services/orders"]
resolver = "3"
```

Each member is a normal RT package. A service depends on the library by path:

```toml
[package]
name = "users"
version = "0.1.0"
edition = "2024"

[dependencies]
anyhow = "1.0"
common = { path = "../../libs/common" }
```

## The shared library

`libs/common/src/lib.rt` holds what both services need:

```rt,test
struct Money {
    cents: int

    fn dollars(self) -> float {
        self.cents as float / 100.0
    }
}

fn format_money(m: Money) -> str {
    "${m.dollars():.2}"
}

test "money formats with two decimals" {
    assert_eq(format_money(Money(cents: 1999)), "$19.99")
}
```

A second file, `ids.rt`, becomes the module `common.ids`:

```rt,ignore
fn next_id(prefix: str, n: int) -> str {
    "{prefix}-{n:04}"
}
```

## A service

A service imports the library by its crate name, with the same `use` as for any
dependency. `services/orders/src/main.rt`:

```rt,ignore
use common.{Money, format_money}
use common.ids.next_id

struct Order {
    id: str
    items: list[str]
    total: Money
}

fn main() -> ! {
    var orders = []
    for n in 1..=3 {
        orders.push(Order(id: next_id("ord", n), items: ["book", "pen"], total: Money(cents: n * 999)))
    }
    for o in orders {
        print("[orders] {o.id}: {o.items.join(", ")} = {format_money(o.total)}")
    }
}
```

```text
[orders] ord-0001: book, pen = $9.99
[orders] ord-0002: book, pen = $19.98
[orders] ord-0003: book, pen = $29.97
```

Items in the library are public unless marked `private`, and RT's struct
construction works across packages, including defaults.

## Building, testing and running

Where you run `rt` decides what it works on:

| Where | Command | Effect |
|---|---|---|
| `shop/` | `rt check`, `rt build`, `rt test` | every package |
| `shop/` | `rt run -p users` | run one service |
| `shop/` | `rt test -p common money` | tests of one package, filtered by name |
| `shop/services/orders/` | `rt run`, `rt test` | that package only |
| `shop/services/orders/` | `rt add serde --features derive` | add a dependency to that package |

`rt add` and `rt remove` must run inside the package's folder. Plain `rt run` at
the root fails when there are several programs, and lists them:

```text
error: several programs found: orders (0.1.0), users (0.1.0)
       pick one with --bin <name> or -p <package>
```

All members share one build cache in `shop/.rt/target` and one `rt.lock`, so a
dependency used by five services is compiled once and has one version.

Services are separate processes. To run several at once, start each in its own
terminal (or tmux pane), and give each its own port, for example from an
environment variable as `inventory` does with `PORT`:

```sh
PORT=3001 rt run -p users
PORT=3002 rt run -p orders
```

(The two `shop` programs print and exit; the commands matter once they serve.)

## Structuring a real service

`inventory` is laid out the way a service in a workspace should be:

```text
services/inventory/
├── rt.toml
├── src/
│   ├── lib.rt          the service as a library
│   ├── main.rt         reads config, starts the server
│   ├── config.rt       settings from environment variables
│   ├── error.rt        one error type, mapped to HTTP statuses
│   ├── models.rt       request and response types
│   ├── store.rt        data access
│   ├── state.rt        what every handler shares
│   ├── routes.rt       the router
│   ├── routes/         handlers
│   └── worker.rt       background jobs
└── tests/
    └── api.rt          requests sent straight into the router
```

The split between `lib.rt` and `main.rt` is what makes it testable: the tests
build the router and send requests to it, with no port and no network.
The [production chapter](production.md) walks through every file.

## What belongs in the shared library

Put in `libs/` what two services must agree on: message and model types, error
codes, id formats, authentication checks, logging setup. Keep each service's
storage and business rules in the service. A service that reads another's
tables, or a "common" library that changes with every feature, ties the
services together again.

Services that call each other do so over the network, as in any language: add
an HTTP client (`rt add reqwest --features json`) and share the request and
response structs, with `@derive(Serialize, Deserialize)`, through the library.
A change to a shared struct is then checked against every service by one
`rt check`. Services that are deployed separately still run old and new
versions side by side, so give new fields a default.

## Releasing

Build one service at a time:

```sh
rt build --release -p inventory     # .rt/target/release/inventory
```

Each service gets its own Dockerfile, built with the workspace root as the
context so that `libs/` is visible. The
[two-stage Dockerfile](production.md#ship-it-in-a-container) works with
`rt build --release -p <name>` as its build command. In CI, `rt test` at the
root covers every package.

## Summary

A workspace is a root `rt.toml` listing member packages. Members share code
through path dependencies, and share one lockfile and build cache. Work on one
with `-p` or from its folder, and ship each service as its own binary.
