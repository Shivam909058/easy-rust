# How to Write Tests

A test usually does three things: sets up values, calls the code, and checks
the result. In RT, a test is a block with a name:

```rt,test
fn add_two(n: int) -> int {
    n + 2
}

test "adds two" {
    assert_eq(add_two(2), 4)
}
```

`rt test` runs every test block. A test passes if it finishes, and fails if it
panics.

RT turns test blocks into an ordinary Rust test module, which is compiled only
when testing:

```rust
#[cfg(test)]
mod rt_tests {
    #[allow(unused_imports)]
    use super::*;
    #[test]
    fn adds_two() -> anyhow::Result<()> {
        assert_eq!(add_two(2), 4);
        Ok(())
    }
}
```

## Checking results

| Check | Passes when |
|---|---|
| `assert(condition)` | the condition is true |
| `assert_eq(a, b)` | `a == b` |
| `assert_ne(a, b)` | `a != b` |

`assert_eq` and `assert_ne` print both values when they fail, so prefer them to
`assert(a == b)`. Any of the three takes a message after the values, with
interpolation:

```rt,test
fn greeting(name: str) -> str {
    "Hello, {name}!"
}

test "greeting contains the name" {
    let text = greeting("Carol")
    assert(text.contains("Carol"), "name missing from: {text}")
}
```

To compare your own structs and enums you need nothing extra: RT already
derives `PartialEq` and `Debug` for them.

## Testing that something panics

Some code should panic on bad input. Put `@should_panic` on the line above the
`test` block:

```rt,test
fn percent(n: int) -> int {
    if n > 100 {
        panic("{n} is more than 100 percent")
    }
    n
}

@should_panic(expected = "more than 100")
test "rejects large values" {
    percent(150)
}
```

`expected` makes the test pass only if the panic message contains that text, so
a panic for some other reason is not counted as success. Without it,
`@should_panic` accepts any panic.

If you prefer a plain function, `@test fn` takes the same attributes:

```rt,test
fn percent(n: int) -> int {
    if n > 100 {
        panic("{n} is more than 100 percent")
    }
    n
}

@test
@should_panic(expected = "more than 100")
fn rejects_large_values() {
    percent(150)
}
```

## Tests that use ?

A `test` block may use `?`. If the `?` receives an error, the test fails and
shows it:

```rt,test
test "parses a number" {
    let n: int = "42".parse()?
    assert_eq(n, 42)
}
```

To check that something fails, assert on the result:

```rt,test
test "rejects words" {
    assert("forty".parse::<int>().is_err())
}
```

## Async tests

Write `async test` to use `.await` inside. It needs the `tokio` crate
(`rt add tokio --features full`):

```rt,test
async fn double(n: int) -> int { n * 2 }

async test "doubles later" {
    assert_eq(double(4).await, 8)
}
```
