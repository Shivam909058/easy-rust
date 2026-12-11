# Data Types

Every value in RT has a type, which tells the compiler what kind of data it is
and what you can do with it. RT is *statically typed*: the compiler must know
the type of every variable before the program runs. Usually it works the type
out from the value, so you rarely write one. When several types would fit, you
have to say which. Parsing text is the classic case:

```rt,compile_fail
fn main() {
    let guess = "42".parse().unwrap()
    print(guess)
}
```

```text
error[E0284]: type annotations needed
  --> src/main.rt:2
  |
2 |     let guess = "42".parse().unwrap()
  = note: type must be known at this point (src/main.rt:2)
  = note: cannot satisfy `<_ as FromStr>::Err == _`
  = help: consider giving `guess` an explicit type (src/main.rt:2)
```

Text can be parsed into an integer, a float, a boolean and many other types,
and nothing here says which one you want. Writing `let guess: int = ...` fixes
it. This section covers the types you will use, in two groups: *scalar* types
hold one value, and *compound* types hold several.

## Scalar types

### Integers

An integer is a number without a fractional part. RT's everyday integer type is
`int`, a signed 64-bit number, which holds values from `int.MIN` to `int.MAX`
(about plus and minus 9.2 quintillion). When you need a different size, every
Rust integer type works too:

| Length | Signed | Unsigned |
|---|---|---|
| 8 bits | `i8` | `u8` (also written `byte`) |
| 16 bits | `i16` | `u16` |
| 32 bits | `i32` | `u32` |
| 64 bits | `i64` (the same as `int`) | `u64` |
| 128 bits | `i128` | `u128` |
| the machine's word | `isize` | `usize` |

Signed types can be negative, and unsigned types start at zero. Use `int`
unless you have a reason not to, such as a file format or a protocol that fixes
the size. Lengths and indexes use `usize`, and RT converts your `int`s for you
where you use them as indexes or compare them with lengths.

You can write integer literals in several forms:

```rt
fn main() {
    let decimal = 98_222
    let hex = 0xff
    let octal = 0o77
    let binary = 0b1111_0000
    let letter_a = b'A'
    let big: int = 3_000_000_000
    print(decimal, hex, octal, binary, letter_a, big)
}
```

```output
98222 255 63 240 65 3000000000
```

Underscores are ignored, so use them to make long numbers readable. `b'A'` is
the byte value of the letter A.

A literal such as `98_222` has no type of its own. It takes the type that the
code around it needs, `int` when you pass it to a function that wants an `int`.
When nothing decides, Rust picks `i32`, a 32-bit integer, and a number that is
too big for it is an error:

```rt,compile_fail
fn main() {
    let big = 3_000_000_000
    print(big)
}
```

```text
error[overflowing_literals]: literal out of range for `i32`
  --> src/main.rt:2
  |
2 |     let big = 3_000_000_000
  = note: the literal `3_000_000_000` does not fit into the type `i32` whose range is `-2147483648..=2147483647`
  = help: consider using the type `u32` instead
  = note: `#[deny(overflowing_literals)]` on by default
```

The fix is the annotation from the program above, `let big: int = 3_000_000_000`.
The same rule explains why calling a method on a number, such as `n.pow(2)`,
needs a typed variable: `let n: int = 5`.

#### Integer overflow

A `u8` holds 0 to 255. What happens when a calculation produces 256? In a debug
build, the program panics:

```rt,should_panic
fn add_one(x: u8) -> u8 {
    x + 1
}

fn main() {
    print(add_one(255))
}
```

```text
thread 'main' (313699) panicked at src/main.rt:2:
attempt to add with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

In a release build (`rt build --release`) the check is off, and the result
silently wraps around to 0. Do not rely on either behavior. When overflow can
happen, say what you want with one of these methods:

```rt
fn main() {
    let x: u8 = 250
    print(x.wrapping_add(10))
    print(x.checked_add(10))
    print(x.checked_add(5))
    print(x.saturating_add(10))
    print(x.overflowing_add(10))
}
```

```output
4
None
Some(255)
255
(4, true)
```

`wrapping_add` wraps around, `checked_add` returns `None` when the result does
not fit (and `Some(value)` when it does), `saturating_add` stops at the limit,
and `overflowing_add` returns the wrapped value and a flag. Each has siblings
for subtraction, multiplication and so on.

### Floating-point numbers

RT's decimal type is `float`, a 64-bit floating-point number. `f32` is the
32-bit version. A number with a decimal point is a `float` unless you say
otherwise:

