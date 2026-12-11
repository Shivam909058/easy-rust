# Improving Our I/O Project

With iterators in hand, we can revisit `minigrep` and make two places clearer:
the argument handling in `Config.build`, and the two search functions. The
changes shrink the code and remove the mutable `results` lists.

## Taking ownership of an iterator

In chapter 12, `main` collected the arguments into a list, passed it to
`Config.build` by reference, and `build` copied the two values it wanted out of
the list. The copies exist only because `build` has a borrowed list.

If `build` took the iterator itself, it could take the items one by one and
keep them as they are. Change `main` first:

`src/main.rt`:

```rt,ignore
use minigrep.{Config, run}

fn main() {
    let config = Config.build(std.env.args()).unwrap_or_else(|err| {
        eprint("Problem parsing arguments: {err}")
        std.process.exit(1)
    })

    if let Err(e) = run(ref config) {
        eprint("Application error: {e}")
        std.process.exit(1)
    }
}
```

The `collect()` and the `args` variable are gone.

## Using Iterator methods in build

`build` now accepts "anything that is an iterator of `str`". That is written
`impl Iterator<Item = str>`. The iterator changes as we take items from it, so
the parameter gets `var`:

```rt,ignore
use std.env

struct Config {
    query: str
    file_path: str
    ignore_case: bool

    fn build(var args: impl Iterator<Item = str>) -> Config! {
        args.next()

        let Some(query) = args.next() else {
            return Err("Didn't get a query string")
        }
        let Some(file_path) = args.next() else {
            return Err("Didn't get a file path")
        }

        let ignore_case = env.var("IGNORE_CASE").is_ok()
        Config(query: query, file_path: file_path, ignore_case: ignore_case)
    }
}
```

The first call to `args.next()` throws away the program name. Then each
`let Some(x) = args.next() else { ... }` takes the next item and, when there is
none, returns an error that says exactly what is missing. This is better than
the old "not enough arguments": the user learns which one to supply.

It is easy to check without starting the program, by passing any iterator. The
example turns a list into one with `into_iter()`:

```rt
struct Config {
    query: str
    file_path: str

    fn build(var args: impl Iterator<Item = str>) -> Config! {
        args.next()

        let Some(query) = args.next() else {
            return Err("Didn't get a query string")
        }
        let Some(file_path) = args.next() else {
            return Err("Didn't get a file path")
        }

        Config(query: query, file_path: file_path)
    }
}

fn main() {
    let full: list[str] = ["minigrep", "frog", "poem.txt"]
    let config = Config.build(full.into_iter()).expect("full arguments")
    print("{config.query} in {config.file_path}")

    let short: list[str] = ["minigrep", "frog"]
    match Config.build(short.into_iter()) {
        Ok(config) => print("{config.query} in {config.file_path}")
        Err(e) => print("problem: {e}")
    }
}
```

```output
frog in poem.txt
problem: Didn't get a file path
```

Notice what disappeared: no length check, no indexing, no `.clone()`. A missing
argument cannot cause an out-of-bounds crash, because `next` returns `None`
instead. RT also wrapped the final `Config(...)` in `Ok` as usual.

## Making search clearer with iterator adapters

The same treatment applies to the search functions. Their loops make a list,
test each line and push the ones that match. That is a `filter` followed by a
`collect`. The `var results` and the `push` disappear:

```rt,test
fn search(ref query: str, ref contents: str) -> list[str] {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .map(|line| line.to_string())
        .collect()
}

fn search_case_insensitive(ref query: str, ref contents: str) -> list[str] {
    let query = query.to_lowercase()
    contents
        .lines()
        .filter(|line| line.to_lowercase().contains(ref query))
        .map(|line| line.to_string())
        .collect()
}

test "case sensitive" {
    let contents = "\
Frog pond
the frog sits
FROG"
    assert_eq(search(ref "frog", ref contents), ["the frog sits".to_string()])
}

test "case insensitive" {
    let contents = "\
Frog pond
the frog sits
FROG
an owl"
    assert_eq(
        search_case_insensitive(ref "fRoG", ref contents),
        ["Frog pond".to_string(), "the frog sits".to_string(), "FROG".to_string()],
    )
}
```

The tests from chapter 12 pass unchanged: the behavior is the same, and the code
says what it does ("the lines that contain the query") instead of how
("make an empty list, loop, push"). A function that has no mutable state is also
easier to reason about, and, as the next section shows, easier to run in
parallel one day.

The closure in `filter` captures `query`. In `search`, `query` is a borrowed
`str`, and `contains` accepts it as it is. In `search_case_insensitive` the
lowercased query is an owned `str`, so we write `ref query`. In both functions,
`line` is a reference to a piece of the input and `to_string()` makes the owned
`str` that goes into the result.

## Choosing between loops and iterators

The two versions do the same. Which one should you write? Most RT programmers
prefer the iterator style once they are used to it, because it is shorter and
has fewer places for bugs, such as forgetting to push or using the wrong
index. The loop version is easy to read for people new to the language, and it
is the better choice when the body has early `return`s, several mutable
variables or a lot of steps.

You are free to mix them. The next section shows that the choice does not cost
you speed.
