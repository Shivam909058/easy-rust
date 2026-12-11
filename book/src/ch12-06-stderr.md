# Writing Errors to stderr

A terminal program has two outputs: *standard output* for results and *standard
error* for messages. `print` writes to the first and `eprint` to the second.
Then `rt run -- frog poem.txt > found.txt` saves only the results, and errors
still reach the screen.

```rt,should_panic
fn run() -> ! {
    let text = std.fs.read_to_string("no/such/file")?
    print(text)
}

fn main() {
    if let Err(e) = run() {
        eprint("minigrep: {e}")
        std.process.exit(1)
    }
}
```

`std.process.exit(1)` ends the program with a failing exit code, which scripts
can check.

## Summary

You read arguments and a file, moved logic into testable functions, read an
environment variable and sent errors to the right place.

Next: [Iterators and Closures](ch13-00-functional-features.md).
