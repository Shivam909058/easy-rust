# Improving the I/O Project

The `search` function from
[chapter 12](ch12-04-adding-functionality-with-tests.md) builds a list with a
loop. As an iterator chain it needs no `var`:

```rt
fn search(ref query: str, ref contents: str) -> list[str] {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .map(|line| line.to_string())
        .collect()
}

fn main() {
    let poem: str = "a frog sits\nthe pond is still\nthe frog jumps"
    for line in search(ref "frog", ref poem) {
        print(line)
    }
}
```

```output
a frog sits
the frog jumps
```

Argument parsing can use the iterator directly, taking one value at a time:

```rt
fn main() {
    var args = std.env.args().skip(1)
    let query = args.next().unwrap_or("frog".to_string())
    print("query: {query}")
}
```

```output
query: frog
```
