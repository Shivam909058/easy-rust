# Slices

A *slice* is a view of a run of elements inside a list, or of a run of
characters inside a text. Looking at the second and third scores of a list, or
the first word of a sentence, doesn't require a new list or a new text: a slice
points at the part you want, inside the value that already exists.

This section shows how to write slices in RT, what RT does when you only read
a slice and when you keep one, and the one place where Rust's borrowing rules
can still show through.

## Slicing a list

Put a range in the square brackets instead of a single index:

```rt
fn main() {
    let xs = [10, 20, 30, 40, 50]
    print(xs[1..3])
    print(xs[..2], xs[3..], xs[1..=3], xs[..])
}
```

```output
[20, 30]
[10, 20] [40, 50] [20, 30, 40] [10, 20, 30, 40, 50]
```

The range works like ranges in `for` loops: the start is included and the end
is not, so `xs[1..3]` is the elements at positions 1 and 2. `..=` includes the
end. Leave out the start to begin at 0, leave out the end to go to the last
element, and leave out both to get the whole list. A range that goes past the
end of the list stops the program with a panic, like an index that is out of
bounds.

## Slicing text

Text slices use the same syntax:

```rt
fn main() {
    let text: str = "hello world"
    print(text[0..5])
    print(text[6..])
}
```

```output
hello
world
```

The positions count *bytes*, not characters. Text is stored as UTF-8, where
English letters take one byte each but many other characters take two to four.
A slice must start and end between whole characters, or the program stops:

```rt,should_panic
fn main() {
    let city: str = "Zürich"
    print(city[0..1])
    print(city[0..2])
}
```

```output
Z
```

The second slice would cut the two-byte `ü` in half, and the program stops
with:

```text
end byte index 2 is not a char boundary; it is inside 'ü' (bytes 1..3) of `Zürich`
```

Byte slices are fast and fine for text you know is ASCII, or for positions you
got from a search such as `find`. To work with characters, use `chars()`:

```rt
fn main() {
    let city: str = "Zürich"
    let first_two: str = city.chars().take(2).collect()
    print(first_two, city.len(), city.chars().count())
}
```

```output
Zü 7 6
```

`len()` is the size in bytes (7); counting `chars()` gives the number of
characters (6). [Strings](ch08-02-strings.md) covers text in depth.

## Reading a slice copies nothing

When you only *read* a slice, RT borrows it from the original. Printing it,
asking for its length, calling a method on it or walking it with `.iter()` all
work in place:

```rt
fn main() {
    let xs = [10, 20, 30, 40, 50]
    let text: str = "hello world"
    print(xs[1..4].len(), text[..5].to_uppercase())
    for x in xs[3..].iter() {
        print(x)
    }
}
```

```output
3 HELLO
40
50
```

```rust
    println!("{} {}", xs[1..4].len(), (&&crate::__rt::Show(&text[..5].to_uppercase())).rt_fmt());
    for x in xs[3..].iter() {
        println!("{}", (&&crate::__rt::Show(&x)).rt_fmt());
    }
```

(`crate::__rt::Show` is RT's printing helper: it prints a value with `Display`
when the type has it and with `Debug` otherwise.)

## Keeping a slice makes a copy

When you *hand a slice over*, storing it in a variable, passing it as an
ordinary argument, putting it in a list or returning it, RT turns it into an
owned value with `.to_owned()`: a list slice becomes a new `list`, a text slice
becomes a new `str`.

```rt
fn main() {
    let xs = [10, 20, 30, 40, 50]
    let middle = xs[1..4]
    let text: str = "hello world"
    let hello = text[..5]
    print(middle, hello)
}
```

```output
[20, 30, 40] hello
```

```rust
    let middle = xs[1..4].to_owned();
    // ...
    let hello = text[..5].to_owned();
```

This is the same rule as everywhere else in RT: what you keep is your own. The
copy of `middle` doesn't depend on `xs`, so `xs` can change or go away while
`middle` stays valid.

The same applies to `for x in xs[1..3]`, which hands the slice to the loop and
so copies it first. Write `for x in xs[1..3].iter()` to walk it in place.

| You write | RT generates | Copies? |
|---|---|---|
| `print(xs[1..3])`, `xs[1..3].len()` | `&xs[1..3]`, `xs[1..3].len()` | no |
| `for x in xs[1..3].iter()` | `xs[1..3].iter()` | no |
| `f(ref xs[1..3])` | `f(&&xs[1..3])` | no |
| `let part = xs[1..3]` | `xs[1..3].to_owned()` | yes |
| `f(xs[1..3])`, `return xs[1..3]` | `xs[1..3].to_owned()` | yes |
| `for x in xs[1..3]` | `xs[1..3].to_owned()` | yes |

