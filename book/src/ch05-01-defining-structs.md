# Defining and Instantiating Structs

A struct definition lists its fields, each with a name and a type, one per
line. Here is a struct for a book in a library catalog:

```rt
struct Book {
    title: str
    author: str
    pages: int
    available: bool
}

fn main() {
    let book = Book(title: "Dune", author: "Frank Herbert", pages: 412, available: true)
    print("{book.title} by {book.author}: {book.pages} pages, available: {book.available}")
}
```

```output
Dune by Frank Herbert: 412 pages, available: true
```

The definition creates a new type named `Book`. To create a value of that type,
an *instance*, call the struct's name like a function and give each field a
value. Read a field with a dot: `book.title`.

## Creating instances

Named arguments, as above, can come in any order, and they say what each value
is. When the meaning is obvious, you can also pass the values *positionally*,
in the order the fields are declared:

```rt
struct Book {
    title: str
    author: str
    pages: int
    available: bool
}

fn new_book(title: str, author: str) -> Book {
    Book(title, author, 0, true)
}

fn main() {
    let emma = Book("Emma", "Jane Austen", 474, false)
    let notes = new_book("Notes", "Me")
    print(emma.title, emma.pages, notes.title, notes.available)
}
```

```output
Emma 474 Notes true
```

`new_book` shows a common pattern: a function that builds an instance from a
few parameters and fills in the rest. When a variable has the same name as the
field it fills, RT writes Rust's short form, `Book { title, author, ... }`, in
the generated code.

Text fields are of type `str`, and RT turns the text literals you pass into
owned text for you, as you can see in the generated Rust for `emma`:

```rust
    let emma = Book { title: "Emma".to_string(), author: "Jane Austen".to_string(), pages: 474, available: false };
```

That conversion applies to literals written in the call. If you fill a `str`
field from a variable, declare the variable as `str` (`let title: str = "Dune"`)
or take it as a `str` parameter, as `new_book` does. A plain
`let title = "Dune"` stays a text constant, and Rust reports "expected
`String`, found `&str`"; [Strings](ch08-02-strings.md) explains the
difference.

## Changing fields

To change a field, the whole instance must be in a `var`:

```rt
struct Book {
    title: str
    author: str
    pages: int
    available: bool
}

fn main() {
    var book = Book(title: "Dune", author: "Frank Herbert", pages: 412, available: true)
    book.available = false
    book.pages += 2
    print("{book.title}: {book.pages} pages, available: {book.available}")
}
```

```output
Dune: 414 pages, available: false
```

