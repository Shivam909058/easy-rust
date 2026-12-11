# Test Organization

Rust distinguishes two kinds of test, and RT keeps both:

- *Unit tests* check one module from the inside.
- *Integration tests* use your library from the outside, as another program
  would.

## Unit tests

Write `test` blocks in the same file as the code they test. They can call
everything in the file, including `private` functions:

```rt,test
private fn normalize(ref name: str) -> str {
    name.trim().to_lowercase()
}

fn same_user(ref a: str, ref b: str) -> bool {
    normalize(ref a) == normalize(ref b)
}

test "trims and lowercases" {
    assert_eq(normalize(ref " Ada "), "ada")
}

test "ignores case" {
    assert(same_user(ref "ADA", ref "ada"))
}
```

Test code is left out of normal builds.

## Integration tests

Put these in a `tests` folder next to `src`. Each file is its own program that
uses your package as a library, so the package needs a `src/lib.rt`:

```text
adder/
├── rt.toml
├── src/
│   └── lib.rt
└── tests/
    └── api.rt
```

`src/lib.rt`:

```rt,ignore
fn add_two(n: int) -> int {
    n + 2
}
```

`tests/api.rt`:

```rt,ignore
use adder.add_two

test "works from outside" {
    assert_eq(add_two(2), 4)
}
```

You import by the package name, and only items that are not `private` are
visible. `rt test` runs unit tests and integration tests.

A program with only `src/main.rt` cannot be imported by integration tests. Keep
`main.rt` small and put the logic in `lib.rt`, as the
[I/O project](ch12-03-refactoring.md) does.

## Sharing helpers between test files

Every file in `tests/` is a separate program, but a folder is not a test file.
Put shared setup in `tests/common/mod.rt`, and `rt test` will not treat it as a
test program:

```text
adder/
└── tests/
    ├── api.rt
    └── common/
        └── mod.rt
```

`tests/common/mod.rt`:

```rt,ignore
fn sample() -> int {
    40
}
```

Declare the module with `mod common` at the top of each test file that needs
it, and call its functions as `common.sample()`:

```rt,ignore
mod common
use adder.add_two

test "uses the helper" {
    assert_eq(add_two(common.sample()), 42)
}
```

To run just this file, use `rt test --test api`. Helpers that are useful
outside tests can instead live in a module of your library, such as
`src/testing.rt`, imported with `use adder.testing.sample_user`.

## Summary

- `test "name" { }` defines a test; `rt test` runs them all.
- `assert`, `assert_eq` and `assert_ne` check results.
- Put `@should_panic` and `@ignore` above a `test` block; `@test fn` is the
  alternative.
- Share helpers in `tests/common/mod.rt` with `mod common`; run one file with
  `rt test --test name`.
- Unit tests live beside the code; integration tests live in `tests/`.

Next: [An I/O Project](ch12-00-io-project.md).
