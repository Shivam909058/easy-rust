# Strings

Text looks like a list of characters, but it is not quite one. A `str` in RT is
Rust's `String`: a growable sequence of bytes in the UTF-8 encoding. That one
fact explains almost everything about how strings behave.

## Creating and growing strings

A `var` initialized from a literal is a string you can grow:

```rt
fn main() {
    var greeting = "Hello"
    greeting.push(',')
    greeting.push_str(" wor")
    greeting += "ld"
    print(greeting)
}
```

```output
Hello, world
```

`push` adds one `char`, `push_str` and `+=` add text.

For the empty string, write `var s = ""`. To turn another value into a string,
use `str(x)`.

## Joining strings

Interpolation is the clearest way to build a string from parts. `+` also works
when the left side is a `str`:

```rt
fn main() {
    let first: str = "Grace"
    let last: str = "Hopper"
    let a = "{first} {last}"
    let b = first + " " + last
    print(a)
    print(b)
    print(first)
}
```

```output
Grace Hopper
Grace Hopper
Grace
```

In Rust, `first + " " + last` would take `first` away and you would have to
borrow `last` by hand. RT writes the `&` and the clone for you, so `first` is
still usable.

## You cannot index a string

`s[0]` is not allowed. In UTF-8, a character takes between one and four bytes,
so "the first byte" and "the first character" are different things:

```rt
fn main() {
    let word: str = "héllo"
    print("bytes: {word.len()}")
    print("characters: {word.chars().count()}")
}
```

```output
bytes: 6
characters: 5
```

`len` counts bytes. Say which you mean: `chars()` for characters, `bytes()` for
bytes.

```rt
fn main() {
    let word: str = "né"
    for c in word.chars() {
        print(c)
    }
    for b in word.bytes() {
        print(b)
    }
    print(word.chars().nth(1))
}
```

```output
n
é
110
195
169
Some('é')
```

## Slicing

You can take a slice with a byte range. The range must fall on character
boundaries, or the program stops:

```rt
fn main() {
    let word: str = "héllo"
    print(word[..1])
    print(word[3..])
}
```

```output
h
llo
```

```rt,should_panic
fn main() {
    let word: str = "héllo"
    print(word[..2])
}
```

Byte 2 is in the middle of `é`. Prefer ranges you got from a method such as
`find`, which always returns a boundary.

## Useful methods

These are Rust's string methods, ready to use:

```rt
fn main() {
    let line: str = "  name = Ada Lovelace  "
    let clean = line.trim()
    print(clean.to_uppercase())
    print(clean.contains("Ada"), clean.starts_with("name"))
    print(clean.replace("Ada", "Augusta"))

    if let Some((key, value)) = clean.split_once('=') {
        print("[{key.trim()}] [{value.trim()}]")
    }
    for word in clean.split_whitespace() {
        print(word)
    }
}
```

```output
NAME = ADA LOVELACE
true true
name = Augusta Lovelace
[name] [Ada Lovelace]
name
=
Ada
Lovelace
```

## str as a parameter

A parameter of type `str` accepts a literal or a `str` variable, and the caller
keeps the variable. A `ref s: str` parameter only reads the text and never
copies it; it is Rust's `&str`.

```rt
fn shout(ref text: str) -> str {
    "{text.to_uppercase()}!"
}

fn main() {
    let word: str = "go"
    print(shout(ref word))
    print(word)
}
```

```output
GO!
go
```

Strings are more detailed than in many languages because RT, like Rust, does
not hide that text has an encoding. The reward is that non-English text and
emoji cannot be silently cut in half.
