# Adding Functionality with Tests

Write the test first: it states what `search` should do. Then write the
function until the test passes.

```rt,test
fn search(ref query: str, ref contents: str) -> list[str] {
    var found: list[str] = []
    for line in contents.lines() {
        if line.contains(query) {
            found.push(line.to_string())
        }
    }
    found
}

test "finds matching lines" {
    let contents: str = "a frog sits\nthe pond is still"
    assert_eq(search(ref "frog", ref contents), ["a frog sits".to_string()])
}
```

Run it with `rt test`. Now use `search` from the program:

```rt
fn search(ref query: str, ref contents: str) -> list[str] {
    var found: list[str] = []
    for line in contents.lines() {
        if line.contains(query) {
            found.push(line.to_string())
        }
    }
    found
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
