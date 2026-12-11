# Functions

Functions are everywhere in RT code. You have already met the most important
one, `main`, where every program starts. This section shows how to write your
own: how to give them parameters, how they return values, and what separates a
statement from an expression.

You declare a function with `fn`, a name, parentheses and a body in braces. RT
uses `snake_case` for function names, with lowercase words joined by
underscores. A function can be defined before or after the code that calls it,
so `main` can come first and the helpers below it:

```rt
fn main() {
    another_function(5)
    print_labeled_measurement(5, 'h')
    let who: str = "Grace"
    greet("Ada")
    greet(who)
}

fn another_function(x: int) {
    print("The value of x is: {x}")
}

fn print_labeled_measurement(value: int, unit_label: char) {
    print("The measurement is: {value}{unit_label}")
}

fn greet(name: str) {
    print("Hello, {name}!")
}
```

```output
The value of x is: 5
The measurement is: 5h
Hello, Ada!
Hello, Grace!
```

## Parameters

*Parameters* are variables listed in the function's signature. When you call
the function, you give it *arguments* to fill them. You must write the type of
every parameter. A signature is the contract between a function and its
callers, so the compiler wants it written down, and so does the next reader.

Separate several parameters with commas, as `print_labeled_measurement` does.
A parameter of type `str` accepts both text written in the code, as in
`greet("Ada")`, and a `str` variable, as in `greet(who)`.

A function gets its own copy of every argument, which is the rule of
[Chapter 4](ch04-02-values-moves-copies.md): changing a parameter can never
affect the variable you passed. Parameters are fixed like `let` variables, so
assigning to one is an error. If the function needs to change its own copy, mark
the parameter `var`:

```rt
fn double(var n: int) -> int {
    n *= 2
    n
}

fn main() {
    let x = 21
    print(double(x), x)
}
```

```output
42 21
```

`double` changed its `n` to 42, and the caller's `x` is still 21. When a
function should change the caller's variable, or should read a big value
without copying it, a parameter is marked `mut` or `ref` instead.
[Borrowing: ref and mut](ch04-03-borrowing.md) covers both.

## Statements and expressions

The body of a function is a list of *statements*, and it can end in an
*expression*. The two differ in one way: an expression produces a value, and a
statement does not.

`let y = 6` is a statement, and so is the assignment `x += 1`. Because a
statement produces no value, there is nothing for a variable to hold, and you
cannot write `let x = (let y = 6)`. In some languages, such as C, an assignment is an
expression, and `x = y = 6` gives both variables the value 6. In RT it does not.

Expressions are everything else that has a value: arithmetic such as `5 + 6`, a
call to a function, a `match`, and `if`, which the next section covers. The
`label` function at the start of the chapter is a single `if` expression.

RT lines do not end in semicolons, so the rule is easy to state: each line is a
statement, and the *last line* of a function body is its value, if the function
declares a return type.

## Functions with return values

A function declares the type it returns after an arrow, `->`. Its return value
is the value of the last line of its body:

```rt
fn five() -> int {
    5
}

fn plus_one(x: int) -> int {
    x + 1
}

fn main() {
    let x = five()
    let y = plus_one(x)
    print("The value of x is: {x}")
    print("The value of y is: {y}")
}
```

```output
The value of x is: 5
The value of y is: 6
```

`five` has no parameters, and its body is the single expression `5`. `plus_one`
returns `x + 1`.

RT does not need semicolons, but you may still type one out of habit, or paste
Rust code that has them. A semicolon after the last line turns the expression
into a statement, and the function no longer has a value to return:

```rt,compile_fail
fn main() {
    let x = plus_one(5)
    print("The value of x is: {x}")
}

fn plus_one(x: int) -> int {
    x + 1;
}
```

```text
error[E0308]: mismatched types
  --> src/main.rt:6
  |
6 | fn plus_one(x: int) -> int {
  | ^ expected `i64`, found `()`
  = note: implicitly returns `()` as its body has no tail or `return` expression (src/main.rt:6)
  = help: remove this semicolon to return this value (src/main.rt:7)
```

The `()` in the message is the *unit* value, which means "nothing". It is what a
function returns when its body has no final value. The `help` line tells you
the fix.

To leave a function early, use `return`. To return several values, return a
tuple and take it apart at the call:

```rt
fn min_max(values: list[int]) -> (int, int) {
    var lo = values[0]
    var hi = values[0]
    for v in values {
        if v < lo {
            lo = v
        }
        if v > hi {
            hi = v
        }
    }
    (lo, hi)
}

fn factorial(n: int) -> int {
    if n <= 1 {
        return 1
    }
    n * factorial(n - 1)
}

fn main() {
    let (lo, hi) = min_max([4, 9, 2, 7])
    print("lo = {lo}, hi = {hi}")
    print(factorial(10))
}
```

```output
lo = 2, hi = 9
3628800
```

`factorial` also shows that a function can call itself. That is *recursion*,
and each call gets its own `n`.

A function with no `->` returns unit. If its last line has a value, as in a
body that ends with a call to a function that returns something, the value is
thrown away.