RT has no way to make only some fields changeable: a `let` instance can't
change at all, and a `var` instance can change any field you can see. Use
[methods](ch05-03-methods.md) and [private fields](#private-fields) when changes
must follow rules.

## Default values

A field can have a default value, written after `=`. You may leave such fields
out when you create an instance. Fields of an optional type `T?` default to
`None` without saying so:

```rt
struct Account {
    owner: str
    balance: float = 0.0
    tags: list[str] = []
    nickname: str?
}

fn main() {
    let a = Account(owner: "Ana")
    let b = Account(owner: "Bo", balance: 12.5, nickname: Some("bobby"))
    print(a)
    print(b)
}
```

```output
Account { owner: "Ana", balance: 0.0, tags: [], nickname: None }
Account { owner: "Bo", balance: 12.5, tags: [], nickname: Some("bobby") }
```

RT fills in the missing fields where the instance is created:

```rust
    let a = Account { owner: "Ana".to_string(), balance: 0.0, tags: Vec::new(), nickname: None };
```

The default is an expression, evaluated each time an instance is created
without that field. Fields with no default and no `?` must always be given; if
you forget one, the compiler tells you which.

## Building one instance from another

Often you want an instance that is like an existing one, with a few fields
changed. Write `..` and the existing instance first, then the fields that
differ:

```rt
struct Account {
    owner: str
    balance: float = 0.0
    tags: list[str] = []
    nickname: str?
}

fn main() {
    let vip = Account(owner: "Cy", tags: ["vip"], balance: 100.0)
    let twin = Account(..vip, owner: "Di")
    print(twin)
    print(vip.owner, vip.tags)
}
```

```output
Account { owner: "Di", balance: 100.0, tags: ["vip"], nickname: None }
Cy ["vip"]
```

`twin` takes every field it doesn't set from `vip`. In Rust, this syntax moves
the remaining fields out of `vip`, and `vip.tags` would no longer be usable
afterwards. In RT, `vip` is handed over like any value, so it is copied because
it is used again, and stays complete:

```rust
    let twin = Account { owner: "Di".to_string(), ..vip.clone() };
```

## Taking an instance apart

A `let` with the struct's name on the left takes an instance apart into
variables. Patterns are positional, like positional construction; `..` skips
the rest:

```rt
struct Book {
    title: str
    author: str
    pages: int
    available: bool
}

fn main() {
    let draft = Book("Notes", "Me", 12, true)
    let Book(title, author, ..) = draft
    print(title, author)
    let Book(pages: n, available: a, ..) = draft
    print(n, a)
}
```

```output
Notes Me
12 true
```

Because positions decide which field goes where, `let Book(title, pages, ..)`
would put the *author* in a variable called `pages`. To pick fields by name,
write `field: variable`, as in the second `let`. The same patterns work in
`match`, which [Chapter 6](ch06-02-match.md) covers.

## Printing and comparing structs

You have already seen that `print` shows a struct with its fields. For bigger
structs, the `#?` format spec prints one field per line:

```rt
struct Book {
    title: str
    author: str
    pages: int
    available: bool
}

fn main() {
    let a = Book("Notes", "Me", 12, true)
    let b = Book("Notes", "Me", 12, true)
    print("{a:#?}")
    print(a == b, a != Book(..b, pages: 13))
}
```

```output
Book {
    title: "Notes",
    author: "Me",
    pages: 12,
    available: true,
}
true true
```

This works because RT gives every struct three standard abilities, as long as
all of its fields have them:

- `Debug`, the field-by-field printing used by `print` and `{x:?}`;
- `Clone`, which is how RT copies the struct;
- `PartialEq`, which makes `==` and `!=` compare all the fields.

In the generated Rust, this is the line above every struct:

```rust
#[derive(Debug, Clone, PartialEq)]
```

You can add more Rust derives with `@derive(...)` above the struct, for
example `@derive(Eq, Hash, PartialOrd)`, and turn the automatic ones off with
`@noderive`. If a field's type can't be cloned, such as a `Mutex`, RT leaves
`Clone` out, and the struct can then be handed over only once, as described in
[Sharing Data Safely](ch04-05-sharing.md). To print a struct your own way
instead of field by field, implement the `Display` trait, shown in
[Traits](ch10-02-traits.md).

## Tuple structs

Sometimes naming every field is more than you need, but you still want a type
of its own. A *tuple struct* has fields without names, accessed by position
with `.0`, `.1` and so on:

```rt
struct Rgb(int, int, int)
struct Celsius(float)
struct Fahrenheit(float)

fn to_fahrenheit(c: Celsius) -> Fahrenheit {
    Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
}

fn main() {
    let orange = Rgb(255, 165, 0)
    print(orange.0, orange.1, orange.2)
    print(orange)
    let boiling = Celsius(100.0)
    print(to_fahrenheit(boiling).0)
    let Rgb(r, g, b) = orange
    print(r + g + b)
}
```

```output
255 165 0
Rgb(255, 165, 0)
212
420
```

`Celsius` and `Fahrenheit` both hold one `float`, but they are different types,
so the compiler catches a mix-up that a plain `float` would let through:

```rt,compile_fail
struct Celsius(float)
struct Fahrenheit(float)

fn to_fahrenheit(c: Celsius) -> Fahrenheit {
    Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
}

fn main() {
    let hot = Fahrenheit(100.0)
    let f = to_fahrenheit(hot)
    print(f.0)
}
```

```text
error[E0308]: mismatched types
  --> src/main.rt:10
   |
10 |     let f = to_fahrenheit(hot)
   |     ^ expected `Celsius`, found `Fahrenheit`
  = note: arguments to this function are incorrect (src/main.rt:10)
  = note: function defined here (src/main.rt:4)
```

Wrapping a single value in a tuple struct this way costs nothing at run time:
`Celsius(100.0)` is stored as a plain `float`.

## Unit structs

A struct can also have no fields at all. Such a *unit struct* carries no data;
the type itself is the information. You create its only value by writing its
name:

```rt
struct Nothing

fn main() {
    let n = Nothing
    print(n, n == Nothing)
}
```

```output
Nothing true
```

Unit structs become useful with traits, where a type can have behavior without
having data. You will see them in [Traits](ch10-02-traits.md).

## Structs own their data

Every field of a struct holds its own value. A `str` field holds its own text,
a `list[T]` field its own list, so a struct is never affected by changes to the
variables you built it from. In the
[previous chapter](ch04-02-values-moves-copies.md#the-rule-the-receiver-gets-its-own-copy),
`Team(name: "red", members: members)` stored a copy of `members`, and pushing
to `members` afterwards did not change the team.

Rust also lets a struct hold *references* to data owned by someone else, but
then the struct needs lifetime annotations, and the compiler checks that the
struct never outlives that data. RT structs hold values, so they don't need
lifetimes. When several structs must share one value, use an `Arc`, as in
[Sharing Data Safely](ch04-05-sharing.md).

## Private fields

Fields are public by default: any code that can see the struct can read and
change them. Write `private` before a field to keep it inside the file that
defines the struct. Other files then have to go through the struct's methods:

```rt
struct Account {
    owner: str
    private balance: float = 0.0

    fn new(owner: str) -> Account {
        Account(owner: owner)
    }

    fn deposit(mut self, amount: float) {
        if amount > 0.0 {
            self.balance += amount
        }
    }

    fn balance(self) -> float {
        self.balance
    }
}

fn main() {
    var acc = Account.new("Ana")
    acc.deposit(25.0)
    acc.deposit(-100.0)
    print("{acc.owner} has {acc.balance()}")
}
```

```output
Ana has 25
```

`deposit` refuses negative amounts, and since no other file can write to
`balance` directly, that rule always holds. `balance()` is a method with the
same name as the field; `acc.balance()` calls the method, while `acc.balance`
would read the field. ([Methods](ch05-03-methods.md) explains `fn` inside a
struct, `self` and `Account.new`.)

Inside one file, privacy changes nothing, which is why the program above can
use everything. It matters once the struct lives in a module of its own. Move
the `Account` struct, unchanged, into `src/bank.rt`, and use it from
`src/main.rt`:

```rt,ignore
use bank.Account

fn main() {
    var acc = Account.new("Ana")
    acc.deposit(25.0)
    acc.balance = 1000000.0
    print(acc.balance())
}
```

Now the line that writes to the field fails:

```text
error[E0616]: field `balance` of struct `Account` is private
  --> src/main.rt:6
  |
6 |     acc.balance = 1000000.0
  |     ^ private field
```

Creating the account with `Account(owner: "Ana")` instead of `Account.new("Ana")`
fails too, even though `balance` has a default, because filling in a private
field is also off limits outside its module:

```text
error[E0451]: field `balance` of struct `Account` is private
  --> src/main.rt:4
  |
4 |     var acc = Account(owner: "Ana")
  |     ^ private field
```

That is why a struct with private fields usually comes with a function such as
`Account.new` in its own file. Modules and privacy are the subject of
[Chapter 7](ch07-04-privacy.md).
