# Adding Functionality with Tests

With the logic in `src/lib.rt`, we can test it without running the whole
program. We follow test-driven development, in three steps:

1. Write a test that fails, and check that it fails for the reason you expect.
2. Write just enough code to make it pass.
3. Refactor, and check that the test still passes.

## Writing a failing test

The `search` function takes a query and the text to search, and returns the
lines that contain the query. Write the test first. It states the behavior we
want. A string literal can span several lines; a backslash right after the
opening quote drops the first newline, so the text starts on the next line.

Add this to `src/lib.rt`, together with a stub of `search` that compiles but
returns nothing:

```rt,ignore
fn search(ref query: str, ref contents: str) -> list[str] {
    []
}

test "one result" {
    let query = "frog"
    let contents = "\
Poem:
the frog sits on a log
the pond is still"
    assert_eq(search(ref query, ref contents), ["the frog sits on a log".to_string()])
}
```

`rt test` fails, as it should:

```text
running 1 test
rt_tests::one_result --- FAILED

failures:

---- rt_tests::one_result stdout ----
assertion `left == right` failed
  left: []
 right: ["the frog sits on a log"]
```

(This block is not run by the book, because it fails on purpose.)

## Making the test pass

`search` has to look at each line and keep the ones that contain the query:

1. Go through the lines of `contents`. `lines()` splits a `str` at newlines.
2. Check whether the line contains the query.
3. If it does, add it to a list of results.
4. Return the list.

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

test "one result" {
    let query = "frog"
    let contents = "\
Poem:
the frog sits on a log
the pond is still"
    assert_eq(search(ref query, ref contents), ["the frog sits on a log".to_string()])
}

test "no result" {
    assert_eq(search(ref "owl", ref "the frog sits").len(), 0)
}
```

The test passes. Three details are worth a closer look.

**Borrowing.** `search` takes both texts with `ref`: it only reads them, and the
caller keeps them. The returned list holds new `str` values (one per matching
line), made with `to_string()`. Because they are copies, they do not depend on
`contents` staying alive. In Rust you would write a lifetime annotation to tie
the returned slices to `contents`; see [lifetimes](ch10-03-lifetimes.md). Here
the copies make that unnecessary, and for a command line tool the cost is
negligible.

**`line.contains(query)`.** `contains` wants a borrowed piece of text. `query`
already is one, since it was passed with `ref`. When you pass an owned `str` to
`contains`, RT borrows it for you.

**Output.** `search` returns the lines instead of printing them, so a test can
check them.

## Using search in run

Now call `search` from `run` and print the matches. `run` reads the file, runs
the search, and prints each result line:

```rt
use std.fs

struct Config {
    query: str
    file_path: str
}

fn search(ref query: str, ref contents: str) -> list[str] {
    var results: list[str] = []
    for line in contents.lines() {
        if line.contains(query) {
            results.push(line.to_string())
        }
    }
    results
}

fn run(ref config: Config) -> ! {
    let contents = fs.read_to_string(ref config.file_path)?
    for line in search(ref config.query, ref contents) {
        print(line)
    }
}

fn main() -> ! {
    let path = std.env.temp_dir().join("minigrep_run.txt")
    fs.write(ref path, "I am nobody\nWho are you\nHow public, like a frog\n")?

    let file_path = path.display().to_string()
    let config = Config(query: "frog", file_path: file_path)
    run(ref config)?
}
```

```output
How public, like a frog
```

The `main` here creates the file and the config itself so that the block runs on
its own. In `minigrep`, `main` builds the config from the arguments as before.

Try the real program on your `poem.txt`:

```sh
rt run -- frog poem.txt
```

```text
How public, like a frog
```

and a query with several matches:

```sh
rt run -- you poem.txt
```

```text
Who are you
To tell your name the livelong day
```

The search is case-sensitive. `To` finds two lines, but `to` finds none, because
the poem has no lowercase "to". The next section adds a way to ignore case.
