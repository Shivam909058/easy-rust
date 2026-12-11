# Maps and Sets

A *map* stores values under keys: a score under a player's name, a price under
a product code. A *set* stores keys only, each at most once. RT's `map[K, V]`
and `set[T]` are Rust's `HashMap` and `HashSet`.

## Creating and reading a map

```rt
fn main() {
    var ages = {"ada": 36, "alan": 41}
    ages["grace"] = 85

    print(ages["ada"])
    print(ages.get("alan"))
    print(ages.get("bob"))
    print(ages.contains_key("grace"), ages.len())
}
```

```output
36
Some(41)
None
true 3
```

`ages["bob"]` would stop the program because the key is missing. `ages.get`
returns an optional value, so use it when the key may not be there:

```rt
fn main() {
    let ages = {"ada": 36}
    let name: str = "bob"
    match ages.get(name) {
        Some(age) => print("{name} is {age}")
        None => print("no age for {name}")
    }
}
```

```output
no age for bob
```

Write an empty map with its type: `let ages: map[str, int] = {}`.

## Updating a map

Assigning to a key inserts it or replaces its value. `or_insert` keeps an
existing value, and `remove` deletes a key:

```rt
fn main() {
    var stock = {"apple": 3}
    stock["apple"] = 10
    stock.entry("apple").or_insert(99)
    stock.entry("pear").or_insert(5)
    print(stock["apple"], stock["pear"])

    stock.remove("pear")
    print(stock)
}
```

```output
10 5
{"apple": 10}
```

`+=` on a key that is not there yet starts from zero. This makes counting
short:

```rt
fn main() {
    var counts: map[str, int] = {}
    for word in "the cat sat on the mat the end".split_whitespace() {
        counts[word.to_string()] += 1
    }
    print(counts["the"], counts["cat"])
}
```

```output
3 1
```

`split_whitespace` gives borrowed pieces of the text, while the map needs its
own `str` keys, so you write `word.to_string()`.

## Order is not fixed

A `HashMap` has no order: looping over it may give a different order each run.
When order matters, sort the keys, or use Rust's `BTreeMap`, which keeps keys
sorted:

```rt
use std.collections.BTreeMap

fn main() {
    var scores = BTreeMap.new()
    scores.insert("zoe", 7)
    scores.insert("amy", 9)
    for (name, score) in scores {
        print("{name}: {score}")
    }
}
```

```output
amy: 9
zoe: 7
```

## Ownership

A map owns its keys and values. As with lists, handing a variable to a map
gives the map its own value, and your variable stays usable.

## Sets

Make a set from a list literal by giving it a set type. Duplicates disappear:

```rt
fn main() {
    var tags: set[str] = ["rust", "web", "rust"]
    print(tags.len(), tags.contains("web"))

    let added = tags.insert("cli")
    let again = tags.insert("cli")
    print(added, again)
}
```

```output
2 true
true false
```

`insert` tells you whether the value was new.

Sets also compare with each other. The other set is passed with `ref`, because
it is only read:

```rt
fn main() {
    let mine: set[int] = [1, 2, 3]
    let yours: set[int] = [2, 3, 4]

    var both: list[int] = mine.intersection(ref yours).cloned().collect()
    var only_mine: list[int] = mine.difference(ref yours).cloned().collect()
    both.sort()
    only_mine.sort()
    print(both, only_mine)
}
```

```output
[2, 3] [1]
```

## Summary

- `list[T]` keeps values in order; `push`, `pop` and `[i]` are the basics.
- `str` is UTF-8 text; work with `chars()` or `bytes()`, not indexes.
- `map[K, V]` looks values up by key; `get` is safe, `[k]` stops the program on
  a missing key.
- `set[T]` keeps unique values.

Next: [Error Handling](ch09-00-error-handling.md).
