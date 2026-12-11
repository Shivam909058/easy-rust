# Common Collections

Most programs need to hold a number of things they cannot count in advance:
lines of a file, users of a site, scores in a game. A *collection* is a value
that holds many values and can grow while the program runs. This is different
from arrays and tuples, whose size is fixed when you write the program.

RT gives you the collections of Rust's standard library, with short names and
literal syntax for the common ones:

| RT | Rust | Holds |
|---|---|---|
| `list[T]` | `Vec<T>` | values in order |
| `str` | `String` | UTF-8 text |
| `map[K, V]` | `HashMap<K, V>` | values looked up by a key |
| `set[T]` | `HashSet<T>` | unique values |

This chapter covers each of them in turn:

- [Lists](ch08-01-lists.md)
- [Strings](ch08-02-strings.md)
- [Maps and Sets](ch08-03-maps-and-sets.md)

The standard library has more, such as `VecDeque`, `BTreeMap` and
`BinaryHeap`. You import them with `use` and call their methods as you would
in Rust.
