# Control Flow

Running some code only if a condition holds, and running some code over and
over, are the basic tools for deciding what a program does. RT's tools for this
are `if` expressions and loops.

## if expressions

An `if` runs a block of code when a condition is true, and can have an `else`
for when it is not. Conditions need no parentheses, and the braces are
required. You can chain conditions with `else if`:

```rt
fn main() {
    let number = 6
    if number % 4 == 0 {
        print("number is divisible by 4")
    } else if number % 3 == 0 {
        print("number is divisible by 3")
    } else if number % 2 == 0 {
        print("number is divisible by 2")
    } else {
        print("number is not divisible by 4, 3, or 2")
    }
}
```

```output
number is divisible by 3
```

RT checks the conditions from the top and runs the block of the first one that
is true. The program above finds that 6 is divisible by 3 and never looks at
the check for 2, even though that one is also true.

The condition must be a `bool`. RT does not treat numbers, text or empty lists
as true or false, as some languages do:

```rt,compile_fail
fn main() {
    let number = 3
    if number {
        print("number was three")
    }
}
```

```text
error[E0308]: mismatched types
  --> src/main.rt:3
  |
3 |     if number {
  |     ^ expected `bool`, found integer
```

Write the comparison you mean, `if number != 0`. To combine conditions, use
`and`, `or` and `not`.

### Using if in a let

`if` is an expression, so it has a value, and you can use it on the right side
of a `let`:

```rt
fn main() {
    let condition = true
    let number = if condition { 5 } else { 6 }
    print("The value of number is: {number}")
    let label = if number % 2 == 0 { "even" } else { "odd" }
    print("{number} is {label}")
}
```

```output
The value of number is: 5
5 is odd
```

Each branch of the `if` is an expression, and the value of the whole `if` is
the value of the branch that ran. Both branches must have the same type,
because the variable has one type that the compiler must know before running
anything:

```rt,compile_fail
fn main() {
    let condition = true
    let number = if condition { 5 } else { "six" }
    print(number)
}
```

```text
error[E0308]: `if` and `else` have incompatible types
  --> src/main.rt:3
  |
3 |     let number = if condition { 5 } else { "six" }
  |     ^ expected integer, found `&str`
  = note: expected because of this (src/main.rt:3)
  = note: `if` and `else` have incompatible types (src/main.rt:3)
```

### Choosing among many cases with match

A long chain of `else if` that compares one value against several options is
easier to read as a `match`:

```rt
fn describe(code: int) -> str {
    match code {
        200 => "ok"
        301 | 302 => "redirect"
        400..=499 => "client error"
        _ => "other"
    }
}

fn main() {
    print(describe(302), describe(404), describe(999))
}
```

```output
redirect client error other
```

Each arm has a pattern, then `=>`, then a value. `301 | 302` matches either
number, `400..=499` matches a range, and `_` matches anything that is left.
`match` is also an expression. [Chapter 6](ch06-02-match.md) covers it fully.

## Repetition with loops

Running the same code more than once is common, and RT has three kinds of loop:
`loop`, `while` and `for`.

### Repeating with loop

`loop` runs a block forever, until you stop it. Press Ctrl-C to stop a program
that is stuck in one. Inside a loop, `break` ends the loop, and `continue`
skips the rest of the current turn and starts the next:

```rt
fn main() {
    var count = 0
    loop {
        count += 1
        if count == 3 {
            continue
        }
        print("count is {count}")
        if count == 5 {
            break
        }
    }
}
```

```output
count is 1
count is 2
count is 4
count is 5
```

Turn 3 hits `continue`, so it prints nothing. Turn 5 prints, then hits `break`.

### Returning values from loops

One use of `loop` is to try something until it works. If you write a value after
`break`, the loop produces it, so you can keep it in a variable:

```rt
fn main() {
    var counter = 0
    let result = loop {
        counter += 1
        if counter == 10 {
            break counter * 2
        }
    }
    print("The result is {result}")
}
```

```output
The result is 20
```

### Loop labels

When loops are nested, `break` and `continue` apply to the innermost one. Give a
loop a label, a name that starts with a single quote, to aim at an outer loop:

```rt
fn main() {
    var count = 0
    'counting_up: loop {
        print("count = {count}")
        var remaining = 10
        loop {
            print("remaining = {remaining}")
            if remaining == 9 {
                break
            }
            if count == 2 {
                break 'counting_up
            }
            remaining -= 1
        }
        count += 1
    }
    print("End count = {count}")
}
```

```output
count = 0
remaining = 10
remaining = 9
count = 1
remaining = 10
remaining = 9
count = 2
remaining = 10
End count = 2
```

The inner `break` ends only the inner loop. `break 'counting_up` ends the outer
one, which is why the program stops while `count` is 2.

### Looping with while

A `while` loop checks a condition before each turn, runs the body if it is
true, and stops when it is false. That covers most uses where you would
otherwise combine `loop`, `if` and `break`:

```rt
fn main() {
    var number = 3
    while number != 0 {
        print("{number}!")
        number -= 1
    }
    print("LIFTOFF!!!")
}
```

```output
3!
2!
1!
LIFTOFF!!!
```

You can also use `while` to walk over a list by index:

```rt
fn main() {
    let a = [10, 20, 30, 40, 50]
    var index: int = 0
    while index < a.len() {
        print("the value is: {a[index]}")
        index += 1
    }
}
```

```output
the value is: 10
the value is: 20
the value is: 30
the value is: 40
the value is: 50
```

It works, but it is easy to get wrong. If the condition said `index <= a.len()`,
the last turn would read past the end of the list, and the program would panic.
A `for` loop cannot make that mistake.

### Looping through a collection with for

A `for` loop runs its body once for each item of a list or any other
collection:

```rt
fn main() {
    let names = ["Ana", "Bo", "Cy"]
    for name in names.iter() {
        print("hello, {name}")
    }
    for (i, name) in names.iter().enumerate() {
        print("{i}: {name}")
    }
    var total = 0
    for i in 1..=5 {
        total += i
    }
    print("1 + 2 + 3 + 4 + 5 = {total}")
}
```

```output
hello, Ana
hello, Bo
hello, Cy
0: Ana
1: Bo
2: Cy
1 + 2 + 3 + 4 + 5 = 15
```

`names.iter()` walks the list without copying it. Writing `for name in names`
also works, but it hands the list over to the loop, so if you use `names`
again afterwards, RT copies the whole list first
([Chapter 4](ch04-02-values-moves-copies.md) explains why). `.enumerate()` adds
the position of each item.

A `for` loop cannot run past the end, so it is the safest and the most common
loop in RT. To repeat something a number of times, loop over a *range*. `a..b`
runs from `a` up to, but not including, `b`, and `a..=b` includes `b`. Methods
adjust ranges: `.rev()` runs them backward and `.step_by(n)` skips:

```rt
fn main() {
    for n in (1..4).rev() {
        print("{n}!")
    }
    print("LIFTOFF!!!")
    for n in (0..10).step_by(3) {
        print(n)
    }
}
```

```output
3!
2!
1!
LIFTOFF!!!
0
3
6
9
```

The parentheses around the range are needed so that the method applies to the
whole range.

## Summary

You made it through the basics. In this chapter you met:

- `let` for variables that stay put, `var` for ones that change, `const` for
  values known at compile time, and shadowing to reuse a name;
- the scalar types `int`, `float`, `bool`, `char` and the text type `str`, the
  compound types tuple and list, and `int()`, `float()`, `str()` and `as` for
  converting between types;
- functions with typed parameters, a last-line return value and early `return`;
- `//`, `/* */` and `///` comments;
- `if` as a statement and as an expression, and the loops `loop`, `while` and
  `for`, with labels and values from `break`.

To practice, try writing these programs:

- Convert temperatures between Fahrenheit and Celsius.
- Print the nth Fibonacci number.
- Print the lyrics of "The Twelve Days of Christmas", using a loop to keep the
  repetition out of the code.

Next comes the chapter that sets RT apart from other languages.
[Chapter 4](ch04-00-ownership.md) explains how RT moves and copies values, and
how to share them without copying.
