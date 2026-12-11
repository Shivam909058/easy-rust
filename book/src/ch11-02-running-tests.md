# Running Tests

`rt test` builds your program in test mode and runs the tests. Take this
library:

```rt,test
fn add_two(n: int) -> int { n + 3 }

test "adds two to zero" {
    print("checking zero")
    assert(add_two(0) == 3)
}
```

Now add a second, correct-looking test, `assert_eq(add_two(2), 4)`, named
"adds two". Because `add_two` adds 3, `rt test` reports:

```text
running 2 tests
rt_tests::adds_two --- FAILED
.
failures:

---- rt_tests::adds_two stdout ----

thread 'rt_tests::adds_two' panicked at src/lib.rt:4:
assertion `left == right` failed
  left: 5
 right: 4

failures:
    rt_tests::adds_two

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

Each `.` is a passing test. For a failure you get the test's name, the line in
your `.rt` file and the two values.

## Running some tests

Give a name, or part of one, to run only the matching tests. Spaces in a test
name become underscores, so `rt test two_to_zero` selects "adds two to zero":

```sh
rt test zero
```

## Running one test file

Each file in `tests/` is its own test program. `--test` runs only one of them:

```sh
rt test --test api          # only tests/api.rt
```

## Options after `--`

`rt test` is `cargo test`. Arguments after `--` go to the test runner:

```sh
rt test -- --nocapture          # show what passing tests print
rt test -- --test-threads=1     # run one test at a time
rt test -- --ignored            # run only the ignored tests
rt test -- --include-ignored    # run all tests
```

Output printed by a passing test is hidden unless you ask for it with
`--nocapture`.

Tests run in parallel by default, so they must not depend on each other or
share a file, a port or an environment variable. If they must, use
`--test-threads=1`.

## Ignoring slow tests

Mark a slow test with `@ignore` so that it only runs when asked. Like
`@should_panic`, it goes on the line above the `test` block:

```rt,test
test "quick" {
    assert_eq(1 + 1, 2)
}

@ignore
test "slow" {
    let total: int = (1..=100_000_000).sum()
    assert(total > 0)
}
```

`rt test` reports it as ignored; `rt test -- --ignored` runs it. A `@test fn`
with `@ignore` works the same way.
