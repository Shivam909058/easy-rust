# Advanced Functions and Closures

[Closures](ch13-01-closures.md) showed how to pass behavior around. Here are the
two remaining pieces: passing named functions, and returning closures.

## Function pointers

The type `fn(int) -> int` accepts a function by name:

```rt
fn add_one(x: int) -> int {
    x + 1
}

fn twice(f: fn(int) -> int, value: int) -> int {
    f(f(value))
}

fn main() {
    print(twice(add_one, 5))
    print(twice(|x| x * 10, 5))
}
```

```output
7
500
```

As a parameter type, RT writes `fn(int) -> int` as `impl Fn(int) -> int`, so
both functions and closures are accepted. Elsewhere (a struct field, a list
element, a return type) it stays Rust's function pointer `fn(i64) -> i64`,
which holds only functions and closures that capture nothing.

Methods and constructors are functions too, so you can pass them to iterator
adapters. Use `.` where Rust writes `::`:

```rt
enum Status {
    Value(int)
    Stop
}

fn main() {
    let words: list[str] = [1, 2, 3].iter().map(ToString.to_string).collect()
    print(words)
    let statuses: list[Status] = (1..4).map(Status.Value).collect()
    print(statuses)
}
```

```output
["1", "2", "3"]
[Value(1), Value(2), Value(3)]
```

RT's built-ins such as `str(x)` are not functions and cannot be passed by
name; write `|x| str(x)`.

## Returning closures

Every closure has its own unnamed type. When a function returns one closure,
write `impl Fn(..)`:

```rt
fn adder(n: int) -> impl Fn(int) -> int {
    move |x| x + n
}

fn main() {
    let add_ten = adder(10)
    print(add_ten(1))
}
```

```output
11
```

`move` makes the closure own `n`, which would otherwise disappear when `adder`
returns.

When different branches return different closures, or you want to store several
of them in one list, put each in a `Box<dyn Fn(..)>`:

```rt
fn scaler(double: bool) -> Box<dyn Fn(int) -> int> {
    if double {
        Box.new(|x| x * 2)
    } else {
        Box.new(|x| x)
    }
}

fn main() {
    let steps = [scaler(true), scaler(false), Box.new(|x| x + 100)]
    var n = 5
    for step in steps {
        n = step(n)
    }
    print(n)
}
```

```output
110
```

## Summary

`fn(A) -> B` accepts functions (and, as a parameter, closures). Return one
closure as `impl Fn`, and choose between several with `Box<dyn Fn>`.
