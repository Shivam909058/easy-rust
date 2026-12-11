# Working with Environment Variables

We will add one more feature: case-insensitive search. A user who searches for
`FROG` probably wants "frog" and "Frog" as well.

Should this be a command line option, such as `--ignore-case`, or an
environment variable? An option has to be typed every time. An environment
variable can be set once for the whole terminal session, and it is easy to
implement. We use the variable `IGNORE_CASE`.

## A failing test first

Write the tests for a new function, `search_case_insensitive`, before the
function itself. The first test checks the old behavior, the second the new:

```rt,test
fn search(ref query: str, ref contents: str) -> list[str] {
    var results: list[str] = []
    for line in contents.lines() {
        if line.contains(query) {
            results.push(line.to_string())
        }
    }
    results
}

fn search_case_insensitive(ref query: str, ref contents: str) -> list[str] {
    let query = query.to_lowercase()
    var results: list[str] = []
    for line in contents.lines() {
        if line.to_lowercase().contains(ref query) {
            results.push(line.to_string())
        }
    }
    results
}

test "case sensitive" {
    let query = "frog"
    let contents = "\
Frog pond
the frog sits
FROG"
    assert_eq(search(ref query, ref contents), ["the frog sits".to_string()])
}

test "case insensitive" {
    let query = "fRoG"
    let contents = "\
Frog pond
the frog sits
FROG
an owl"
    assert_eq(
        search_case_insensitive(ref query, ref contents),
        ["Frog pond".to_string(), "the frog sits".to_string(), "FROG".to_string()],
    )
}
```

As in the previous section, you would first write `search_case_insensitive` as
an empty stub (returning `[]`), see the second test fail, and only then add the
body above.

## How it works

`search_case_insensitive` lowercases the query once, then lowercases each line
before looking for it. Only the comparison uses the lowercase text; the line
that goes into the result keeps its original capitalization.

`to_lowercase()` makes a new `str`. The line `let query = query.to_lowercase()`
shadows the parameter with the owned result. `line.to_lowercase()` is also an
owned `str`, and `contains` needs a borrow, so we write `ref query` there. (When
the argument is a literal or an expression RT can borrow on its own, it does,
as in `line.contains(query)` earlier.)

Unicode note: `to_lowercase` follows Unicode, so it handles accents and other
alphabets, but not every case rule of every language. That is good enough here.

## Reading the variable

Add a field to `Config` and fill it from the environment. `std.env.var(name)`
returns a result: `Ok` with the value if the variable is set, `Err` if not. We
only care whether it is set at all, so `is_ok()` is enough:

```rt
struct Config {
    query: str
    file_path: str
    ignore_case: bool

    fn build(ref args: list[str]) -> Config! {
        if args.len() < 3 {
            return Err("not enough arguments")
        }
        let query = args[1].clone()
        let file_path = args[2].clone()
        let ignore_case = std.env.var("MINIGREP_BOOK_UNSET_VARIABLE").is_ok()
        Config(query: query, file_path: file_path, ignore_case: ignore_case)
    }
}

fn main() {
    let args: list[str] = ["minigrep", "frog", "poem.txt"]
    let config = Config.build(ref args).expect("bad arguments")
    print("ignore case: {config.ignore_case}")
}
```

```output
ignore case: false
```

The example looks up a variable name that nobody sets, so that its output is
the same everywhere. In `minigrep`, use `"IGNORE_CASE"`.

A variable that is set to an empty string or to `0` still counts as set. That is
a deliberate simplification. If you want `IGNORE_CASE=0` to turn the feature
off, compare the value instead: `std.env.var("IGNORE_CASE").unwrap_or_default() == "1"`.

## Choosing the function in run

`run` picks which search to call:

```rt,ignore
fn run(ref config: Config) -> ! {
    let contents = fs.read_to_string(ref config.file_path)?

    let results = if config.ignore_case {
        search_case_insensitive(ref config.query, ref contents)
    } else {
        search(ref config.query, ref contents)
    }

    for line in results {
        print(line)
    }
}
```

`if` is an expression, so both branches give a `list[str]` and the result goes
straight into `results`. Now try it on `poem.txt`:

```sh
rt run -- to poem.txt
```

prints nothing, and

```sh
IGNORE_CASE=1 rt run -- to poem.txt
```

```text
To tell your name the livelong day
To an admiring bog
```

On Windows PowerShell, set the variable first with `$Env:IGNORE_CASE=1` and run
`rt run -- to poem.txt` on the next line. Remove it again with
`Remove-Item Env:IGNORE_CASE`.

Programs commonly accept the same setting as both an option and an environment
variable, and decide what wins when they disagree. Typing the option usually
overrides the environment. The standard library docs for `std.env` list more
functions, such as `vars()` for all variables.
