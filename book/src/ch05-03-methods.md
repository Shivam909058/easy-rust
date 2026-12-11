# Methods

A *method* is a function that belongs to a type. You call it with a dot on a
value, `screen.area()`, and inside it, `self` is that value. Methods keep the
operations of a type next to its data, so you don't have to remember which
loose functions work on rectangles, and code that uses the type reads well.

## Defining methods

In RT, methods go inside the struct, after the fields:

```rt
struct Rectangle {
    width: int
    height: int

    fn area(self) -> int {
        self.width * self.height
    }
}

fn main() {
    let screen = Rectangle(width: 1920, height: 1080)
    print("The screen has {screen.area()} pixels.")
}
```

```output
The screen has 2073600 pixels.
```

A method is an ordinary function whose first parameter is `self`, the instance
it was called on. Unlike other parameters, `self` has no type written next to
it: it is always the struct the method belongs to. `screen.area()` calls `area`
with `self` set to `screen`.

RT turns the methods inside a struct into a Rust `impl` block:

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Rectangle {
    pub width: i64,
    pub height: i64,
}
impl Rectangle {
    pub fn area(&self) -> i64 {
        self.width * self.height
    }
}
```

## Three ways to take self

The way a method takes `self` decides what it may do with the instance. It is
the same choice as for other parameters in
[Borrowing: ref and mut](ch04-03-borrowing.md), written on `self`:

| RT | Rust | The method | Call it on |
|---|---|---|---|
| `self` | `&self` | reads the instance | any instance |
| `mut self` | `&mut self` | changes the instance in place | a `var` or a `mut` parameter |
| `own self` | `self` | takes the instance itself | a value you no longer need |

Most methods only read, so `self` is by far the most common. Note that a plain
`self` is a *borrow*, the opposite of a plain parameter: calling a method never
copies the instance it is called on.

### mut self: changing the instance

A method that changes the instance takes `mut self`:

```rt
struct Rectangle {
    width: int
    height: int

    fn scale(mut self, factor: int) {
        self.width *= factor
        self.height *= factor
    }
}

fn main() {
    var icon = Rectangle(width: 64, height: 64)
    icon.scale(2)
    icon.scale(3)
    print("{icon.width}x{icon.height}")
}
```

```output
384x384
```

Because the method changes the caller's instance, the instance must be a `var`
(or a `mut` parameter). Calling a `mut self` method on a `let` is an error:

```rt,compile_fail
struct Counter {
    count: int

    fn tick(mut self) {
        self.count += 1
    }
}

fn main() {
    let c = Counter(count: 0)
    c.tick()
    print(c.count)
}
```

```text
error[E0596]: cannot borrow `c` as mutable, as it is not declared as mutable
  --> src/main.rt:11
   |
11 |     c.tick()
   |     ^ cannot borrow as mutable
  = help: consider changing this to be mutable (src/main.rt:10)
```

Declaring `var c` fixes it.

### own self: taking the instance

A method declared with `own self` receives the instance itself, not a borrow.
It can take the instance apart, or change it and return it, without copying
anything. The typical use is a *builder*, a type whose methods each return an
adjusted version of the value so that the calls can be chained:

```rt
struct Request {
    url: str
    method: str = "GET"
    headers: list[str] = []
    timeout: int = 30

    fn new(url: str) -> Request {
        Request(url: url)
    }

    fn post(own self) -> Request {
        Request(..self, method: "POST")
    }

    fn header(own self, line: str) -> Request {
        var r = self
        r.headers.push(line)
        r
    }

    fn timeout(own self, seconds: int) -> Request {
        Request(..self, timeout: seconds)
    }

    fn describe(self) -> str {
        "{self.method} {self.url}, {self.headers.len()} header(s), timeout {self.timeout}s"
    }
}

fn main() {
    let req = Request.new("https://example.com/api")
        .post()
        .header("Accept: application/json")
        .timeout(5)
    print(req.describe())
}
```

```output
POST https://example.com/api, 1 header(s), timeout 5s
```

Each method takes the request, adjusts it and hands it on. The headers list is
never copied: it moves from one step to the next.

```rust
    pub fn header(self, line: impl Into<String>) -> Request {
        let line: String = line.into();
        let mut r = self;
        r.headers.push(line);
        r
    }
```

Calling an `own self` method gives the instance away. If you still use the
variable afterwards, RT hands the method a copy instead, exactly as it does when
you pass a value to a function and use it again:

```rt
struct Request {
    url: str
    headers: list[str] = []

    fn header(own self, line: str) -> Request {
        var r = self
        r.headers.push(line)
        r
    }
}

fn main() {
    let base = Request(url: "https://example.com/api")
    let authed = base.header("Authorization: Bearer abc")
    print(authed.headers.len())
    print(base.url, base.headers.len())
}
```

```output
1
https://example.com/api 0
```

`base` is used after `base.header(...)`, so the method works on a copy and
`base` keeps its empty header list. When the call is the last use of the
variable, as in the builder chain above, nothing is copied: the value moves
from step to step. Use `own self` for methods that transform or consume a value;
use plain `self` for methods that only read it.

## Methods with more parameters

After `self`, a method takes parameters like any function. This method checks
whether another rectangle fits inside this one. It only reads the other
rectangle, so it takes it by `ref`:

```rt
struct Rectangle {
    width: int
    height: int

