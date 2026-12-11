# Working with Environment Variables

Let users turn on case-insensitive search with an environment variable, so they
can set it once for a whole terminal session:

```sh
IGNORE_CASE=1 rt run -- frog poem.txt
```

`std.env.var` returns a result; `is_ok()` tells you whether the variable is set.

```rt
fn matches(ref line: str, ref query: str, ignore_case: bool) -> bool {
    if ignore_case {
        line.to_lowercase().contains(ref query.to_lowercase())
    } else {
        line.contains(query)
    }
}

fn main() {
    let ignore_case = std.env.var("RT_BOOK_UNSET_VARIABLE").is_ok()
    print(matches(ref "A Frog", ref "frog", ignore_case))
    print(matches(ref "A Frog", ref "frog", true))
}
```

```output
false
true
```
