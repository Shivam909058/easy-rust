# Where Patterns Are Used

## match arms

Each arm of `match` starts with a pattern. The arms are tried from top to bottom,
and together they must cover every possible value.

## if let, while let and let else

`if let` runs its block when one pattern matches, `while let` repeats as long as
it does, and `let else` leaves the current block when it does not:

```rt
fn double(input: str?) -> str {
    let Some(text) = input else { return "nothing" }
    "{text}{text}"
}

fn main() {
    var stack = [1, 2, 3]
    while let Some(top) = stack.pop() {
        print(top)
    }

    let age: int? = Some(30)
    if let Some(years) = age {
        print("age {years}")
    }

    print(double(Some("ha")))
    print(double(None))
}
```

```output
3
2
1
age 30
haha
nothing
```

## let, for and parameters

The left side of `let` is a pattern. So is the variable of `for`, and each
function parameter:

```rt
fn print_point((x, y): (int, int)) {
    print("at {x}, {y}")
}

fn main() {
    let (name, score) = ("Ada", 10)
    print(name, score)

    for (index, letter) in ['a', 'b'].iter().enumerate() {
        print("{index}: {letter}")
    }

    print_point((3, 5))
}
```

```output
Ada 10
0: a
1: b
at 3, 5
```