    fn can_hold(self, ref other: Rectangle) -> bool {
        self.width >= other.width and self.height >= other.height
    }
}

fn main() {
    let banner = Rectangle(width: 728, height: 90)
    let icon = Rectangle(width: 64, height: 64)
    let poster = Rectangle(width: 600, height: 800)
    print("banner holds icon: {banner.can_hold(ref icon)}")
    print("banner holds poster: {banner.can_hold(ref poster)}")
}
```

```output
banner holds icon: true
banner holds poster: false
```

Without `ref`, `can_hold` would receive its own copy of `other`, which is also
correct, and for two numbers equally fast.

## Associated functions

A function inside a struct that has no `self` parameter is an *associated
function*. It belongs to the type rather than to an instance, so you call it on
the type's name: `Rectangle.square(64)`. Associated functions are often used to
create instances. By convention, the main one is called `new`:

```rt
struct Rectangle {
    width: int
    height: int

    fn new(width: int, height: int) -> Rectangle {
        Rectangle(width: width, height: height)
    }

    fn square(size: int) -> Self {
        Self(width: size, height: size)
    }

    fn area(self) -> int {
        self.width * self.height
    }
}

fn main() {
    let a = Rectangle.new(30, 50)
    let b = Rectangle.square(64)
    print(a.area(), b.area())
}
```

```output
1500 4096
```

Inside the struct, `Self` stands for the struct's own name, so `square` could be
written either way. In the generated Rust, the dot becomes Rust's path
separator: `Rectangle::square(64)`. You have already used associated functions
of Rust types the same way, such as `Arc.new(...)` in
[Sharing Data Safely](ch04-05-sharing.md).

## Calling methods

C and C++ use `.` to call a method on an object and `->` to call it through a
pointer. RT, like Rust, has only the dot. However you hold an instance, as a
variable, a `ref` or `mut` parameter, or an element of a list, `x.method()`
works, and Rust borrows or dereferences the receiver as the method needs:

```rt
struct Rectangle {
    width: int
    height: int

    fn area(self) -> int {
        self.width * self.height
    }

    fn grow(mut self, by: int) {
        self.width += by
        self.height += by
    }
}

fn total_area(ref rects: list[Rectangle]) -> int {
    var total = 0
    for r in rects {
        total += r.area()
    }
    total
}

fn grow_all(mut rects: list[Rectangle], by: int) {
    for i in 0..rects.len() {
        rects[i].grow(by)
    }
}

fn main() {
    var rects = [Rectangle(width: 2, height: 3), Rectangle(width: 4, height: 5)]
    print(total_area(ref rects))
    grow_all(mut rects, 1)
    print(total_area(ref rects), rects[0].area())
}
```

```output
26
42 12
```

`r.area()` is called through a reference to an element, `rects[i].grow(by)` on
an element of a list the function may change, and `rects[0].area()` on an
element of a local list, all with the same dot.

## Methods inside the struct, or in impl blocks

Writing methods inside the struct is RT's usual style, but you can also add
methods in a separate `impl` block, as in Rust, and a type may have several
such blocks:

```rt
struct Rectangle {
    width: int
    height: int

    fn area(self) -> int {
        self.width * self.height
    }
}

impl Rectangle {
    fn is_square(self) -> bool {
        self.width == self.height
    }

    fn perimeter(self) -> int {
        2 * (self.width + self.height)
    }
}

fn main() {
    let r = Rectangle(width: 30, height: 50)
    print(r.area(), r.perimeter(), r.is_square())
}
```

```output
1500 160 false
```

Both styles produce the same kind of Rust `impl` block, and both kinds of
methods are called the same way. A separate `impl` is handy for grouping related
methods, and it is the form you use to implement a trait for a type
(`impl Display for Rectangle`), which you will meet in
[Traits](ch10-02-traits.md).

## Summary

- A struct groups named fields into a new type. Create instances with named
  arguments in any order, or with positional arguments in field order.
- Fields may have defaults (`= value`); `T?` fields default to `None`.
  `Type(..base, field: v)` builds an instance from another one, which stays
  usable.
- Tuple structs (`struct Celsius(float)`) give a plain value a type of its own;
  unit structs (`struct Marker`) have no fields at all.
- RT derives `Debug`, `Clone` and `PartialEq` for you, so structs can be
  printed, copied and compared with `==` without extra code. `private` fields
  can only be used in the struct's own file.
- Methods live inside the struct. `self` reads the instance, `mut self` changes
  it and needs a `var`, and `own self` takes the instance itself; RT does not
  copy the receiver for an `own self` call, so call `.clone()` first if you
  still need it.
- Functions without `self` are associated functions, called on the type:
  `Rectangle.square(64)`, `Account.new("Ana")`.

Structs give your data names. In the [next chapter](ch06-00-enums.md), enums
give names to the different *forms* a value can take, and `match` lets you act
on each form.
