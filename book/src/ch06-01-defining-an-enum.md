# Defining an Enum

An enum lists the variants a value can be, one per line. The simplest
variants carry no data at all; they are just names:

```rt
enum Direction {
    North
    East
    South
    West

    fn turn_right(self) -> Direction {
        match self {
            Direction.North => Direction.East
            Direction.East => Direction.South
            Direction.South => Direction.West
            Direction.West => Direction.North
        }
    }
}

fn main() {
    var heading = Direction.North
    print(heading)
    heading = heading.turn_right()
    print(heading)
    print(heading == Direction.East, heading == Direction.West)
    print([Direction.North, Direction.West])
}
```

```output
North
East
true false
[North, West]
```

You write a variant as the enum's name, a dot and the variant's name:
`Direction.North`. A `Direction` can only ever be one of the four, so a
function that takes a `Direction` never has to check for a fifth. Unlike
integer constants in C or Go, `Direction.North` is not a number, so you can't
add two directions or pass a direction where a count is expected.

Like structs, enums print themselves, compare with `==` and can be copied:
RT derives `Debug`, `Clone` and `PartialEq` for every enum whose data supports
them. The method `turn_right` lives inside the enum, exactly like a method
inside a struct ([Methods](ch05-03-methods.md)). Its `match` is explained in
the [next section](ch06-02-match.md); for now, read it as "pick the line that
fits".

## Variants with data

A variant can carry values, in two styles. *Named* fields look like a struct's
fields. *Positional* fields have only types:

```rt
enum Shape {
    Circle(radius: float)
    Rect(w: float, h: float)
    Triangle(float, float, float)
    Dot

    fn area(self) -> float {
        match self {
            Shape.Circle(r) => 3.14159 * r * r
            Shape.Rect(w, h) => w * h
            Shape.Triangle(a, b, c) => {
                let s = (a + b + c) / 2.0
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
            Shape.Dot => 0.0
        }
    }

    fn unit_square() -> Shape {
        Shape.Rect(w: 1.0, h: 1.0)
    }
}

fn main() {
    let shapes = [
        Shape.Circle(1.5),
        Shape.Rect(w: 2.0, h: 3.0),
        Shape.Triangle(3.0, 4.0, 5.0),
        Shape.Dot,
        Shape.unit_square(),
    ]
    for shape in shapes {
        print("{shape} has area {shape.area():.2}")
    }
}
```

```output
Circle { radius: 1.5 } has area 7.07
Rect { w: 2.0, h: 3.0 } has area 6.00
Triangle(3.0, 4.0, 5.0) has area 6.00
Dot has area 0.00
Rect { w: 1.0, h: 1.0 } has area 1.00
```

Each variant has its own shape of data, and all of them are `Shape` values, so
they fit in one list and one function parameter. You build a variant like a
function call: by position, `Shape.Circle(1.5)`, or with the field names in any
order, `Shape.Rect(h: 3.0, w: 2.0)`. Use names when a variant has several
fields of the same type, as `Rect` does; use positional fields when the meaning
is obvious.

`Shape.unit_square()` shows that an enum can have functions without `self`,
called on the type itself, just like a struct's associated functions.

This is what RT generates for the enum. Named fields become Rust's struct-like
variants, positional ones tuple-like variants:

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle {
        radius: f64,
    },
    Rect {
        w: f64,
        h: f64,
    },
    Triangle(f64, f64, f64),
    Dot,
}
```

## Optional values: T?

The most common enum has two variants, `Some(value)` and `None`. RT spells its
type `T?`, "a `T`, or nothing", and uses it wherever a value might be missing:
a lookup that finds nothing, a field a user may leave blank. Many languages use
`null` for this, and nothing stops you from using a `null` as if it were a
value. With `T?`, the possibility of "nothing" is part of the type:

```rt
struct User {
    name: str
    nickname: str?
}

fn main() {
    let ana = User(name: "Ana", nickname: Some("annie"))
    let bo = User(name: "Bo", nickname: None)
    print(ana.nickname, bo.nickname)
    print(ana.nickname.is_some(), bo.nickname.is_none())
    print(bo.nickname.unwrap_or("no nickname"))

    let scores = [72, 95, 60]
    print(scores.first(), scores.last())
    print(scores.first().map(|s| s + 1))
}
```

```output
Some("annie") None
true true
no nickname
Some(72) Some(60)
Some(73)
```

Fields of type `T?` default to `None`, so `User(name: "Bo")` works too. Lists
return optional values from `first` and `last`, and maps from `get`; you will
meet `T?` all over the standard library.

An `int?` is not an `int`. You can't use it as one until you have dealt with
the `None` case, and the compiler enforces that:

```rt,compile_fail
fn main() {
    let width: int? = Some(5)
    let margin: int = 3
    print(width + margin)
}
```

```text
error[E0369]: cannot add `i64` to `Option<i64>`
  --> src/main.rt:4
  |
4 |     print(width + margin)
  = note: Option<i64> (src/main.rt:4)
  = note: i64 (src/main.rt:4)
  = note: `Option<i64>` does not implement `Add<i64>`
```

The ways to deal with `None` are the topic of the rest of the chapter:
`match`, `if let` and `let else`. For quick cases, `unwrap_or(default)` supplies
a replacement, `map(...)` transforms the value when there is one, and `?` inside
a function that itself returns `T?` passes the `None` up to the caller.

## Leaving out the enum's name

Writing `Direction.North` everywhere gets long. RT lets you write just `North`
when exactly one enum that the file can see has a variant with that name. "Can
see" means defined in the same file or imported with `use`
([Paths and use](ch07-03-paths-and-use.md)):

```rt
enum Light {
    Red
    Yellow
    Green
}

fn main() {
    let a = Light.Red
    let b = Red
    print(a == b)
    match b {
        Red => print("stop")
        Yellow | Green => print("go")
    }
}
```

```output
true
stop
```

If two visible enums both have a `Red`, RT can't know which you mean, and
stops with an error that names the choices:

```rt,ignore
enum Color {
    Red
    Green
}

enum Light {
    Red
    Yellow
    Green
}

fn main() {
    let c = Red
    print(c)
}
```

```text
error: `Red` is a variant of several enums (Light, Color); write which one, e.g. `Light.Red`
  --> src/main.rt:13:1
13 |     let c = Red
   | ^
error: could not compile: 1 syntax error(s)
```

Write `Color.Red` and the error goes away. The qualified form is always
allowed, so a good habit is to write the full name in code far from the enum's
definition, where a reader would otherwise wonder where `Red` comes from, and
the short name inside the enum's own methods and in `match` arms.

## Numbers for variants

A variant without data can be given a number, and `as int` converts the
variant to it, which is useful for codes in files or on the wire:

```rt
enum Level {
    Low = 1
    Medium = 5
    High = 10
}

fn main() {
    let level = Level.Medium
    print(level)
    print(level as int)
    print(Level.High as int)
}
```

```output
Medium
5
10
```

To go from a number back to a variant, `match` on the number, so that a number
that means nothing is handled on purpose instead of becoming a bogus `Level`.
