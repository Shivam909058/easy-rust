# An Example Program Using Structs

To see why structs are worth defining, let's write a small program and improve
it step by step. The program computes how many pixels a screen has: its width
times its height. We start with two loose variables, group them in a tuple, and
end with a struct.

## Separate variables

```rt
fn pixels(width: int, height: int) -> int {
    width * height
}

fn main() {
    let width = 1920
    let height = 1080
    print("The screen has {pixels(width, height)} pixels.")
}
```

```output
The screen has 2073600 pixels.
```

This works, but nothing in the code says that `width` and `height` describe the
same screen. `pixels` takes two unrelated numbers. Add a second screen and you
have four loose variables, and passing the width of one with the height of the
other is an easy mistake that the compiler cannot catch.

## Refactoring with a tuple

A tuple groups the two numbers into one value:

```rt
fn pixels(size: (int, int)) -> int {
    size.0 * size.1
}

fn main() {
    let screen = (1920, 1080)
    print("The screen has {pixels(screen)} pixels.")
}
```

```output
The screen has 2073600 pixels.
```

Better: the function takes one argument, and the two numbers travel together.
But we lost the names. Is `size.0` the width or the height? For an area it
doesn't matter, but as soon as we want to draw the screen, it does, and every
reader has to remember the convention.

## Refactoring with a struct

A struct gives the group a name and gives each part a name:

```rt
struct Rectangle {
    width: int
    height: int
}

fn area(rect: Rectangle) -> int {
    rect.width * rect.height
}

fn main() {
    let screen = Rectangle(width: 1920, height: 1080)
    print("The screen has {area(screen)} pixels.")
}
```

```output
The screen has 2073600 pixels.
```

Now the signature of `area` says exactly what it computes: the area of a
rectangle. The body reads `rect.width * rect.height`, and `screen` is clearly
1920 wide and 1080 high.

What happens to `screen` when we pass it to `area`? Following the rules of
[Chapter 4](ch04-02-values-moves-copies.md), `area` gets its own copy. Here the
call is the last use of `screen`, so RT moves it in and nothing is copied. If
`main` used `screen` afterwards, RT would copy it, which for two numbers costs
nothing.

For a function that only reads a struct, you can also say so with `ref`. Then
nothing is ever copied, however big the struct grows and however often you call
the function:

```rt
struct Rectangle {
    width: int
    height: int
}

fn area(ref rect: Rectangle) -> int {
    rect.width * rect.height
}

fn main() {
    let screen = Rectangle(width: 1920, height: 1080)
    let phone = Rectangle(width: 1170, height: 2532)
    print("screen: {area(ref screen)} pixels")
    print("phone: {area(ref phone)} pixels")
    print(screen)
    print("{phone:#?}")
}
```

```output
screen: 2073600 pixels
phone: 2962440 pixels
Rectangle { width: 1920, height: 1080 }
Rectangle {
    width: 1170,
    height: 2532,
}
```

## Printing for debugging

The last two lines of that program printed whole rectangles. In Rust, a struct
can't be printed until you add `#[derive(Debug)]` to it; RT adds `Debug` to
every struct for you, so `print(screen)` and `"{phone:#?}"` work right away.

While you work on a program, RT's `dbg` is often handier than `print`. It
writes the file, the line, the expression and its value to standard error, and
then gives the value back, so you can wrap it around any expression:

```rt
struct Rectangle {
    width: int
    height: int
}

fn main() {
    let scale = 2
    let rect = Rectangle(width: dbg(960 * scale), height: 1080)
    dbg(&rect)
    print(rect.width * rect.height)
}
```

```output
2073600
```

The program's normal output is the single number. On standard error, `dbg`
showed where each value came from (the line numbers are from a project's
`src/main.rt`):

```text
[src/main.rt:8] 960 * scale = 1920
[src/main.rt:9] &rect = Rectangle {
    width: 1920,
    height: 1080,
}
```

`dbg` is Rust's `dbg!` macro, which takes the value you give it and hands it
back. RT doesn't copy values for it, so `dbg(rect)` would give the rectangle
away and the `print` on the next line would no longer compile. Writing
`dbg(&rect)` uses Rust's `&` to let `dbg` look at `rect` without taking it.

## Moving the function into the struct

`area` only makes sense for rectangles, yet it is a free-standing function that
anyone has to know about. The next step is to make it part of `Rectangle`
itself, as a *method*, so you can write `screen.area()`. That is the subject of
the [next section](ch05-03-methods.md).
