# Lists

A list, written `list[T]`, stores any number of values of one type, next to
each other in memory. It is Rust's `Vec<T>`, and every `Vec` method works on it.

## Creating a list

Write the values between square brackets. An empty list has nothing to infer
the element type from, so give it a type:

```rt
fn main() {
    let primes = [2, 3, 5, 7]
    let names: list[str] = []
    let zeros = [0; 5]
    print(primes)
    print(names)
    print(zeros)
}
```

```output
[2, 3, 5, 7]
[]
[0, 0, 0, 0, 0]
```

## Changing a list

To change a list, declare it with `var`. `push` adds to the end, `pop` removes
from the end, `insert` puts a value at a position, and `retain` keeps only the
values that pass a test:

```rt
fn main() {
    var queue: list[str] = []
    queue.push("ana")
    queue.push("bo")
    queue.insert(0, "cy")
    print(queue)

    let last = queue.pop()
    queue.retain(|name| name != "cy")
    print(last, queue)
}
```

```output
["cy", "ana", "bo"]
Some("bo") ["ana"]
```

`pop` returns an optional value (`str?`), because the list may be empty.

## Reading elements

There are two ways to read an element. Indexing with `[i]` stops the program
if there is no element at `i`. `first`, `last` and `iter().nth(i)` return an
optional value that you can check:

```rt
fn main() {
    let scores = [90, 72, 85]
    print(scores[0])

    match scores.iter().nth(10) {
        Some(s) => print("score {s}")
        None => print("no such score")
    }

    if let Some(s) = scores.last() {
        print("last is {s}")
    }
}
```

```output
90
no such score
last is 85
```

Use `[i]` when a bad index would be a bug in your program. Use the optional
forms when it can happen in normal use, for example when the index comes from
the user.

Here is what a bad index does:

```rt,should_panic
fn main() {
    let scores = [90, 72, 85]
    let i = 10
    print(scores[i])
}
```

Indexes are usually `usize` in Rust. In RT you can use an `int`, and RT
converts it.

Slicing takes a part of a list: `scores[1..3]` is the second and third
element. See [Slices](ch04-04-slices.md).

## Looping over a list

`for` visits each element in order. To change the elements in place, loop over
`iter_mut()` and write through the `*`:

```rt
fn main() {
    var prices = [100, 250, 40]
    for p in prices.iter_mut() {
        *p += *p / 10
    }
    for p in prices {
        print(p)
    }
    print("still have {prices.len()} prices")
}
```

```output
110
275
44
still have 3 prices
```

In Rust, `for p in prices` would consume the list, and the last line would not
compile. RT copies the list for the loop when you use it again afterwards. For
a big list that you only read, `for p in prices.iter()` avoids the copy.

## Values go in as copies

When you push a variable into a list, the list gets its own value and your
variable stays usable. RT moves the value if this is its last use and clones it
otherwise (see [Values, Moves and Copies](ch04-02-values-moves-copies.md)):

```rt
fn main() {
    let name = "Ada".to_string()
    var team: list[str] = []
    team.push(name)
    print(name, team)
}
```

```output
Ada ["Ada"]
```

## Several types in one list

A list holds one type. When you need a few different kinds of values, make an
[enum](ch06-01-defining-an-enum.md) with one variant per kind. The list's type
is the enum:

```rt
enum Cell {
    Number(int)
    Text(str)
}

fn main() {
    let row = [Cell.Number(3), Cell.Text("blue"), Cell.Number(12)]
    var total = 0
    for cell in row {
        match cell {
            Number(n) => { total += n }
            Text(t) => print("text: {t}")
        }
    }
    print("total: {total}")
}
```

```output
text: blue
total: 15
```

`match` makes you handle every variant, so a new kind of cell cannot be
forgotten. If you do not know the set of types in advance, use a trait object
instead (see [Trait Objects](ch18-02-trait-objects.md)).

A list owns its elements: when the list goes away, they do too.
