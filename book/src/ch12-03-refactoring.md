# Refactoring for Modularity and Errors

Three changes make the program easier to grow: group the settings in a struct,
validate the arguments in one place, and keep `main` short.

```rt
struct Config {
    query: str
    path: str

    fn build(ref args: list[str]) -> Config! {
        if args.len() < 3 {
            return Err("usage: minigrep <query> <file>")
        }
        let query = args.iter().nth(1).cloned().ok_or("no query")?
        let path = args.iter().nth(2).cloned().ok_or("no path")?
        Config(query: query, path: path)
    }
}

fn main() {
    let args: list[str] = ["minigrep", "frog"]
    match Config.build(ref args) {
        Ok(config) => print("{config.query} in {config.path}")
        Err(e) => print("problem: {e}")
    }
}
```

```output
problem: usage: minigrep <query> <file>
```

The example passes a fixed list so you can see the error. In your program use
`std.env.args().collect()`.

In a larger project, move `Config` and the search code to `src/lib.rt`. Then
`main.rt` only reads the arguments, calls the library and reports errors, and
the library can be [tested](ch11-03-test-organization.md).
