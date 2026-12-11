# Box

`Box<T>` stores a value on the *heap* and keeps a small, fixed-size pointer to
it. It has no other powers. You use it when:

- a type contains itself, so its size cannot be known otherwise;
- you want values of different types behind one trait, as in
  [trait objects](ch18-02-trait-objects.md);
- a very large value should be moved without copying its bytes.

## Using a box

```rt
fn main() {
    let b = Box.new(5)
    print("b = {b}")
    print(*b + 1)
}
```

```output
b = 5
6
```

`Box.new(5)` puts `5` on the heap. `*b` reaches the value inside. When `b` goes
out of scope, the heap memory is freed.

## Recursive types

A classic example is the *cons list*: each item holds a value and the rest of
the list. Writing it directly does not work:

```rt,compile_fail
enum List {
    Cons(int, List)
    Nil
}

fn main() {
    let list = Cons(1, Nil)
    print(list)
}
```

The error is `recursive type List has infinite size`. To lay out a value, the
compiler must know how many bytes it needs. A `List` would need room for an
`int` and another `List`, which needs room for another, without end. A box is
the way out: its size is always one pointer, whatever it points to.

```rt
enum List {
    Cons(int, Box<List>)
    Nil

    fn sum(self) -> int {
        match self {
            Cons(value, rest) => value + rest.sum()
            Nil => 0
        }
    }
}

fn main() {
    let list = Cons(1, Box.new(Cons(2, Box.new(Cons(3, Box.new(Nil))))))
    print(list.sum())
}
```

```output
6
```

For an ordinary list of items, use `list[T]`. Boxes earn their place in trees
and other shapes where a node holds more nodes. A `list[T]` field is also fine
there, because a list already keeps its items on the heap:

```rt
struct Folder {
    name: str
    children: list[Folder]

    fn count(self) -> int {
        var total = 1
        for child in self.children.iter() {
            total += child.count()
        }
        total
    }
}

fn main() {
    let docs = Folder("docs", [])
    let root = Folder("root", [docs, Folder("src", [])])
    print(root.count())
}
```

```output
3
```
