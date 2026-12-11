# Refutability

A pattern that matches every value of its type is **irrefutable**: `x`, `_` or
`(a, b)` for a pair. A pattern that can fail is **refutable**: `Some(x)`, which
does not match `None`.

`let`, `for` and function parameters need irrefutable patterns, since there is
nowhere to go if the match fails:

```rt,compile_fail
fn main() {
    let value: int? = None
    let Some(x) = value
    print(x)
}
```

The error is `refutable pattern in local binding`. The fix is to say what happens
otherwise:

```rt
fn show(value: int?) {
    let Some(x) = value else {
        print("empty")
        return
    }
    print("got {x}")
}

fn main() {
    show(Some(2))
    show(None)
}
```

```output
got 2
empty
```

The block after `else` must leave: with `return`, `break`, `continue` or
`panic`.

The reverse is pointless rather than wrong. `if let x = 5` always matches, and
the compiler warns that the pattern is irrefutable; use plain `let`.