```rt
fn main() {
    let x = 2.0
    let y: f32 = 3.0
    print(x * 2.0, y / 2.0)
    print("{x} {x:?} {x:.2}")
}
```

```output
4 1.5
2 2.0 2.00
```

`print` shows a whole-valued float without its `.0`. Add `:?` inside the braces
to see it, and `:.2` to pick the number of decimals.

### Numeric operations

The usual operators work: `+`, `-`, `*`, `/` and `%` for the remainder.

```rt
fn main() {
    let sum = 5 + 10
    let difference = 95.5 - 4.3
    let product = 4 * 30
    let quotient = 56.7 / 32.2
    let truncated = -5 / 3
    let remainder = 43 % 5
    print("{sum} {difference} {product} {quotient:.3} {truncated} {remainder}")
}
```

```output
15 91.2 120 1.761 -1 3
```

Dividing two integers gives an integer, with the fractional part cut off
toward zero: `7 / 2` is 3, and `-5 / 3` is -1. Dividing floats keeps the
fraction.

Arithmetic does not convert between number types on its own, so you cannot mix
an integer and a float:

```rt,compile_fail
fn main() {
    let count = 5
    let price = 2.5
    print(count * price)
}
```

```text
error[E0277]: cannot multiply `{integer}` by `{float}`
  --> src/main.rt:4
  |
4 |     print(count * price)
  |     ^ no implementation for `{integer} * {float}`
  = help: the trait `Mul<{float}>` is not implemented for `{integer}`
```

(The compiler goes on to list every type that can be multiplied; the list is
left out here.) Convert one side first, as the next section shows:
`float(count) * price`.

### Booleans and characters

A `bool` is `true` or `false`. Combine booleans with `and`, `or` and `not`;
`&&`, `||` and `!` work too. A `char` is a single character in single quotes.
It is a Unicode scalar value, so it holds far more than ASCII:

```rt
fn main() {
    let t = true
    let f: bool = false
    let z: char = 'ℤ'
    let kanji = '日'
    print(t and not f, t or f, z, kanji)
}
```

```output
true true ℤ 日
```

Single quotes make a `char` and double quotes make text, so `'a'` and `"a"` are
different types.

### Text

Text is the type `str`, written in double quotes. A `str` can hold any amount of
text and can be joined, searched and sliced. [Chapter 8](ch08-02-strings.md)
covers the details; here is what you need to know first. Inside the quotes,
`{expression}` is replaced by its value, and `+` joins two pieces when the left
one is a `str` variable:

```rt
fn main() {
    let name: str = "Ada"
    let full = name + " Lovelace"
    print("{full} has {full.len()} bytes and {full.chars().count()} characters")
    let accented = "héllo"
    print("{accented}: {accented.len()} bytes, {accented.chars().count()} characters")
}
```

```output
Ada Lovelace has 12 bytes and 12 characters
héllo: 6 bytes, 5 characters
```

Text is stored as UTF-8, so `len()` counts bytes, and an accented letter takes
two of them. Count characters with `chars().count()`.

## Converting between types

RT has three built-in conversion functions, and the `as` operator for casts.

```rt
fn main() -> ! {
    let count: int = 7
    let half = float(count) / 2.0
    let whole = int(3.9)
    let below = int(-3.9)
    let text = str(count)
    let parsed: int = "42".parse()?
    let ratio = "2.5".parse::<float>()?
    print("{half} {whole} {below} {text} {parsed} {ratio}")
}
```

```output
3.5 3 -3 7 42 2.5
```

- `float(x)` turns a number into a `float`.
- `int(x)` turns a number into an `int`. A float loses its fractional part,
  rounding toward zero.
- `str(x)` turns any value into text, the same text `print` would show.
- `parse` turns text into a number. It can fail, so `?` passes the error up,
  and the target type comes from an annotation (`let parsed: int`) or from
  `::<float>`.

The `as` operator converts between number types, and between `char` and
numbers. It never fails, which means it can lose information:

```rt
fn main() {
    let big: int = 300
    let small = big as u8
    let exact = 3.99 as int
    let huge = 1e20
    let capped = huge as int
    let code = 'a' as int
    print("{small} {exact} {capped} {code}")
}
```

```output
44 3 9223372036854775807 97
```

300 does not fit in a `u8`, so only its low eight bits are kept. A float that
is too large becomes the largest `int`. Prefer `int()` and `float()` for plain
conversions, and use `as` for other number types such as `u8`.

Because `parse` can fail, it returns a result, not a number. You can look at
both outcomes:

```rt
fn main() {
    let good = "42".parse::<int>()
    let bad = "4x2".parse::<int>()
    print(good, bad)
    match "4x2".parse::<int>() {
        Ok(n) => print("number {n}")
        Err(e) => print("not a number: {e}")
    }
}
```

```output
Ok(42) Err(ParseIntError { kind: InvalidDigit })
not a number: invalid digit found in string
```

`Ok` holds the number and `Err` holds the reason. [Chapter 9](ch09-00-error-handling.md)
covers results, and [Chapter 6](ch06-02-match.md) covers `match`.

## Compound types

### Tuples

A tuple groups values of different types into one value of fixed length. Write
the values in parentheses, separated by commas:

```rt
fn main() {
    let tup: (int, float, str) = (500, 6.4, "x")
    let (x, y, z) = tup
    print("{x} {y} {z}")
    print("{tup.0} {tup.1} {tup.2}")
    print(tup)
}
```

```output
500 6.4 x
500 6.4 x
(500, 6.4, "x")
```

The `let (x, y, z) = tup` line *destructures* the tuple, breaking it into three
variables. You can also reach one element with a dot and its position, such as
`tup.0`. A tuple with no elements, `()`, is called *unit*. It is the value of
a function that returns nothing.

### Lists

A list holds any number of values of the same type, and it can grow. Write
one with square brackets, or repeat a value with `[value; count]`:

```rt
fn main() {
    var numbers = [1, 2, 3, 4, 5]
    let months = ["January", "February", "March"]
    let zeros = [0; 5]
    numbers.push(6)
    print(numbers[0], numbers[numbers.len() - 1], numbers.len())
    print(months, zeros)
    let empty: list[float] = []
    print(empty.is_empty())
}
```

```output
1 6 6
["January", "February", "March"] [0, 0, 0, 0, 0]
true
```

The type of a list is `list[T]`, for example `list[int]`. RT works it out from
the elements, so only an empty list needs the annotation. Indexes start at 0
and are `int`s, and there are no negative indexes: the last element is
`numbers[numbers.len() - 1]`.

An index past the end is a mistake that stops the program, rather than reading
memory that is not yours:

```rt,should_panic
use std.io

fn main() -> ! {
    let numbers = [1, 2, 3, 4, 5]
    print("Please enter a list index.")

    var line = ""
    io.stdin().read_line(mut line)?
    let index: int = line.trim().parse()?

    let element = numbers[index]
    print("The value at index {index} is: {element}")
}
```

```stdin
10
```

```output
Please enter a list index.
```

```text
thread 'main' (316864) panicked at src/main.rt:11:
index out of bounds: the len is 5 but the index is 10
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

This check is what makes RT, like Rust, memory safe. Other languages would read
whatever lies beyond the list, and that is the source of many security holes.

### Maps and sets

A `map[K, V]` stores values by key, and a `set[T]` stores unique values:

```rt
fn main() {
    var ages = {"ada": 36, "alan": 41}
    ages["grace"] = 85
    ages["ada"] += 1
    print(ages["ada"], ages.len())

    let tags: set[str] = ["a", "b", "a"]
    print(tags.len(), tags.contains("a"))
}
```

```output
37 3
2 true
```

Assigning to a key inserts or replaces it, and `+=` on a missing key starts
from zero. Reading a missing key panics, like an index past the end.
[Chapter 8](ch08-03-maps-and-sets.md) covers maps and sets in full.

### Optional values and errors

Two more types appear everywhere. `T?` means "a `T`, or nothing", and `T!`
means "a `T`, or an error". You met `T!` in the guessing game, and `main() -> !`
is a function that returns nothing but may fail. [Chapter 6](ch06-00-enums.md)
covers `T?` and [Chapter 9](ch09-00-error-handling.md) covers `T!`.

## RT types and Rust types

Error messages use Rust's names. This table translates them:

| RT type | Rust type | Holds |
|---|---|---|
| `int` | `i64` | whole numbers |
| `float` | `f64` | decimal numbers |
| `bool` | `bool` | `true` or `false` |
| `char` | `char` | one character |
| `byte` | `u8` | a number from 0 to 255 |
| `str` | `String` (`&str` for text written in the code) | text |
| `(A, B)` | `(A, B)` | a fixed group of values |
| `list[T]` | `Vec<T>` | a growable sequence |
| `map[K, V]` | `HashMap<K, V>` | values stored by key |
| `set[T]` | `HashSet<T>` | unique values |
| `T?` | `Option<T>` | a value or nothing |
| `T!` | `anyhow::Result<T>` | a value or an error |
