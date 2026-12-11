# Accepting Command Line Arguments

The program is run as `rt run -- word poem.txt`. Everything after `--` goes to
your program. `std.env.args()` yields those arguments; the first one is the
program's own name.

```rt
fn main() {
    let args: list[str] = std.env.args().collect()
    let query = args.iter().nth(1).cloned().unwrap_or("frog".to_string())
    let path = args.iter().nth(2).cloned().unwrap_or("poem.txt".to_string())
    print("Searching for {query} in {path}")
}
```

```output
Searching for frog in poem.txt
```

The fallbacks let the program run with no arguments. A real tool would report
an error instead, which you will do in
[the refactoring section](ch12-03-refactoring.md).
