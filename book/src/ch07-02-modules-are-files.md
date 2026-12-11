# Modules Are Files

Rust asks you to declare every module with a line like `mod routes;` and then
find or create a file with a matching name. Forget the line and the file is
silently left out of the build; rename the file and the line breaks. RT removes
that paperwork. **A file is a module, named after the file, and a folder nests
modules inside it.** There is no `mod` keyword to write.

## From files to modules

Here is the inventory service from the [previous section](ch07-01-packages-and-crates.md)
again, with the module each file defines:

| File | Module |
|---|---|
| `src/lib.rt` | the root of the library: the modules below belong to it |
| `src/main.rt` | the root of the program |
| `src/config.rt` | `config` |
| `src/error.rt` | `error` |
| `src/models.rt` | `models` |
| `src/routes.rt` | `routes` |
| `src/routes/health.rt` | `routes.health` |
| `src/routes/items.rt` | `routes.items` |
| `src/state.rt` | `state` |
| `src/store.rt` | `store` |
| `src/worker.rt` | `worker` |

Inside a file you write functions, structs, enums and constants as usual. To
use an item from another module, import it by path. This is the whole of
`src/state.rt`:

```rt,ignore
use std.time.Instant
use store.ItemStore

// Shared by every request handler. Cheap to copy: the store lives behind Arcs.
struct AppState {
    store: ItemStore
    started: Instant

    fn new() -> AppState {
        AppState(store: ItemStore.new(), started: Instant.now())
    }
}
```

`use store.ItemStore` means "from the module `store`, which is the file
`src/store.rt`, take `ItemStore`". Nothing in `state.rt` says "I am the module
`state`"; the file's name and place say so. The first line imports from the
standard library, the second from this package.

## Folders: modules with children

When a module has submodules, put them in a folder named like the module.
`src/routes.rt` is the module `routes`, and the folder `src/routes/` holds its
children, `health` and `items`. The parent file is a module like any other, and
it can use its children by name:

```rt,ignore
use axum.Router
use axum.routing.get
use tower_http.trace.TraceLayer
use state.AppState

// The whole HTTP API. Handlers live in routes/health.rt and routes/items.rt.
fn router(state: AppState) -> Router {
    Router.new()
        .route("/health", get(health.check))
        .route("/items", get(items.list).post(items.create))
        .route("/items/{{id}}", get(items.fetch).patch(items.update).delete(items.remove))
        .layer(TraceLayer.new_for_http())
        .with_state(state)
}
```

That is all of `src/routes.rt`. `health.check` is the function `check` in the
child module `health`, which is the whole of `src/routes/health.rt`:

```rt,ignore
use axum.Json
use axum.extract.State
use serde_json.{json, Value}
use state.AppState

async fn check(State(state): State<AppState>) -> Json<Value> {
    Json(json!({"status": "ok", "uptime_secs": state.started.elapsed().as_secs()}))
}
```

There is no `use health` in `routes.rt`: inside a module, its children are
available by name. The same goes for `items.list`, the function `list` in
`src/routes/items.rt`. A reader of `router` sees at once which file holds each
handler. (In the route strings, `{{id}}` is how RT writes a literal `{id}`,
which axum reads as a path parameter; see [Strings](ch08-02-strings.md).)

A folder can also stand alone. If a package has `src/net/http.rt` and no
`src/net.rt`, RT creates an empty module `net` that holds `http`, and
`use net.http` works. Add a `net.rt` only when `net` has code of its own.

## What rt writes for you

The `mod` lines that Rust needs are generated into the `.rt/` folder. This is
the top of the Rust for `src/lib.rt`, which lists the library's modules, and for
`src/routes.rt`, which lists its two children and turns the RT paths into Rust
paths (see them with `rt emit src/routes.rt`):

```rust
// lib.rs
pub mod config;
pub mod error;
pub mod models;
pub mod routes;
pub mod state;
pub mod store;
pub mod worker;

// routes.rs
pub mod health;
pub mod items;
use axum::Router;
use axum::routing::get;
use tower_http::trace::TraceLayer;
use crate::state::AppState;
pub fn router(state: AppState) -> Router {
    Router::new().route("/health", get(health::check)).route("/items", get(items::list).post(items::create)) // ...
}
```

Add a file and its module appears; delete a file and it disappears. The module
tree can never disagree with the folder tree, because it is generated from it.

## Organizing a package

Start with everything in `main.rt`. Move code into a module when a file starts
to hold two separate ideas, or when you want some of its functions to stay
private ([Privacy](ch07-04-privacy.md)). Moving is mechanical: create
`src/bank.rt`, move the items into it, and add `use bank.Account` to the files
that need them. There is no other list to update.

Name files like the module you want, in lowercase with underscores
(`order_items.rt` is the module `order_items`), and name them for what they
contain: `models`, `routes`, `config`, `error`. This is how `inventory` is cut,
and it is a good default for services: one module for the data types, one for
the HTTP layer, one for configuration, one for errors, one for storage.
