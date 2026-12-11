# Accepting Command Line Arguments

`minigrep` needs two values from the user: the text to look for and the path of
the file to search. They arrive as command line arguments:

```sh
rt run -- frog poem.txt
```

`rt run` builds the program and starts it. The `--` marks the end of `rt`'s own
options; everything after it is handed to your program.

## Reading the arguments

`std.env.args()` returns an iterator over the arguments. Call `collect()` to
turn it into a list. As with any `collect`, say what you want to build by giving
the variable a type.

```rt,no_run
fn main() {
    let args: list[str] = std.env.args().collect()
    print(args)
}
```

Run it with some arguments:

```sh
rt run -- frog poem.txt
```

```text
["target/debug/minigrep", "frog", "poem.txt"]
```

(The first entry is the path of the program itself, so the exact text on your
machine differs.) Operating systems always pass the program's own name as the
first argument. That is handy for messages such as "usage: minigrep ...", but
for `minigrep` we only need the two arguments after it.

An iterator is something you can loop over or `collect` from. Chapter
[13](ch13-02-iterators.md) explains them properly; for now `collect()` is all you
need.

## Saving the values in variables

The program needs the query and the path in many places, so give them names:

```rt,no_run
fn main() {
    let args: list[str] = std.env.args().collect()

    let query = args[1].clone()
    let file_path = args[2].clone()

    print("Searching for {query}")
    print("In file {file_path}")
}
```

```sh
rt run -- frog poem.txt
```

```text
Searching for frog
In file poem.txt
```

`args[1]` reads the second element, because lists count from zero and element
zero is the program name. `clone()` makes an owned copy of the text, so `query`
and `file_path` do not depend on the `args` list.

If you forget the `.clone()`, RT still compiles the program: it sees that you
want to keep a value that lives inside a list and copies it for you. Writing
`.clone()` here only makes the copy visible. See
[Seeing what RT does](ch04-06-seeing-what-rt-does.md) for the rules.

## What happens with too few arguments

Run the program with nothing after `--`:

```sh
rt run
```

```text
thread 'main' (12345) panicked at src/main.rt:4:
index out of bounds: the len is 1 but the index is 1
```

The program crashes with a message meant for programmers. A user would not know
what went wrong. We fix that in
[the refactoring section](ch12-03-refactoring.md); first the program should do
something useful.
