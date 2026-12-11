# if let, let else and while let

Sometimes only one pattern matters. A `match` would need an arm for it and
another arm that does nothing for everything else. Three shorter forms cover
the common cases: `if let` runs code when a pattern fits, `let else` keeps going
only when it fits, and `while let` repeats for as long as it fits.

## if let

`if let` takes a pattern, an `=` and a value. When the value fits the pattern,
the names in the pattern are available inside the block:

```rt
fn main() {
    let timeout: int? = Some(30)
    if let Some(secs) = timeout {
        print("timeout is {secs} seconds")
    }

    let retries: int? = None
    if let Some(n) = retries {
        print("retrying {n} times")
    } else {
        print("no retry limit")
    }
    let label = if let Some(n) = retries { "{n} retries" } else { "unlimited" }
    print(label)
}
```

```output
timeout is 30 seconds
no retry limit
unlimited
```

The first `if let` means the same as a `match` with one arm for `Some(secs)` and
a do-nothing arm, `_ => ()`, for everything else. An optional `else` block runs
when the pattern does not fit, and like any `if` it can be used as a value, as
in `label`.

The trade-off is that `if let` is not exhaustive. A `match` makes the compiler
list every case you forgot; `if let` says you looked at one case on purpose.
Use `match` when each case deserves its own answer, and `if let` when it
doesn't.

Any pattern from the [previous section](ch06-02-match.md) works, including
enum variants with data. Chain several with `else if let`:

```rt
enum Event {
    Click(x: int, y: int)
    Key(char)
    Scroll(int)
}

fn main() {
    let events = [Event.Key('a'), Event.Click(3, 4), Event.Scroll(-1)]
    for event in events {
        if let Event.Click(x, y) = event {
            print("click at {x},{y}")
        } else if let Event.Key(c) = event {
            print("key {c}")
        } else {
            print("something else")
        }
    }
}
```

```output
key a
click at 3,4
something else
```

## let else

`let else` is for the opposite case: you need the value to go on, and if it
isn't there, you want to leave. The pattern goes on the left of `let`; the
`else` block must end the current function or loop, with `return`, `continue`,
`break` or `panic`:

```rt
fn parse_pair(line: str) -> (str, int)? {
    let Some((key, value)) = line.split_once("=") else {
        return None
    }
    let Ok(n) = value.trim().parse::<int>() else {
        return None
    }
    Some((key.trim().to_string(), n))
}

fn main() {
    print(parse_pair("retries = 3"))
    print(parse_pair("retries"))
    print(parse_pair("retries = many"))

    var total = 0
    for line in ["a = 1", "oops", "b = 2"] {
        let Some((_, n)) = parse_pair(line) else {
            print("skipping {line}")
            continue
        }
        total += n
    }
    print(total)
}
```

```output
Some(("retries", 3))
None
None
skipping oops
3
```

After a `let else`, the names from the pattern (`key`, `value`, `n`) are
ordinary variables for the rest of the block. The code that follows is the
happy path, with no extra indentation. The alternative is a pyramid of nested
`if let` blocks, one level for every check, with the real work buried at the
bottom. `parse_pair` also shows that patterns are not limited to `Some`: `Ok(n)`
matches the success case of a result, which [Chapter 9](ch09-00-error-handling.md)
covers in depth, and `Some((key, value))` takes a tuple apart in the same step.

## while let

`while let` repeats its block for as long as the pattern fits. It is the right
tool when each turn produces the next value, and `None` means "done". Taking
items from a list with `pop`, which returns `None` once the list is empty, is
the classic case:

```rt
fn main() {
    var todo = [10]
    while let Some(n) = todo.pop() {
        print("working on {n}")
        if n > 2 {
            todo.push(n / 2)
        }
    }
    print("all done")
}
```

```output
working on 10
working on 5
working on 2
all done
```

The list can grow while the loop runs, which a `for` loop over the list could
not do. Every `for` loop is, underneath, a `while let` that calls `next()` on
an iterator until it returns `None`; write `while let` yourself when you need
to decide what happens between turns.

## Choosing between them

| You want to... | Use |
|---|---|
| give every case its own answer, and be told if you forget one | `match` |
| act on one case and ignore the rest | `if let` |
| continue only if the case holds, otherwise return or skip | `let else` |
| repeat until the value runs out | `while let` |

## Summary

- An enum lists the variants a value can be, and each variant can carry its own
  data, by name (`Rect(w: float, h: float)`) or by position
  (`Triangle(float, float, float)`). Methods live inside the enum.
- Write a variant as `Shape.Circle(1.0)`. The enum's name may be left out when
  exactly one enum the file can see has a variant of that name; with two, RT
  asks for `Color.Red`.
- `T?` is an enum with `Some(value)` and `None`. It is not a `T`, so the
  compiler makes you handle the missing case before you use the value.
- `match` runs the first arm whose pattern fits, and must cover every case.
  Patterns bind data by position and can use `_`, `..`, `|`, ranges, literals,
  text and nesting; guards add a condition with `if`.
- `if let` handles one pattern, `let else` leaves when a pattern does not fit,
  and `while let` loops until a pattern stops fitting.

Enums and structs are the two ways to build your own types. As programs grow,
you will want to spread them across files; that is the next chapter,
[Packages, Crates and Modules](ch07-00-modules.md).
