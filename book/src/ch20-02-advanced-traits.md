# Advanced Traits

[Traits](ch10-02-traits.md) covered shared methods, default implementations and
bounds. This section covers the rest of what you meet in real code. The ideas
and the rules are Rust's; only the syntax changes.

## Associated types

A trait can name a type that each implementation chooses. You declare it with
`type`, and refer to it as `Self.Item`.

```rt
trait Source {
    type Item

    fn next_item(mut self) -> Self.Item?
}

struct Countdown {
    left: int
}

impl Source for Countdown {
    type Item = int

    fn next_item(mut self) -> int? {
        if self.left == 0 {
            return None
        }
        self.left -= 1
        Some(self.left + 1)
    }
}

fn main() {
    var c = Countdown(left: 3)
    while let Some(n) = c.next_item() {
        print(n)
    }
}
```

```output
3
2
1
```

With a generic trait, `trait Source<T>`, a type could implement `Source<int>`
and `Source<str>` at once, and callers would have to say which they mean. An
associated type allows one implementation per type, so nobody has to.

## Operator overloading and default type parameters

`+`, `-`, `*`, `==` and the other operators call traits from `std.ops` and
`std.cmp`. Implement `Add` to define what `+` means for your type. Operator
methods take `own self`.

```rt
use std.ops.Add

struct Point {
    x: int
    y: int
}

impl Add for Point {
    type Output = Point

    fn add(own self, other: Point) -> Point {
        Point(x: self.x + other.x, y: self.y + other.y)
    }
}

struct Millimeters(int)
struct Meters(int)

impl Add<Meters> for Millimeters {
    type Output = Millimeters

    fn add(own self, other: Meters) -> Millimeters {
        Millimeters(self.0 + other.0 * 1000)
    }
}

fn main() {
    let p = Point(x: 1, y: 2) + Point(x: 3, y: 4)
    print(p)
    let length = Millimeters(5) + Meters(2)
    print(length.0)
}
```

```output
Point { x: 4, y: 6 }
2005
```

`Add` is declared in Rust as `trait Add<Rhs = Self>`: the right-hand side
defaults to the type itself. That is why `impl Add for Point` needs no type
parameter, and `impl Add<Meters> for Millimeters` names a different one. Your
own traits can use the same `<Rhs = Self>` syntax.

## Methods with the same name

A type may have its own method and trait methods with one name. A plain call
picks the type's own method. To pick a trait's, call it through the trait and
pass the value:

```rt
trait Pilot {
    fn fly(self) -> str
}

trait Wizard {
    fn fly(self) -> str
}

struct Human {}

impl Pilot for Human {
    fn fly(self) -> str {
        "This is your captain speaking."
    }
}

impl Wizard for Human {
    fn fly(self) -> str {
        "Up!"
    }
}

impl Human {
    fn fly(self) -> str {
        "*waves arms*"
    }
}

fn main() {
    let h = Human()
    print(h.fly())
    print(Pilot.fly(&h))
    print(Wizard.fly(&h))
}
```

```output
*waves arms*
This is your captain speaking.
Up!
```

A function with no `self` has no value to tell implementations apart, and Rust
needs its fully qualified form, `<Type as Trait>::function()`. RT writes it the
same way, with a `.` like every other path: `<Dog as Animal>.name()`.

```rt
trait Animal {
    fn name() -> str
}

struct Dog {}

impl Dog {
    fn name() -> str {
        "Spot"
    }
}

impl Animal for Dog {
    fn name() -> str {
        "puppy"
    }
}

fn main() {
    let young = <Dog as Animal>.name()
    print(Dog.name(), young)
}
```

```output
Spot puppy
```

## Supertraits

`trait Framed: fmt.Display` says that every `Framed` type must also be
`Display`, so default methods may print `self`.

```rt
use std.fmt

trait Framed: fmt.Display {
    fn framed(self) -> str {
        let text = self.to_string()
        "[ {text} ]"
    }
}

struct Name(str)

impl fmt.Display for Name {
    fn fmt(self, f: &mut fmt.Formatter) -> fmt.Result {
        write!(f, "{}", self.0)
    }
}

impl Framed for Name {}

fn main() {
    print(Name("Ferris").framed())
}
```

```output
[ Ferris ]
```

## The newtype pattern

Rust lets you implement a trait only when the trait or the type belongs to your
crate (the *orphan rule*). To implement `Display` for `list[str]`, wrap the list
in a tuple struct of your own:

```rt
use std.fmt

struct Wrapper(list[str])

impl fmt.Display for Wrapper {
    fn fmt(self, f: &mut fmt.Formatter) -> fmt.Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

fn main() {
    print(Wrapper(["hello", "world"]))
}
```

```output
[hello, world]
```

The wrapper does not have the list's methods. Reach them through `.0`, or
implement [`Deref`](ch15-02-deref-and-drop.md).

## Summary

Associated types give each implementation one chosen type. Operators are traits
you can implement. When names collide, call through the trait. Supertraits
require another trait first, and newtypes get around the orphan rule.
