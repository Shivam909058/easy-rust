# Iterators

`iter()` gives an iterator over a list. Iterators are *lazy*: nothing happens
until something consumes them, such as `for`, `sum` or `collect`.

```rt
fn main() {
    let numbers = [1, 2, 3, 4, 5]
    let total: int = numbers.iter().sum()
    let squares: list[int] = numbers.iter().map(|n| n * n).collect()
    let big: list[int] = numbers.iter().filter(|n| **n > 2).cloned().collect()
    print(total)
    print(squares)
    print(big)
}
```

```output
15
[1, 4, 9, 16, 25]
[3, 4, 5]
```

`map` and `filter` are *adapters*: they make a new iterator. `collect` needs to
know what to build, so give the variable a type. `iter()` yields references;
`filter` sees a reference to that, hence `**n`.

Under the hood every iterator has one method, `next`, which returns an
optional value:

```rt
fn main() {
    let letters = ['a', 'b']
    var it = letters.iter()
    print(it.next())
    print(it.next())
    print(it.next())
}
```

```output
Some('a')
Some('b')
None
```
