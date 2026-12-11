# Comments

Programmers want their code to be easy to understand, but code cannot always
say everything. *Comments* are notes for the people who read it, and one of
those people is you, a few weeks from now. The compiler ignores them. RT has
three kinds.

## Line and block comments

A line comment starts with `//` and runs to the end of the line. It can sit on
its own line or after some code. A block comment starts with `/*` and ends with
`*/`, and it can span several lines. Unlike in C, block comments nest:

```rt
// A line comment sits on its own line...
fn main() {
    let side = 4 // ...or at the end of a line of code
    /* A block comment can span
       several lines, and /* even nest */ inside itself. */
    let area = side * side
    print("a square with side {side} has area {area}")
}
```

```output
a square with side 4 has area 16
```

Nesting means you can put `/* ... */` around a stretch of code that already
contains block comments, for instance while debugging. Most RT code uses `//`
for everything else, even for notes that run over several lines, with `//` at
the start of each line.

Comment markers inside a string are part of the string: printing the text
`see https://example.com` shows the whole address, slashes included.

## Documentation comments

The third kind, `///` with three slashes, documents code. Put it directly above
a function, struct, field, enum variant or other item, and it becomes part of
that item's documentation. Write the text in Markdown:

```rt
/// A rectangle with a width and a height.
struct Rectangle {
    /// The horizontal size.
    width: int
    /// The vertical size.
    height: int
}

/// Returns the area of a rectangle.
///
/// The area is `width * height`, so a very large rectangle can overflow
/// an `int`.
fn area(rect: Rectangle) -> int {
    rect.width * rect.height
}

fn main() {
    let rect = Rectangle(width: 3, height: 4)
    print(area(rect))
}
```

```output
12
```

The program runs like any other. Behind the scenes, `rt` turns each `///` line
into a Rust `#[doc = "..."]` attribute, which is what Rust's own `///` stands
for:

```rust
#[derive(Debug, Clone, PartialEq)]
#[doc = "A rectangle with a width and a height."]
pub struct Rectangle {
    #[doc = "The horizontal size."]
    pub width: i64,
    #[doc = "The vertical size."]
    pub height: i64,
}
#[doc = "Returns the area of a rectangle."]
#[doc = ""]
#[doc = "The area is `width * height`, so a very large rectangle can overflow"]
#[doc = "an `int`."]
pub fn area(rect: Rectangle) -> i64 {
    rect.width * rect.height
}
```

To read the documentation as a web page, ask `cargo` to build it from the
generated project in `.rt`:

```console
$ cargo doc --no-deps --open --manifest-path .rt/Cargo.toml
```

The page lists `Rectangle` and `area` with your text, in the same format as the
documentation for Rust's standard library. Doc comments belong above items. Inside
a function body, use `//`.

## What to write

Comments should explain *why*, not *what*. The code already says what it does,
and a comment that repeats it only adds something to keep up to date. A comment
earns its place by saying what the code cannot: the reason for a number, a
trap that is easy to fall into, the behavior of something outside your code.

```rt
fn main() {
    var attempts = 0
    attempts += 1 // adds one to attempts

    // The service drops the first request after a restart, so allow one retry.
    let max_attempts = 2
    print("attempt {attempts} of {max_attempts}")
}
```

```output
attempt 1 of 2
```

The first comment repeats the code, and the code is clearer without it. The
second explains why the number is 2, which nobody could work out from the code
alone.
