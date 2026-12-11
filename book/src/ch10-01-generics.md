# Generic Types

## The problem

Suppose you want the largest number in a list, and later the largest letter.
The two functions would differ only in the types. A *type parameter* lets you
write the function once. It goes between `<` and `>` after the name, and is
usually called `T`:

```rt
fn largest<T: PartialOrd>(items: list[T]) -> T {
    var best = items[0]
    for x in items {
        if x > best {
            best = x
        }
    }
    best
}

fn main() {
    print(largest([34, 50, 25]))
    print(largest(['y', 'm', 'a']))
    print(largest(["pear", "apple"]))
}
```

```output
50
y
pear
```

`T: PartialOrd` is a *bound*: it says `T` can be any type, as long as its
values can be compared. Without the bound, `x > best` would not compile,
because not every type can be ordered.

In Rust, this function would not compile as written: `items[0]` cannot be
moved out of the list, so you would add a `T: Clone` bound and call `clone()`.
RT does both for you:

```rust
pub fn largest<T: PartialOrd + Clone>(items: Vec<T>) -> T {
```

## Generic structs

A struct can hold values of a type chosen by whoever creates it:

```rt
struct Pair<T> {
    first: T
    second: T

    fn swap(own self) -> Pair<T> {
        Pair(first: self.second, second: self.first)
    }
}

fn main() {
    let numbers = Pair(first: 1, second: 2)
    let words = Pair(first: "left", second: "right")
    print(numbers.swap())
    print(words.swap())
}
```

```output
Pair { first: 2, second: 1 }
Pair { first: "right", second: "left" }
```

Both fields are `T`, so they must be the same type. Use two parameters,
`Pair<A, B>`, to let them differ.

Methods can also exist for one choice of type only. This `sum` is available on
a `Pair<int>` and nowhere else:

```rt
struct Pair<T> {
    first: T
    second: T
}

impl Pair<int> {
    fn sum(self) -> int {
        self.first + self.second
    }
}

fn main() {
    print(Pair(first: 20, second: 22).sum())
}
```

```output
42
```

## Generic enums

You have used two generic enums already: `T?` is Rust's `Option<T>`, and
`Result<T, E>` has two parameters. You can write your own:

```rt
enum Lookup<T> {
    Found(T)
    Missing
}

fn main() {
    let a: Lookup[int] = Lookup.Found(7)
    let b: Lookup[str] = Lookup.Missing
    print(a)
    print(b)
}
```

```output
Found(7)
Missing
```

Types accept either bracket style: `Lookup[int]` and `Lookup<int>`.

## Cost

Generics have no cost when the program runs. The compiler makes a separate copy
of `largest` for each type you use it with, as if you had written each one by
hand. This is called *monomorphization*.
