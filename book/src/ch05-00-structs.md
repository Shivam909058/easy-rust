# Using Structs to Structure Related Data

A *struct* gives a name to a group of values that belong together: the title,
author and page count of a book, the width and height of a rectangle, the owner
and balance of an account. Each value in the group is a *field* with its own
name and type. Once you have defined a struct, it is a type like `int` or
`str`: you can store it in variables and lists, pass it to functions and return
it.

In RT, a struct also holds its *methods*, the functions that work on its data,
right inside its definition:

```rt
struct Point {
    x: float
    y: float

    fn distance_to(self, other: Point) -> float {
        let dx = self.x - other.x
        let dy = self.y - other.y
        (dx * dx + dy * dy).sqrt()
    }
}

fn main() {
    let home = Point(x: 0.0, y: 0.0)
    let shop = Point(x: 3.0, y: 4.0)
    print(home.distance_to(shop))
}
```

```output
5
```

If you know classes from other languages, a struct with methods plays a similar
role, without inheritance. Structs follow the value rules from
[Chapter 4](ch04-00-ownership.md): assigning or passing a struct gives the
receiver its own copy, and RT avoids the copy when it can.

This chapter covers:

- [Defining and Instantiating Structs](ch05-01-defining-structs.md): fields,
  default values, optional fields, building one struct from another, tuple
  structs, unit structs, printing and comparing, and private fields.
- [An Example Program Using Structs](ch05-02-example-structs.md): a small
  program refactored from loose variables to a tuple to a struct.
- [Methods](ch05-03-methods.md): functions that belong to a struct, the three
  kinds of `self`, and functions called on the type itself, like
  `Rectangle.square(10)`.

Structs and [enums](ch06-00-enums.md), the subject of the next chapter, are the
building blocks for the types of your own programs.