## Slices as parameters

A `ref` list parameter is a slice reference (`&[T]` in Rust), and a `ref` text
parameter is a text slice (`&str`). So a function that takes `ref` accepts a
whole value or a slice of one, and neither is copied:

```rt
fn sum(ref xs: list[int]) -> int {
    var s = 0
    for x in xs {
        s += x
    }
    s
}

fn main() {
    let xs = [10, 20, 30, 40, 50]
    print(sum(ref xs), sum(ref xs[3..]))
}
```

```output
150 90
```

This is the most efficient way to work with part of a big list in RT: the
function reads the caller's elements directly.

## Returning a slice of the input

A classic exercise is a function that returns the first word of a sentence. In
Rust, it returns a `&str` that points into the sentence. That is efficient, but
it ties the word to the sentence, so the borrow checker stops you from changing
the sentence while you still use the word:

```rust
fn first_word(text: &str) -> &str {
    text.split(' ').next().unwrap_or("")
}

fn main() {
    let mut sentence = String::from("good morning");
    let word = first_word(&sentence);
    sentence.clear();
    println!("{word}");
}
```

```text
error[E0502]: cannot borrow `sentence` as mutable because it is also borrowed as immutable
 --> src/main.rs:8:5
  |
7 |     let word = first_word(&sentence);
  |                           --------- immutable borrow occurs here
8 |     sentence.clear();
  |     ^^^^^^^^^^^^^^^^ mutable borrow occurs here
9 |     println!("{word}");
  |                ---- immutable borrow later used here
```

Rust is right to refuse: after `clear()`, the word would point at text that no
longer exists. RT avoids the problem differently. The function returns a `str`,
so the slice it returns is handed over and becomes a copy:

```rt
fn first_word(ref text: str) -> str {
    for (i, b) in text.bytes().enumerate() {
        if b == b' ' {
            return text[..i]
        }
    }
    text
}

fn main() {
    var sentence: str = "good morning"
    let word = first_word(ref sentence)
    sentence.clear()
    print("word: {word}, sentence: '{sentence}'")
}
```

```output
word: good, sentence: ''
```

```rust
pub fn first_word(text: &str) -> String {
    for (i, b) in text.bytes().enumerate() {
        if b == b' ' {
            return text[..i].to_owned();
        }
    }
    text.to_owned()
}
```

The function still reads the sentence without copying it (`ref`), and only the
word it returns is copied. The word is independent of the sentence, so
clearing the sentence is fine.

## Views returned by methods

Some Rust methods also return a view into the value they are called on:
`trim()` returns a slice of the text, `split()` and `lines()` produce slices,
`iter()` walks a list in place, and `first()`, `last()` and `get()` return
references to an element. A view borrows the original, so the original has to
stay alive while the view is used.

RT knows these common views. When you keep one in a variable and then give the
original away before you are done with the view, RT gives away a copy and keeps
the original for the view:

```rt
fn archive(text: str) {
    print("archived {text.len()} bytes")
}

fn main() {
    let line: str = "  hello  "
    let trimmed = line.trim()
    archive(line)
    print("[{trimmed}]")
}
```

```output
archived 9 bytes
[hello]
```

`archive(line)` gets its own copy of `line`, because `trimmed`, a view into
`line`, is used afterwards.

RT recognizes the views of the standard library: `trim`, `split`, `lines`,
`chars`, `iter`, `first`, `last`, `get`, `keys`, `values`, `lock` and similar.
A method from another crate that returns a view isn't on that list. If you keep
such a view and then give the original away, Rust stops you with
`error[E0505]: cannot move out of ... because it is borrowed`. The fix is the
same as in Rust: keep your own copy of the view, with `.to_string()` for text
or `.to_vec()` for a list slice, or use the view before giving the original
away:

```rt
fn archive(text: str) {
    print("archived {text.len()} bytes")
}

fn main() {
    let line: str = "  hello  "
    let trimmed = line.trim().to_string()
    archive(line)
    print("[{trimmed}]")
}
```

```output
archived 9 bytes
[hello]
```

Slices are views, and views borrow. RT copies the slices you write with `[..]`
whenever you keep them; for views made by methods, you decide when to make the
copy.
