# Trait Objects

A `list[T]` holds values of one type. Sometimes you want a list of different
types that all can do the same thing: shapes that can be drawn, jobs that can be
run. If you know all the types, an [enum](ch06-01-defining-an-enum.md) works. If
users of your library should be able to add their own, use a *trait object*.

## Defining the shared behavior

`Box<dyn Draw>` means "a box holding some type that implements `Draw`":

```rt
trait Draw {
    fn draw(self) -> str
}

struct Button {
    label: str
}

struct Checkbox {
    checked: bool
}

impl Draw for Button {
    fn draw(self) -> str {
        "[ {self.label} ]"
    }
}

impl Draw for Checkbox {
    fn draw(self) -> str {
        if self.checked { "[x]" } else { "[ ]" }
    }
}

struct Screen {
    parts: list[Box<dyn Draw>]

    fn render(self) {
        for part in self.parts.iter() {
            print(part.draw())
        }
    }
}

fn main() {
    let screen = Screen([
        Box.new(Button("OK")),
        Box.new(Checkbox(true)),
    ])
    screen.render()
}
```

```output
[ OK ]
[x]
```

`Screen` does not know which types it holds, only that each has `draw`.
Languages with duck typing check this while the program runs. Here, putting a
type without `Draw` in the list is a compile error:

```rt,compile_fail
trait Draw {
    fn draw(self) -> str
}

fn main() {
    let parts: list[Box<dyn Draw>] = [Box.new(5)]
    print(parts.len())
}
```

## Trait objects or generics?

A generic `struct Screen<T: Draw>` holds a `list[T]`: every part has the same
type, and the compiler makes specialized code for it. A trait object allows a
mix, and finds the right method while the program runs. That is called *dynamic
dispatch*, and it costs a pointer lookup.

Not every trait can be a trait object. Its methods must not return `Self` or
have generic parameters of their own, because the concrete type is no longer
known. Such a trait is not *dyn compatible*, and the compiler says so.

You can also take `&dyn Draw` as a parameter when you only need to borrow:

```rt
trait Greet {
    fn greet(self) -> str
}

struct English

impl Greet for English {
    fn greet(self) -> str {
        "hello"
    }
}

fn welcome(who: &dyn Greet) {
    print(who.greet())
}

fn main() {
    welcome(&English)
}
```

```output
hello
```
