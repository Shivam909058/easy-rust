# Processing a Series of Items with Iterators

An *iterator* gives you the items of a sequence one at a time, and knows when
the sequence is over. You do not have to track an index yourself. Iterators are
*lazy*: creating one does nothing until you use it.

```rt
fn main() {
    let numbers = [10, 20, 30]

    let it = numbers.iter()

    for n in it {
        print("got {n}")
    }
}
```

```output
got 10
got 20
got 30
```

`iter()` made the iterator, and the `for` loop used it. A `for` loop over a list
is, underneath, a loop over an iterator, which is why you can write
`for n in numbers` directly.

## The Iterator trait and next

Every iterator implements a trait called `Iterator`. It needs one method,
`next`, which returns `Some(item)` for the next item and `None` when there are no
more. The iterator remembers where it is, so calling `next` changes it, and we
need `var`:

```rt
fn main() {
    let numbers = [10, 20, 30]
    var it = numbers.iter()

    print(it.next())
    print(it.next())
    print(it.next())
    print(it.next())
}
```

```output
Some(10)
Some(20)
Some(30)
None
```

A `for` loop does the same thing for you: it calls `next` until it gets `None`.
That is why a `for` loop needs no `var` for the iterator: the loop owns it.

## Three ways to get an iterator from a list

The values you get depend on the method:

- `iter()` lends each item: you get references to the items, and the list is
  still yours afterwards.
- `iter_mut()` lends each item mutably, so you can change them in place.
- `into_iter()` takes the list and gives you its items by value. The list is
  gone afterwards.

```rt
fn main() {
    var scores = [1, 2, 3]

    for s in scores.iter_mut() {
        *s += 10
    }
    print(scores)

    let doubled: list[int] = scores.into_iter().map(|s| s * 2).collect()
    print(doubled)
}
```

```output
[11, 12, 13]
[22, 24, 26]
```

The first loop changes the list through `*s`, the value behind the reference.
`into_iter` hands over the items, so `scores` cannot be used on the next line;
RT would notice if you did use it again and copy the list first. Use `iter()`
when you only read, and prefer it for big lists you need again.

## Methods that consume the iterator

Some `Iterator` methods call `next` themselves until the sequence is over. They
are called *consuming adapters*, since using them up uses up the iterator.
`sum` is one: it adds all the items.

```rt
fn main() {
    let prices = [4, 8, 15, 16]

    let total: int = prices.iter().sum()
    let count = prices.iter().count()
    let biggest = prices.iter().max()
    let any_odd = prices.iter().any(|p| p % 2 == 1)

    print("{total} {count} {biggest:?} {any_odd}")
}
```

```output
43 4 Some(16) true
```

`sum` needs to know which number type to produce, so the variable has a type.
`max` returns an option because the list might be empty. `any` takes a closure,
and stops at the first item for which it says yes.

## Methods that produce other iterators

*Iterator adapters* turn an iterator into a different one: `map` changes each
item, `filter` drops some, `skip`, `take`, `zip`, `rev` and many more. Because
iterators are lazy, an adapter does nothing alone. This line produces a
compiler warning, since the result is never used:

```text
warning: unused `Map` that must be used
  |     numbers.iter().map(|n| n + 1);
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  = note: iterators are lazy and do nothing unless consumed
```

The fix is to consume the iterator. `collect` gathers the items into a list:

```rt
fn main() {
    let numbers = [1, 2, 3, 4, 5, 6]

    let squares: list[int] = numbers.iter().map(|n| n * n).collect()
    let evens: list[int] = numbers.iter().filter(|n| **n % 2 == 0).cloned().collect()

    print(squares)
    print(evens)
}
```

```output
[1, 4, 9, 16, 25, 36]
[2, 4, 6]
```

Why `**n` in `filter`? `iter()` yields references, and `filter` passes your
closure a reference to the item, so `n` is a reference to a reference. Two stars
reach the number. In `map` the closure gets the item itself, which is why
`n * n` works as is. `cloned()` turns the references the iterator yields into
owned copies before `collect`.

You can chain as many adapters as you like, and the work happens in a single
pass when the consuming call at the end runs. One long chain is often easier to
read than the loop with a `var` and an `if` that does the same:

```rt
fn main() {
    let words = ["apple", "fig", "banana", "kiwi", "plum"]

    let shout: list[str] = words
        .iter()
        .filter(|w| w.len() > 3)
        .map(|w| w.to_uppercase())
        .collect()

    print(shout)
}
```

```output
["APPLE", "BANANA", "KIWI", "PLUM"]
```

Notice the layout: a line that starts with `.` continues the line above, so you
can break a chain over several lines without any marker.

## Closures that capture the environment

Adapters become really useful when their closure uses variables from around it.
Here `filter` keeps the products that cost at most a limit chosen elsewhere:

```rt
struct Product {
    name: str
    price: int
}

fn affordable(products: list[Product], limit: int) -> list[Product] {
    products.into_iter().filter(|p| p.price <= limit).collect()
}

fn main() {
    let shop = [
        Product(name: "pen", price: 2),
        Product(name: "lamp", price: 30),
        Product(name: "desk", price: 120),
        Product(name: "mug", price: 8),
    ]

    for p in affordable(shop, 30) {
        print("{p.name}: {p.price}")
    }
}
```

```output
pen: 2
lamp: 30
mug: 8
```

The closure uses `limit`, a parameter of the function. `into_iter()` means the
products are moved into the result instead of being copied.

## Creating your own iterators

Any type can be an iterator: implement `Iterator`, say what the `Item` type is,
and write `next`. This counter produces 1 to 5. `mut self` marks a method that
changes the value, as with any other [method](ch05-03-methods.md):

```rt
struct Counter {
    count: int
}

impl Iterator for Counter {
    type Item = int

    fn next(mut self) -> int? {
        if self.count < 5 {
            self.count += 1
            Some(self.count)
        } else {
            None
        }
    }
}

fn main() {
    let sum: int = Counter(count: 0)
        .zip(Counter(count: 0).skip(1))
        .map(|(a, b)| a * b)
        .filter(|x| x % 3 == 0)
        .sum()
    print(sum)
}
```

```output
18
```

By writing only `next` you get every other method of `Iterator` free of
charge. Here two counters are paired item by item (`zip`), the second one starting
one step later (`skip(1)`). The pairs are (1, 2), (2, 3), (3, 4), (4, 5); their
products are 2, 6, 12, 20; the ones divisible by 3 are 6 and 12, and they add up
to 18. The pair (5, None) is dropped because `zip` stops at the shorter
iterator.

## Summary

An iterator yields items with `next`. `iter`, `iter_mut` and `into_iter` create
them from a list. Consuming methods such as `sum`, `count` and `collect` run the
iterator; adapters such as `map` and `filter` build a new one and do nothing
until consumed. Closures that capture their surroundings give adapters their
behavior. Next we use all of this to simplify `minigrep`.
