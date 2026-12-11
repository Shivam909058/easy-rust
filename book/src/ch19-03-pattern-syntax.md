# Pattern Syntax

## Literals, alternatives and ranges

A literal matches itself, `|` means "or", and `..=` is an inclusive range, for
numbers and characters:

```rt
fn describe(n: int) -> str {
    match n {
        0 => "zero"
        1 | 2 => "small"
        3..=9 => "medium"
        _ => "large"
    }
}

fn main() {
    for n in [0, 2, 7, 100] {
        print(describe(n))
    }
    match 'k' {
        'a'..='j' => print("early")
        'k'..='z' => print("late")
        _ => print("other")
    }
}
```

```output
zero
small
medium
large
late
```

## Names, and shadowing

A plain name in a pattern matches anything and holds the value. It is a new
variable, even if one with the same name exists outside:

```rt
fn main() {
    let x: int? = Some(5)
    let y = 10
    match x {
        Some(y) => print("inner y = {y}")
        None => print("none")
    }
    print("outer y = {y}")
}
```

```output
inner y = 5
outer y = 10
```

To compare with the outer `y`, use a guard.

## Match guards

A guard is an extra `if` condition after a pattern:

```rt
fn main() {
    let limit = 10
    for n in [4, 10, 15] {
        match n {
            v if v == limit => print("{v} is the limit")
            v if v % 2 == 0 => print("{v} is even")
            v => print(v)
        }
    }
}
```

```output
4 is even
10 is the limit
15
```

## Taking values apart

Patterns can destructure structs, enums and tuples, nested as deep as needed:

```rt
struct Point {
    x: int
    y: int
}

enum Message {
    Quit
    Move(to: Point)
    Write(str)
    Color(int, int, int)
}

fn handle(m: Message) {
    match m {
        Quit => print("quit")
        Move(Point(x: 0, y)) => print("along the y axis to {y}")
        Move(Point(x, y)) => print("to {x}, {y}")
        Write(text) => print("write {text}")
        Color(r, _, b) => print("red {r}, blue {b}")
    }
}

fn main() {
    handle(Quit)
    handle(Move(Point(0, 7)))
    handle(Move(Point(2, 3)))
    handle(Write("hi"))
    handle(Color(1, 2, 3))

    let Point(x, y) = Point(4, 5)
    print(x + y)
}
```

```output
quit
along the y axis to 7
to 2, 3
write hi
red 1, blue 3
9
```

## Ignoring parts

`_` ignores one value, and `..` ignores all the rest. A name that starts with `_`
still binds the value but silences the "unused" warning.

```rt
struct Size {
    width: int
    height: int
    depth: int
}

fn main() {
    let size = Size(1, 2, 3)
    let Size(width, ..) = size
    print(width)

    let numbers = (1, 2, 3, 4, 5)
    let (first, .., last) = numbers
    print(first, last)
}
```

```output
1
1 5
```

Slice patterns match lists by length and position. Match on a slice, `&list[..]`:

```rt
fn main() {
    let items = [1, 2, 3, 4]
    match &items[..] {
        [] => print("empty")
        [only] => print("one: {only}")
        [first, .., last] => print("from {first} to {last}")
    }
}
```

```output
from 1 to 4
```

## @ bindings

`name @ pattern` tests a value against a pattern and also keeps the whole value
under a name. Without it, a range would check the number but not let you use it:

```rt
fn describe(n: int) -> str {
    match n {
        small @ 1..=9 => "small number {small}"
        big @ 10..=99 => "big number {big}"
        other => "number {other}"
    }
}

fn main() {
    print(describe(7))
    print(describe(42))
    print(describe(1000))
}
```

```output
small number 7
big number 42
number 1000
```

Inside a slice pattern, `rest @ ..` names the part that `..` would skip:

```rt
fn main() {
    let items = [1, 2, 3, 4]
    match &items[..] {
        [first, rest @ ..] => print("first {first}, then {rest.len()} more")
        [] => print("empty")
    }
}
```

```output
first 1, then 3 more
```

## Summary

- Patterns appear in `match`, `if let`, `while let`, `let else`, `let`, `for`
  and parameters.
- `let`, `for` and parameters need patterns that cannot fail.
- Literals, ranges, `|`, guards, destructuring, `_`, `..` and `name @ pattern` cover the rest.
