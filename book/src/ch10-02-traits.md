# Traits: Shared Behavior

A *trait* is a list of methods that a type promises to have. It is close to an
interface in Go or Java.

## Defining and implementing a trait

```rt
trait Summary {
    fn headline(self) -> str
}

struct Article {
    title: str
    author: str
}

struct Post {
    user: str
    text: str
}

impl Summary for Article {
    fn headline(self) -> str {
        "{self.title}, by {self.author}"
    }
}

impl Summary for Post {
    fn headline(self) -> str {
        "@{self.user}: {self.text}"
    }
}

fn main() {
    let a = Article(title: "Rust 2.0", author: "Ana")
    let p = Post(user: "bo", text: "hello")
    print(a.headline())
    print(p.headline())
}
```

```output
Rust 2.0, by Ana
@bo: hello
```

You can implement your trait for any type, and any trait for your type. You
cannot implement someone else's trait for someone else's type.

## Default methods

A trait can give a method a body. Types get it for free and may replace it. A
default may call the other methods of the trait:

```rt
trait Summary {
    fn author(self) -> str

    fn summarize(self) -> str {
        "(Read more from {self.author()}...)"
    }
}

struct Post {
    user: str
}

impl Summary for Post {
    fn author(self) -> str {
        "@" + self.user
    }
}

fn main() {
    print(Post(user: "ferris").summarize())
}
```

```output
(Read more from @ferris...)
```

## Traits as parameters

`impl Trait` accepts any type that implements the trait. The longer form with a
type parameter says the same thing and lets two parameters share one type:

```rt
trait Greet {
    fn greeting(self) -> str
}

struct English { }

impl Greet for English {
    fn greeting(self) -> str { "Hello" }
}

fn welcome(ref who: impl Greet) {
    print("{who.greeting()}!")
}

fn welcome_twice<T: Greet>(ref who: T) {
    print("{who.greeting()}! {who.greeting()}!")
}

fn main() {
    welcome(ref English())
    welcome_twice(ref English())
}
```

```output
Hello!
Hello! Hello!
```

Ask for several traits with `+`, as in `T: Greet + Clone`. When the bounds get
long, move them to a `where` clause: `fn f<T, U>(a: T, b: U) where T: Greet,
U: Clone`.

## Returning a trait

`-> impl Greet` says "some type that implements `Greet`" without naming it. The
function must return the same concrete type on every path.

To mix different types in one value or list, use a *trait object*,
`Box<dyn Trait>`:

```rt
trait Shape {
    fn area(self) -> float
}

struct Square(float)
struct Circle(float)

impl Shape for Square {
    fn area(self) -> float { self.0 * self.0 }
}

impl Shape for Circle {
    fn area(self) -> float { 3.14 * self.0 * self.0 }
}

fn unit() -> impl Shape {
    Square(1.0)
}

fn main() {
    let shapes: list[Box<dyn Shape>] = [Box.new(Square(2.0)), Box.new(Circle(1.0))]
    for s in shapes.iter() {
        print("{s.area():.2}")
    }
    print(unit().area())
}
```

```output
4.00
3.14
1
```

[Trait Objects](ch18-02-trait-objects.md) covers them in more depth.

## Standard traits

Many of Rust's features are traits. `print(value)` uses `Display` when a type
has it. Implement it to choose how your type prints:

```rt
use std.fmt

struct Point {
    x: int
    y: int
}

impl fmt.Display for Point {
    fn fmt(self, f: &mut fmt.Formatter) -> fmt.Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    print(Point(x: 3, y: 4))
}
```

```output
(3, 4)
```

`write!` is a Rust macro, so its contents are Rust: no `{self.x}`
interpolation there.

RT already derives `Debug`, `Clone` and `PartialEq` for your structs and enums
when their fields allow it. Ask for more with `@derive`:

```rt
@derive(PartialOrd)
struct Version {
    major: int
    minor: int
}

fn main() {
    let old = Version(major: 1, minor: 9)
    let new = Version(major: 2, minor: 0)
    print(old < new)
}
```

```output
true
```

See [Derivable Traits](appendix-03-derivable-traits.md) for the list.

## Implementing for many types at once

A *blanket implementation* gives a trait to every type that meets a bound:

```rt
use std.fmt.Display

trait Shout {
    fn shout(self) -> str
}

impl<T: Display> Shout for T {
    fn shout(self) -> str {
        "{self}!"
    }
}

fn main() {
    print(7.shout())
    print('a'.shout())
}
```

```output
7!
a!
```

This is how the standard library gives `to_string()` to everything that
implements `Display`.
