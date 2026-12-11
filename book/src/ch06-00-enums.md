# Enums and Pattern Matching

A struct says "a value has *this* and *that*": a book has a title, an author
and a page count. An *enum* says "a value is *this* or *that*": an order is
pending, shipped, delivered or cancelled. Each possible form is a *variant*,
and a variant can carry data of its own, different from the other variants.

```rt
enum Status {
    Pending
    Shipped(tracking: str)
    Delivered(days: int)
    Cancelled
}

fn describe(status: Status) -> str {
    match status {
        Pending => "waiting to ship"
        Shipped(tracking) => "on its way, tracking code {tracking}"
        Delivered(days) => "arrived after {days} days"
        Cancelled => "cancelled"
    }
}

fn main() {
    let orders = [Status.Pending, Status.Shipped("ZX81"), Status.Delivered(3), Status.Cancelled]
    for order in orders {
        print(describe(order))
    }
}
```

```output
waiting to ship
on its way, tracking code ZX81
arrived after 3 days
cancelled
```

A `Status` is always exactly one of its four variants. Only a shipped order has
a tracking code, and only a delivered one has a number of days, so there is no
way to ask a pending order for its tracking code by mistake. `match` looks at
which variant it was given, binds the data inside it to names, and runs the
matching arm. The compiler also checks that you handled every variant, so
adding a fifth status later points you to each `match` that needs a new arm.

Without enums you would build this from a struct with a `kind` field and a pile
of optional fields, and trust yourself to keep them consistent. Enums make the
inconsistent states impossible to write. If you know Rust's enums, these are
the same thing; if you know TypeScript's discriminated unions or Java's sealed
interfaces, the idea is the same.

RT even uses an enum for a value that might be missing. `T?` is an enum with
the variants `Some(value)` and `None`, so everything you learn here applies to
optional values too.

This chapter has three sections:

- [Defining an Enum](ch06-01-defining-an-enum.md) shows variants with and
  without data, methods inside enums, the optional type `T?`, and when you
  can leave out the enum's name.
- [The match Expression](ch06-02-match.md) covers patterns in depth: binding
  data, guards, alternatives, ranges, text, and what "exhaustive" means.
- [if let, let else and while let](ch06-03-if-let.md) are shorter forms for the
  common case where only one pattern matters.
