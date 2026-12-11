# Building a Production Service

In this chapter you build `inventory`, a JSON HTTP service that tracks items in
stock, and you give it everything a service needs before it meets real
traffic: configuration from the environment, typed errors that become proper
HTTP responses, shared state, a background job, structured logs, graceful
shutdown, integration tests, a release binary, a container image and CI.

The finished project is in
[`examples/inventory`](https://github.com/Shivam909058/easy-rust/tree/main/examples/inventory).
Every file is shown here in full, in the order you would write it, followed by
notes on what it does and why. Every command and output in this chapter comes
from a real run.

## What you are building

The API has six endpoints:

| Method and path | Does | Success |
|---|---|---|
| `GET /health` | Reports that the service is up, and for how long | `200` |
| `GET /items?limit=20&offset=0` | Lists items, ordered by id, one page at a time | `200` |
| `POST /items` | Creates an item from a JSON body | `201` |
| `GET /items/{id}` | Reads one item | `200` |
| `PATCH /items/{id}` | Changes only the fields you send | `200` |
| `DELETE /items/{id}` | Deletes an item | `204` |

A request flows through a few small pieces, and a background worker runs next
to them:

<!-- diagram: architecture -->
```text
 client                              inventory (one process)
 ──────                              ─────────────────────────────────────────────
 HTTP request ──▶ TraceLayer ──▶ Router ──────▶ handler ───────▶ ItemStore
                  logs requests  routes.rt      routes/items.rt   store.rt
                                                routes/health.rt  Arc<RwLock<map>>
                                                     │                  ▲
 JSON + status ◀─────────────── AppError ◀───────────┘ on failure       │ low_stock()
                                error.rt                                │
                                                            worker.rt ──┘ every REPORT_SECS

 PORT, REPORT_SECS,     ──▶ config.rt ──▶ main.rt: logging, AppState (shared by the
 LOW_STOCK_BELOW, RUST_LOG                router and the worker), spawn the worker,
                                          serve, stop gracefully on Ctrl+C
```

Each box is one file:

| File | Job |
|---|---|
| `src/config.rt` | Reads settings from environment variables |
| `src/error.rt` | `AppError`: every way a request can fail, and the HTTP status it becomes |
| `src/models.rt` | `Item` and the shapes of request bodies and query strings |
| `src/store.rt` | `ItemStore`: thread-safe storage behind a small API |
| `src/state.rt` | `AppState`: what every handler can reach |
| `src/routes/health.rt`, `src/routes/items.rt` | The handlers |
| `src/routes.rt` | The router: which URL goes to which handler |
| `src/worker.rt` | A background job that reports low stock |
| `src/lib.rt` | Makes the service a library, so tests can call it |
| `src/main.rt` | Starts everything and shuts it down cleanly |
| `tests/api.rt` | HTTP tests that call the router without a network |

## Create the project

Start from the web template. It gives you a JSON API with axum, tokio and
serde that already runs:

```console
$ rt new inventory --web
Created RT project `inventory`

    cd inventory
    rt run

$ cd inventory
```

Then add the crates a production service needs. `rt add` takes the same
options as `cargo add`; each command picks the newest compatible version,
writes it to `rt.toml` and updates `rt.lock`:

```console
$ rt add thiserror
$ rt add tracing
$ rt add tracing-subscriber --features env-filter
$ rt add tower-http --features trace
$ rt add --dev http-body-util
$ rt add --dev tower --features util
```

`thiserror` derives error types, `tracing` and `tracing-subscriber` give you
structured logs, and `tower-http` logs every request. The two `--dev` crates
are only used by the tests. The example's manifest pins exact versions:

<!-- file: rt.toml -->
```toml
[package]
name = "inventory"
version = "0.1.0"
edition = "2024"

[dependencies]
anyhow = "1.0.105"
axum = "0.8.9"
serde = { version = "1.0.230", features = ["derive"] }
serde_json = "1.0.157"
thiserror = "2.0.21"
tokio = { version = "1.54.1", features = ["full"] }
tower-http = { version = "0.7.1", features = ["trace"] }
tracing = "0.1.44"
tracing-subscriber = { version = "0.3.23", features = ["env-filter"] }

[dev-dependencies]
http-body-util = "0.1.5"
tower = { version = "0.5.3", features = ["util"] }
```

Commit `rt.toml` and `rt.lock`. The hidden `.rt/` folder, where `rt` writes the
generated Rust and the build output, is already listed in `.gitignore`.

The service is configured with environment variables. Commit an example file
with every variable and a safe default, and keep real values out of git:

<!-- file: .env.example -->
```text
PORT=3000
REPORT_SECS=30
LOW_STOCK_BELOW=5
RUST_LOG=info
```

The finished project looks like this:

```text
inventory/
├── rt.toml
├── rt.lock
├── .env.example
├── src/
│   ├── lib.rt            the service, as a library
│   ├── main.rt           the program that starts it
│   ├── config.rt
│   ├── error.rt
│   ├── models.rt
│   ├── store.rt
│   ├── state.rt
│   ├── routes.rt
│   ├── routes/
│   │   ├── health.rt
│   │   └── items.rt
│   └── worker.rt
└── tests/
    └── api.rt
```

### A library and a program: `src/lib.rt`

Replace the template's `src/main.rt` (you rewrite it at the end) and create
`src/lib.rt`:

<!-- file: src/lib.rt -->
```rt,ignore
// The inventory service as a library: `main.rt` starts it, `tests/` call it directly.
// Every file in src/ is a module of this library; nothing needs to be declared.
```

- A file with only comments is enough. Because `src/lib.rt` exists, every other
  file in `src/` becomes a module of the library `inventory`, and `rt`
  generates the `pub mod` lines.
- `src/main.rt` stays a small program that uses the library, and
  `tests/api.rt` uses the same library. That is what lets the tests call the
  real router without starting a server.

## The files, in build order

Each file below only uses files that come before it, so you can write them in
this order and run `rt check` after each one.

### Configuration: `src/config.rt`

<!-- file: src/config.rt -->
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

- `fn from_env() -> Config!` has no `self`, so it is called on the type:
  `Config.from_env()`. `Config!` means "a `Config`, or an error"; you return
  the plain value and RT wraps it as a success.
- `.parse()?` converts text into the field's type and passes any error up. The
  type comes from where the value goes: `port` is a `u16` because the field
  is, `secs` is a `u64` because it says so.
- A missing variable falls back to its default, but a wrong one stops the
  service at startup with a clear error, before it accepts any traffic. You
  see that error later in this chapter.
- `private fn env_or` is only visible inside this file. Everything else is
  public by default.

### Errors that become HTTP responses: `src/error.rt`

<!-- file: src/error.rt -->
```rt,ignore
use axum.Json
use axum.http.StatusCode
use axum.response.{IntoResponse, Response}
use serde_json.json

// Every way a request can fail, and the HTTP status it becomes.
@derive(thiserror.Error)
enum AppError {
    @error("item {0} not found")
    NotFound(int)
    @error("invalid input: {0}")
    Invalid(str)
    @error(transparent)
    Internal(anyhow.Error)
}

impl From<anyhow.Error> for AppError {
    fn from(e: anyhow.Error) -> AppError {
        Internal(e)
    }
}

impl IntoResponse for AppError {
    fn into_response(own self) -> Response {
        let status = match self {
            NotFound(_) => StatusCode.NOT_FOUND
            Invalid(_) => StatusCode.BAD_REQUEST
            Internal(_) => StatusCode.INTERNAL_SERVER_ERROR
        }
        if status.is_server_error() {
            tracing.error!(error = %self, "request failed")
        }
        (status, Json(json!({"error": self.to_string()}))).into_response()
    }
}
```

- `AppError` lists every way a request can fail. `@derive(thiserror.Error)`
  writes the `Display` and `std::error::Error` code for it; each `@error(...)`
  is the message. Inside attributes the text is Rust, so `{0}` means "the
  first field", not RT interpolation.
- `impl From<anyhow.Error> for AppError` lets a handler use `?` on any
  `anyhow` error: it becomes `Internal` and a `500`.
- `impl IntoResponse` is the one place that decides what a failure looks like
  on the wire: a status code and a JSON body `{"error": "..."}`. axum calls it
  whenever a handler returns `Err(AppError...)`.
- `own self` takes the error by value, as axum's trait requires. The `match`
  has no bindings (`NotFound(_)`), so RT reads `self` in place instead of
  copying it.
- Only server errors are logged as errors. A `404` is the client's problem,
  not yours, and should not page anyone.

### The data model: `src/models.rt`

<!-- file: src/models.rt -->
```rt,ignore
use serde.{Serialize, Deserialize}

@derive(Serialize, Deserialize)
struct Item {
    id: int
    name: str
    stock: int
    price_cents: int
}

// Body of POST /items. Fields with a default may be left out of the JSON.
@derive(Deserialize)
struct NewItem {
    name: str
    stock: int = 0
    price_cents: int = 0
}

// Body of PATCH /items/{id}: only the fields you send are changed.
@derive(Deserialize)
struct ItemPatch {
    name: str?
    stock: int?
    price_cents: int?
}

// Query string of GET /items?limit=..&offset=..
@derive(Deserialize)
struct Page {
    limit: int = 20
    offset: int = 0
}
```

- `@derive(Serialize, Deserialize)` comes from serde. RT adds `Debug`,
  `Clone` and `PartialEq` on its own, so the derives you write are only the
  extra ones.
- In a struct that derives `Deserialize`, a field with `= default` may be
  left out of the JSON. `POST /items` with only a name gets `stock: 0` and
  `price_cents: 0`.
- `T?` fields are optional and default to `None`. That is exactly what a
  `PATCH` body needs: send `{"stock": 7}` and only `stock` changes.
- `Page` is filled from the query string the same way, so `GET /items`
  without parameters means `limit=20&offset=0`.
- Money is kept as whole cents in an `int`, never as a `float`.

### The store: `src/store.rt`

<!-- file: src/store.rt -->
```rt,ignore
use std.sync.{Arc, RwLock}
use std.sync.atomic.{AtomicI64, Ordering}
use models.{Item, NewItem, ItemPatch}

// Thread-safe in-memory storage. A database-backed store (sqlx) would keep the
// same methods, so handlers don't change.
struct ItemStore {
    items: Arc<RwLock<map[int, Item]>>
    next_id: Arc<AtomicI64>

    fn new() -> ItemStore {
        ItemStore(items: Arc.new(RwLock.new({})), next_id: Arc.new(AtomicI64.new(1)))
    }

    async fn insert(self, input: NewItem) -> Item {
        let id = self.next_id.fetch_add(1, Ordering.SeqCst)
        let item = Item(id: id, name: input.name, stock: input.stock, price_cents: input.price_cents)
        self.items.write().unwrap().insert(id, item)
        item
    }

    async fn get(self, id: int) -> Item? {
        self.items.read().unwrap().get(&id).cloned()
    }

    async fn list(self, limit: int, offset: int) -> list[Item] {
        var all: list[Item] = self.items.read().unwrap().values().cloned().collect()
        all.sort_by_key(|i| i.id)
        all.into_iter().skip(offset as usize).take(limit as usize).collect()
    }

    async fn update(self, id: int, patch: ItemPatch) -> Item? {
        var items = self.items.write().unwrap()
        let item = items.get_mut(&id)?
        if let Some(name) = patch.name {
            item.name = name
        }
        if let Some(stock) = patch.stock {
            item.stock = stock
        }
        if let Some(price) = patch.price_cents {
            item.price_cents = price
        }
        Some(item.clone())
    }

    async fn remove(self, id: int) -> bool {
        self.items.write().unwrap().remove(&id).is_some()
    }

    async fn low_stock(self, below: int) -> list[Item] {
        self.items.read().unwrap().values().filter(|i| i.stock < below).cloned().collect()
    }
}
```

- The items live in a `map[int, Item]` behind a `RwLock`: many requests can
  read at once, one can write. `Arc` lets every copy of the store point at the
  same map, and `AtomicI64` hands out ids without taking the lock.
- The methods are `async fn` even though they don't wait on anything yet.
  When you replace the map with a database (sqlx, for example), the methods
  keep their signatures and no handler changes.
- Each lock is taken and released inside one synchronous step. Nothing is
  awaited while a lock is held, which matters (see
  [what to watch in production](#what-to-watch-in-production)).
- `self.items.write().unwrap()` panics if another thread panicked while
  holding the lock. That is the usual choice for an in-memory store: the data
  may be half-written, and failing loudly is safer than serving it.
- `update` returns `Item?`. Inside it, `items.get_mut(&id)?` stops early with
  `None` when the item does not exist; the handler turns that into a `404`.

### Shared state: `src/state.rt`

<!-- file: src/state.rt -->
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

- axum gives every handler its own copy of the state, so the state must be
  cheap to copy. `AppState` holds the store (two `Arc`s) and a start time.
  Copying it copies two pointers, never the items.
- RT derives `Clone` for `AppState` and `ItemStore` because all their fields
  can be cloned. It leaves out `PartialEq`, because a `RwLock` cannot be
  compared.

### Handlers: `src/routes/health.rt` and `src/routes/items.rt`

A handler is an `async fn` whose parameters say what it needs from the request
(axum calls them extractors) and whose return type says what it sends back.

<!-- file: src/routes/health.rt -->
```rt,ignore
use axum.Json
use axum.extract.State
use serde_json.{json, Value}
use state.AppState

async fn check(State(state): State<AppState>) -> Json<Value> {
    Json(json!({"status": "ok", "uptime_secs": state.started.elapsed().as_secs()}))
}
```

- `State(state): State<AppState>` destructures the extractor right in the
  parameter list.
- `json!` is a Rust macro, so its contents are Rust. It is the quickest way to
  return a small JSON object without declaring a struct.

<!-- file: src/routes/items.rt -->
```rt,ignore
use axum.Json
use axum.extract.{Path, Query, State}
use axum.http.StatusCode
use error.AppError
use models.{Item, NewItem, ItemPatch, Page}
use state.AppState

async fn list(State(state): State<AppState>, Query(page): Query<Page>) -> Json<list[Item]> {
    Json(state.store.list(page.limit.min(100), page.offset).await)
}

async fn fetch(State(state): State<AppState>, Path(id): Path<int>) -> Result<Json<Item>, AppError> {
    let item = state.store.get(id).await.ok_or(AppError.NotFound(id))?
    Json(item)
}

async fn create(State(state): State<AppState>, Json(input): Json<NewItem>) -> Result<(StatusCode, Json<Item>), AppError> {
    if input.name.trim().is_empty() {
        return Err(AppError.Invalid("name must not be empty"))
    }
    if input.price_cents < 0 or input.stock < 0 {
        return Err(AppError.Invalid("price and stock can't be negative"))
    }
    let item = state.store.insert(input).await
    tracing.info!(id = item.id, name = %item.name, "item created")
    (StatusCode.CREATED, Json(item))
}

async fn update(State(state): State<AppState>, Path(id): Path<int>, Json(patch): Json<ItemPatch>) -> Result<Json<Item>, AppError> {
    let item = state.store.update(id, patch).await.ok_or(AppError.NotFound(id))?
    Json(item)
}

async fn remove(State(state): State<AppState>, Path(id): Path<int>) -> Result<StatusCode, AppError> {
    if state.store.remove(id).await {
        StatusCode.NO_CONTENT
    } else {
        Err(AppError.NotFound(id))
    }
}
```

- Handlers that can fail return `Result<T, AppError>`. As with `T!`, you
  return the plain value (`Json(item)`) and RT wraps it in `Ok`. A failure is
  written out: `Err(AppError.Invalid("..."))`.
- `.ok_or(AppError.NotFound(id))?` turns "no such item" into the error and
  returns it. axum then calls `AppError.into_response()`.
- `create` answers `201 Created` by returning a `(StatusCode, Json<Item>)`
  pair. `remove` returns only a status, `204 No Content`.
- Validation happens before anything is stored. Messages are written for the
  client: they say what is wrong with the input.
- `page.limit.min(100)` caps the page size, so one request cannot ask for the
  whole table.
- `tracing.info!(id = item.id, name = %item.name, "item created")` logs
  structured fields: `%` formats with `Display`, `?` with `Debug`.

### The router: `src/routes.rt`

<!-- file: src/routes.rt -->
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

- `health.check` and `items.list` are functions in the child modules
  `routes/health.rt` and `routes/items.rt`. Nothing needs importing: a
  file's child modules are reachable by name.
- axum writes path parameters as `{id}`. In an RT string `{...}` is
  interpolation, so the route uses `{{id}}`, which is a literal `{id}`.
- `.layer(TraceLayer.new_for_http())` wraps every route: each request gets a
  log span with its method, URI, status and latency.
- `router` takes the state as a parameter instead of creating it. `main` passes
  the real one, and each test builds a fresh one.

### The background worker: `src/worker.rt`

<!-- file: src/worker.rt -->
```rt,ignore
use std.time.Duration
use state.AppState

// Background job: every `every`, log the items that are running low.
async fn low_stock_reporter(state: AppState, every: Duration, below: int) {
    var tick = tokio.time.interval(every)
    loop {
        tick.tick().await
        let low = state.store.low_stock(below).await
        if not low.is_empty() {
            let names: list[str] = low.iter().map(|i| i.name).collect()
            tracing.warn!(count = low.len(), items = ?names, "low stock")
        }
    }
}
```

- The worker is an ordinary `async fn` with an endless loop. `main` starts it
  with `tokio.spawn`, so it runs next to the request handlers on the same
  runtime.
- `tokio.time.interval` ticks at a steady rate, and its first tick fires right
  away.
- It reads the store through the same API the handlers use, and it holds its
  own copy of `AppState`, so there is no shared mutable state to coordinate.
- `.map(|i| i.name)` collects names: RT copies the field out of each item for
  you (`i.name.clone()` in the generated Rust).

### Startup, logging and graceful shutdown: `src/main.rt`

<!-- file: src/main.rt -->
```rt,ignore
use config.Config
use routes.router
use state.AppState
use worker.low_stock_reporter
use tracing_subscriber.EnvFilter

async fn main() -> ! {
    tracing_subscriber.fmt().with_env_filter(EnvFilter.from_default_env().add_directive("info".parse()?)).init()
    let cfg = Config.from_env()?
    let state = AppState.new()
    tokio.spawn(low_stock_reporter(state, cfg.report_every, cfg.low_stock_below))
    let listener = tokio.net.TcpListener.bind("0.0.0.0:{cfg.port}").await?
    tracing.info!("listening on http://{}", listener.local_addr()?)
    axum.serve(listener, router(state)).with_graceful_shutdown(shutdown_signal()).await?
}

// Stops accepting requests on Ctrl+C and lets in-flight ones finish.
async fn shutdown_signal() {
    tokio.signal.ctrl_c().await.expect("failed to listen for Ctrl+C")
    tracing.info!("shutting down")
}
```

- `async fn main() -> !` starts the tokio runtime (RT adds `#[tokio::main]`)
  and may fail with `?`. If it fails, the program prints the error and exits
  with code 1.
- Logging is set up first, so everything after it can log. `EnvFilter` reads
  `RUST_LOG`; the `info` directive is the level used for everything that
  `RUST_LOG` does not mention.
- `Config.from_env()?` runs before the port is opened: a bad setting means
  the service never starts, rather than starting half-configured.
- `state` is used twice: once for the worker and once for the router. RT
  copies it for the worker and moves it into the router on its last use, and
  you never write `clone()`. The copy is cheap, and both point at the same
  store.
- `with_graceful_shutdown(shutdown_signal())` stops accepting new connections
  when `shutdown_signal` returns, and waits for requests in progress to
  finish. Then `main` returns and the worker stops with the runtime.
- Inside `tracing.info!(...)` the string is a Rust format string, so it uses
  `{}` and arguments rather than RT interpolation.

## Run it

Start the service on port 3099, with the worker checking every 5 seconds so
you can watch it work:

```console
$ PORT=3099 REPORT_SECS=5 rt run
```

From a second terminal, use the API. Headers other than the status line are
left out of the responses below.

```console
$ curl -i localhost:3099/health
HTTP/1.1 200 OK
{"status":"ok","uptime_secs":8}
```

Create three items. The third leaves out `stock`, so it gets the default `0`:

```console
$ curl -i --json '{"name": "bolt", "stock": 3, "price_cents": 25}' localhost:3099/items
HTTP/1.1 201 Created
{"id":1,"name":"bolt","stock":3,"price_cents":25}

$ curl -i --json '{"name": "nut", "stock": 120, "price_cents": 5}' localhost:3099/items
HTTP/1.1 201 Created
{"id":2,"name":"nut","stock":120,"price_cents":5}

$ curl -i --json '{"name": "washer", "price_cents": 2}' localhost:3099/items
HTTP/1.1 201 Created
{"id":3,"name":"washer","stock":0,"price_cents":2}
```

Invalid input is rejected with `400` and a JSON error from `AppError`:

```console
$ curl -i --json '{"name": "  "}' localhost:3099/items
HTTP/1.1 400 Bad Request
{"error":"invalid input: name must not be empty"}

$ curl -i --json '{"name": "gear", "price_cents": -1}' localhost:3099/items
HTTP/1.1 400 Bad Request
{"error":"invalid input: price and stock can't be negative"}
```

A body that does not match `NewItem` at all never reaches the handler. axum's
`Json` extractor rejects it with `422` and a plain-text message (more on this
in [what to watch in production](#what-to-watch-in-production)):

```console
$ curl -i --json '{"stock": 3}' localhost:3099/items
HTTP/1.1 422 Unprocessable Entity
Failed to deserialize the JSON body into the target type: missing field `name` at line 1 column 12
```

List with paging, change one field, delete, and read what is gone:

```console
$ curl -i 'localhost:3099/items?limit=2&offset=1'
HTTP/1.1 200 OK
[{"id":2,"name":"nut","stock":120,"price_cents":5},{"id":3,"name":"washer","stock":0,"price_cents":2}]

$ curl -i -X PATCH --json '{"stock": 40}' localhost:3099/items/1
HTTP/1.1 200 OK
{"id":1,"name":"bolt","stock":40,"price_cents":25}

$ curl -i -X DELETE localhost:3099/items/3
HTTP/1.1 204 No Content

$ curl -i localhost:3099/items/3
HTTP/1.1 404 Not Found
{"error":"item 3 not found"}
```

An id that is not a number is rejected by the `Path` extractor:

```console
$ curl -i localhost:3099/items/abc
HTTP/1.1 400 Bad Request
Invalid URL: Cannot parse `abc` to a `i64`
```

Finally, add an item that is low on stock:

```console
$ curl -i --json '{"name": "hinge", "stock": 2, "price_cents": 150}' localhost:3099/items
HTTP/1.1 201 Created
{"id":4,"name":"hinge","stock":2,"price_cents":150}
```

Back in the first terminal, the log shows each created item, the worker's
warning on its next tick, and the last line after you press Ctrl+C:

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
2026-12-11T10:31:09.178987Z  INFO inventory: listening on http://0.0.0.0:3099
2026-12-11T10:31:18.064661Z  INFO inventory::routes::items: item created id=1 name=bolt
2026-12-11T10:31:18.077487Z  INFO inventory::routes::items: item created id=2 name=nut
2026-12-11T10:31:18.092582Z  INFO inventory::routes::items: item created id=3 name=washer
2026-12-11T10:31:18.225540Z  INFO inventory::routes::items: item created id=4 name=hinge
2026-12-11T10:31:19.181139Z  WARN inventory::worker: low stock count=1 items=["hinge"]
2026-12-11T10:31:19.445552Z  INFO inventory: shutting down
```

## Logging with `RUST_LOG`

The service logs with `tracing`, the standard for async Rust: each line has a
time, a level, the module it came from, a message and named fields
(`id=1 name=bolt`). `RUST_LOG` chooses what you see. The default is `info`;
add a directive to turn on more detail for one crate. `TraceLayer` logs each
request at the `debug` level. Here is the log of one request for a missing
item:

```console
$ PORT=3099 RUST_LOG=tower_http=debug rt run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
2026-12-11T10:15:48.386677Z  INFO inventory: listening on http://0.0.0.0:3099
2026-12-11T10:15:52.646145Z DEBUG request{method=GET uri=/items/7 version=HTTP/1.1}: tower_http::trace::on_request: started processing request
2026-12-11T10:15:52.646299Z DEBUG request{method=GET uri=/items/7 version=HTTP/1.1}: tower_http::trace::on_response: finished processing request latency=0 ms status=404
2026-12-11T10:15:52.646344Z DEBUG request{method=GET uri=/items/7 version=HTTP/1.1}: tower_http::trace::on_eos: end of stream stream_duration=0 ms
2026-12-11T10:15:53.005117Z  INFO inventory: shutting down
```

Two things to know about the setup in `main.rt`:

- `add_directive("info".parse()?)` is added after `RUST_LOG` is read, so it
  wins for everything `RUST_LOG` does not name explicitly. `RUST_LOG=warn`
  does not hide the `info` lines. If you want `RUST_LOG` to have the last word,
  fall back to `info` only when it is unset:

  ```rt,ignore
  let filter = EnvFilter.try_from_default_env().unwrap_or_else(|_| EnvFilter.new("info"))
  tracing_subscriber.fmt().with_env_filter(filter).init()
  ```

- Log collectors read JSON more reliably than text. Enable the `json` feature
  (`rt add tracing-subscriber --features env-filter,json`) and call `.json()`
  on the builder: `tracing_subscriber.fmt().json()...`.

## Configuration

Every setting is an environment variable with a default for local development:

| Variable | Default | Meaning |
|---|---|---|
| `PORT` | `3000` | Port to listen on, on all interfaces (`0.0.0.0`) |
| `REPORT_SECS` | `30` | Seconds between low-stock checks |
| `LOW_STOCK_BELOW` | `5` | An item with less stock than this is reported |
| `RUST_LOG` | `info` | Log filter, read by `tracing-subscriber` |

A value that cannot be parsed stops the service before it opens the port:

```console
$ PORT=abc rt run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
Error: invalid digit found in string
```

The exit code is 1, so a supervisor or orchestrator sees the failure.

The message comes from the parser and does not say which variable was wrong.
`anyhow`'s `Context` adds that. In `src/config.rt`, add `use anyhow.Context`
and write:

```rt,ignore
let port = env_or("PORT", "3000").parse().context("PORT must be a port number")?
```

and the same error reads:

```text
Error: PORT must be a port number

Caused by:
    invalid digit found in string
```

Keep secrets (database URLs, API keys) in the environment or a secret
manager, and read them with `std.env.var("DATABASE_URL")?` so a missing one
fails at startup.

## Test it

The tests live in `tests/api.rt`. Each test builds a fresh router with its own
empty store and sends requests straight into it with `oneshot`: no port, no
network, no running server, and the tests can run in parallel.

<!-- file: tests/api.rt -->
```rt,ignore
use axum.Router
use axum.body.Body
use axum.http.{Request, StatusCode}
use http_body_util.BodyExt
use serde_json.{json, Value}
use tower.ServiceExt
use inventory.routes.router
use inventory.state.AppState

// Sends one request straight into the app (no network) and returns status + JSON body.
async fn send(app: Router, method: str, uri: str, body: Value?) -> (StatusCode, Value)! {
    let payload = match body {
        Some(v) => v.to_string()
        None => ""
    }
    let req = Request.builder()
        .method(method.as_str())
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body.from(payload))?
    let res = app.oneshot(req).await?
    let status = res.status()
    let bytes = res.into_body().collect().await?.to_bytes()
    let json = if bytes.is_empty() { Value.Null } else { serde_json.from_slice(ref bytes)? }
    (status, json)
}

async test "create, read, update and delete an item" {
    let app = router(AppState.new())

    let (status, created) = send(app, "POST", "/items", Some(json!({"name": "bolt", "price_cents": 25}))).await?
    assert_eq(status, StatusCode.CREATED)
    assert_eq(created["stock"], 0)
    let id = created["id"].as_i64().unwrap()

    let (status, fetched) = send(app, "GET", "/items/{id}", None).await?
    assert_eq(status, StatusCode.OK)
    assert_eq(fetched["name"], "bolt")

    let (status, patched) = send(app, "PATCH", "/items/{id}", Some(json!({"stock": 7}))).await?
    assert_eq(status, StatusCode.OK)
    assert_eq(patched["stock"], 7)

    let (status, _) = send(app, "DELETE", "/items/{id}", None).await?
    assert_eq(status, StatusCode.NO_CONTENT)
    let (status, body) = send(app, "GET", "/items/{id}", None).await?
    assert_eq(status, StatusCode.NOT_FOUND)
    assert_eq(body["error"], "item {id} not found")
}

async test "invalid input is rejected with 400" {
    let app = router(AppState.new())
    let (status, body) = send(app, "POST", "/items", Some(json!({"name": "  "}))).await?
    assert_eq(status, StatusCode.BAD_REQUEST)
    assert_eq(body["error"], "invalid input: name must not be empty")
}

async test "listing is paginated" {
    let app = router(AppState.new())
    for n in 1..=5 {
        // inside a Rust macro like json!, strings are Rust strings: no {interpolation}
        let name = "item {n}"
        send(app, "POST", "/items", Some(json!({"name": name, "stock": n}))).await?
    }
    let (_, page) = send(app, "GET", "/items?limit=2&offset=1", None).await?
    assert_eq(page.as_array().unwrap().len(), 2)
    assert_eq(page[0]["name"], "item 2")
}
```

- `use inventory.routes.router` reaches the library through its crate name.
  This is why the service is a library with a small `main.rt`.
- `send` returns `(StatusCode, Value)!`: tests may use `?`, and an error
  fails the test with its message.
- `app` is passed to `send` several times. RT copies the router for each call
  and moves it on the last one; an axum `Router` is cheap to copy.
- `async test "..." { }` runs on a tokio runtime, like `async fn main`.
- Inside `json!(...)` the code is Rust, so `"item {n}"` is built in RT first
  and then put into the JSON.

Run them:

```console
$ rt test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 3 tests
...
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

There is one group per test target, in the order cargo builds them: the
library, `main.rt`, `tests/api.rt` (the three tests, one dot each) and the
documentation tests. Pass part of a test name to run only matching tests:

```console
$ rt test paginated
...
running 1 test
.
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
```

Unit tests can also sit next to the code they test, in any `src/` file, as
`test "..." { }` blocks. See [Writing Automated Tests](ch11-00-testing.md).

## What RT decided for you

RT writes the Rust you would otherwise write by hand. `rt emit` shows it for
any file. Three decisions matter most in a service.

**Copies and moves.** In `main.rt`, `state` is used twice. RT copies it the
first time and moves it on its last use. Fields are always copied when handed
over (they belong to something else), which is why the `Duration` and the
number are cloned too; for those types a clone is a plain copy:

```rust
tokio::spawn(low_stock_reporter(state.clone(), cfg.report_every.clone(), cfg.low_stock_below.clone()));
// ...
axum::serve(listener, router(state)).with_graceful_shutdown(shutdown_signal()).await?;
```

**Borrows where reading is enough.** Methods take `self` by reference
(`&self`) unless you write `mut self` or `own self`, so calling
`state.store.get(id)` never copies the store. Parameters you mark `ref` are
borrowed too.

**Derives.** Every struct and enum gets `Debug`, `Clone` and `PartialEq` when
its fields support them, plus what you list in `@derive`. From
`src/models.rt` and `src/state.rt`:

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
#[derive(Debug, Clone)]
pub struct AppState {
```

and from `src/error.rt`, where `anyhow::Error` cannot be cloned:

```rust
#[derive(Debug, thiserror::Error)]
pub enum AppError {
```

None of this is hidden: it is plain Rust, in `.rt/src/`, that you can read,
profile and debug.

## What to watch in production

**Copies in hot paths.** Copying is how RT keeps values usable, and on small
values it costs nothing you can measure. On large values in code that runs on
every request, look at what RT generated. In `store.rt`, `insert` builds the
`Item` from the fields of `input`, and fields are always copied:

```rust
let item = Item { id: id.clone(), name: input.name.clone(), stock: input.stock.clone(), price_cents: input.price_cents.clone() };
```

`input` is not used again, so the copy of `name` is wasted. Take the fields out
of the struct first and they are moved instead:

```rt,ignore
let NewItem(name, stock, price_cents) = input
let item = Item(id: id, name: name, stock: stock, price_cents: price_cents)
```

```rust
let NewItem { name, stock, price_cents } = input;
let item = Item { id: id.clone(), name, stock, price_cents };
```

The same goes for `list`, which copies every item before taking one page. With
a `BTreeMap` (`std.collections.BTreeMap`) instead of `map`, the items are
already in id order and you copy only the page. A database does that work for
you with `ORDER BY ... LIMIT ... OFFSET`.

**Locks and `.await`.** The store uses `std.sync.RwLock`, and each lock is
released before the method returns. Never hold one of these locks across an
`.await`: the request would keep the lock while it waits. The compiler rejects
it anyway, because the lock guard cannot move between threads:
`tokio.spawn` reports "future cannot be sent between threads safely", and axum
reports that your function does not implement `Handler`. Copy
what you need out of the lock, let the guard go, then await. If you really
must hold a lock while awaiting, use `tokio.sync.Mutex` or
`tokio.sync.RwLock`.

**Errors that bypass `AppError`.** The `422` and `400` responses from
[Run it](#run-it) came from axum's extractors, as plain text. If every error
must be JSON, wrap those extractors so their rejections (`JsonRejection`,
`PathRejection`) become `AppError`; axum's documentation calls this
customizing extractor error handling.

**`RUST_LOG` cannot lower the level.** As shown in
[Logging](#logging-with-rust_log), the hard-coded `info` directive wins over
`RUST_LOG=warn`.

**Stop signals.** The service stops cleanly on Ctrl+C, which sends `SIGINT`.
`docker stop`, Kubernetes and most process managers send `SIGTERM`, which the
example does not handle: the process ends without letting requests finish. (In
a container it runs as process 1, which ignores `SIGTERM`, so it is killed
when the grace period runs out.) The Dockerfile below sets
`STOPSIGNAL SIGINT`. To handle both signals in code, wait for whichever comes
first. This complete program shows the pattern; in the service, `print`
becomes `tracing.info!`:

```rt,no_run
use tokio.signal.unix.{signal, SignalKind}

// Waits for Ctrl+C (SIGINT) or SIGTERM, whichever comes first.
async fn shutdown_signal() {
    var term = signal(SignalKind.terminate()).expect("failed to listen for SIGTERM")
    tokio.select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term.recv() => {}
    }
    print("shutting down")
}

async fn main() {
    shutdown_signal().await
}
```

**Memory is not storage.** Items live in memory and are gone when the process
stops, and two replicas would each have their own. For real data, put a
database behind the same `ItemStore` methods. `rt` links `migrations/` and
`.sqlx/` folders into the build, so `sqlx.migrate!` and `sqlx.query!` work as
they do in Rust.

## Build a release binary

```console
$ rt build --release
   Compiling tokio v1.54.1
   ...
   Compiling axum v0.8.9
   Compiling inventory v0.1.0 (/…/inventory/.rt)
    Finished `release` profile [optimized] target(s) in 14.01s
```

The binary is `.rt/target/release/inventory`. It is a normal native
executable that needs neither `rt` nor Rust to run; on the machine used for
this chapter (macOS, Apple silicon) it is 2.9 MB. Run it directly:

```console
$ PORT=3098 ./.rt/target/release/inventory
2026-12-11T10:20:48.089697Z  INFO inventory: listening on http://0.0.0.0:3098
```

Cargo's release profile options go in `rt.toml` as they would in `Cargo.toml`,
for example `[profile.release]` with `lto = true`. See
[Release Profiles](ch14-01-release-profiles.md).

## Ship it in a container

Build with `rt` in one stage and copy only the binary into a small runtime
image. Put this `Dockerfile` next to `rt.toml`:

<!-- file: Dockerfile -->
```dockerfile
# syntax=docker/dockerfile:1

# ---- build: rt translates the .rt files, cargo compiles them ----
FROM rust:1.95-bookworm AS build
RUN cargo install --locked --git https://github.com/Shivam909058/easy-rust
WORKDIR /app
COPY rt.toml rt.lock ./
COPY src ./src
# The cache mounts keep downloaded crates and compiled dependencies between builds.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/.rt/target \
    rt build --release && cp .rt/target/release/inventory /usr/local/bin/inventory

# ---- run: only the binary ----
FROM debian:bookworm-slim
COPY --from=build /usr/local/bin/inventory /usr/local/bin/inventory
# Run as an unprivileged user.
USER 10001
EXPOSE 3000
# The service shuts down gracefully on SIGINT (Ctrl+C); docker stop sends SIGTERM unless told otherwise.
STOPSIGNAL SIGINT
CMD ["inventory"]
```

and a `.dockerignore`, so local build output and secrets stay out of the
image:

<!-- file: .dockerignore -->
```text
.rt/
target/
.env
```

Build and run it:

```console
$ docker build -t inventory .
$ docker run --rm -p 3000:3000 -e REPORT_SECS=60 inventory
```

Notes on the choices:

- `rt` is only needed to build. The runtime image has the binary and nothing
  else from the build.
- Both stages use Debian bookworm, so the binary finds the same C library it
  was linked against.
- `rt.lock` is copied and used, so the image builds with exactly the
  dependency versions you tested.
- Pin `rt` for reproducible images: add `--tag <version>` or `--rev <commit>`
  to `cargo install`.

## Continuous integration

This GitHub Actions workflow tests every push and pull request and checks that
the release build works:

<!-- file: .github/workflows/ci.yml -->
```yaml
name: ci
on:
  push:
    branches: [main]
  pull_request:

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: actions/cache@v4
        with:
          path: |
            ~/.cargo/registry
            ~/.cargo/git
            .rt/target
          key: ${{ runner.os }}-rt-${{ hashFiles('rt.lock') }}
          restore-keys: ${{ runner.os }}-rt-
      - run: cargo install --locked --git https://github.com/Shivam909058/easy-rust
      - run: rt test
      - run: rt build --release
```

- The cache key is the hash of `rt.lock`, so dependencies are rebuilt only
  when they change. `.rt/target` is where `rt` keeps compiled code.
- `rt test` builds everything, including `main.rt`, so a separate `rt check`
  step is not needed.
- To check dependencies for known vulnerabilities, add a step with
  `cargo install cargo-audit` and `cargo audit --file rt.lock`.

## Growing into several services

When a second service needs the same models or errors, move the shared code
into a library and put everything in one workspace:

```text
shop/
├── rt.toml                 [workspace] members = [...]
├── libs/
│   └── common/             shared models, errors, helpers
└── services/
    ├── inventory/          this chapter's service
    └── orders/
```

Each service keeps its own `main.rt`, `rt.toml` and Dockerfile; they depend
on `common` with a path dependency. All packages share one `rt.lock` and one
build cache, so shared crates compile once. From the workspace root,
`rt build --release -p inventory` builds one service, and `rt test` tests them
all. The [`examples/shop`](https://github.com/Shivam909058/easy-rust/tree/main/examples/shop)
workspace shows the layout with two services and a shared library, and
[Microservices with Workspaces](microservices.md) walks through it.

## Summary

- A service is a library (`src/lib.rt`) plus a small `src/main.rt`, so tests
  can call the real router.
- Settings come from environment variables and are checked at startup.
- One error type, `AppError`, decides how every failure looks over HTTP.
- `AppState` is cheap to copy; it is shared by the handlers and the worker.
- `tracing` gives structured logs, controlled with `RUST_LOG`.
- Graceful shutdown lets requests in progress finish; handle `SIGTERM` (or set
  `STOPSIGNAL`) when you run in containers.
- `rt build --release` gives one native binary that runs without `rt`; a
  two-stage Dockerfile ships only that binary.
- RT copies values for you. In hot paths, read `rt emit` and move fields out
  of structs where a copy is wasted.
