# Borrowing: ref and mut

Copies make RT code easy to reason about, but there are two situations where a
copy is the wrong tool:

- You *want* a function to change the caller's value: add points to a player,
  push to a list, fill in a buffer.
- A function only reads a big value, and copying it would be wasted work.

For both, RT lets a function *borrow* the caller's value instead of receiving a
copy. You mark the parameter, and you mark the argument at the call site, so
anyone reading the call can see that no copy is made:

| Parameter | Caller writes | The function gets | Rust |
|---|---|---|---|
| `x: T` | `f(x)` | its own copy | `x: T` |
| `var x: T` | `f(x)` | its own copy, which it may change | `mut x: T` |
| `mut x: T` | `f(mut x)` | the caller's value, to change | `x: &mut T` |
| `ref x: T` | `f(ref x)` | the caller's value, to read | `x: &T` |

## mut: change the caller's value

A `mut` parameter gives the function access to the caller's own variable, and
whatever the function changes, the caller sees:

```rt
struct Player {
    name: str
    score: int
}

fn add_points(mut p: Player, points: int) {
    p.score += points
}

fn main() {
    var ann = Player(name: "Ann", score: 0)
    add_points(mut ann, 10)
    add_points(mut ann, 5)
    print("{ann.name} has {ann.score} points")
}
```

```output
Ann has 15 points
```

In the generated Rust, the parameter is a mutable reference and the argument
borrows the variable:

```rust
pub fn add_points(p: &mut Player, points: i64) {
    p.score += points;
}
```

```rust
    add_points(&mut ann, 10);
    add_points(&mut ann, 5);
```

Nothing is copied: `p` points straight at `ann` for the duration of the call.

The difference between `var` and `mut` parameters is worth seeing side by side.
A `var` parameter is the function's own copy, so changes stay inside the
function; a `mut` parameter is the caller's value:

```rt
fn grow_copy(var xs: list[int]) {
    xs.push(99)
    print("inside grow_copy: {xs}")
}

fn grow_original(mut xs: list[int]) {
    xs.push(99)
}

fn main() {
    var nums = [1, 2]
    grow_copy(nums)
    print("after grow_copy: {nums}")
    grow_original(mut nums)
    print("after grow_original: {nums}")
}
```

```output
inside grow_copy: [1, 2, 99]
after grow_copy: [1, 2]
after grow_original: [1, 2, 99]
```

`mut` works for numbers and other small values too. Rust needs `*n` to reach the
number behind a mutable reference; RT writes that for you, and inside the
function you use `n` like any other variable. To pass a `mut` parameter on to
another function, write `mut` again:

```rt
fn double(mut n: int) {
    n = n * 2
}

fn double_twice(mut n: int) {
    double(mut n)
    double(mut n)
}

fn main() {
    var x = 5
    double(mut x)
    double_twice(mut x)
    print(x)
}
```

```output
40
```

```rust
pub fn double(n: &mut i64) {
    *n = (*n) * 2;
}
pub fn double_twice(n: &mut i64) {
    double(&mut *n);
    double(&mut *n);
}
```

Because the function changes the caller's variable, that variable must be a
`var`. Passing a `let` variable with `mut` is an error:

```rt,compile_fail
struct Player {
    name: str
    score: int
}

fn add_points(mut p: Player, points: int) {
    p.score += points
}

fn main() {
    let p = Player(name: "Ann", score: 0)
    add_points(mut p, 10)
    print(p.score)
}
```

```text
error[E0596]: cannot borrow `p` as mutable, as it is not declared as mutable
  --> src/main.rt:12
   |
12 |     add_points(mut p, 10)
   |     ^ cannot borrow as mutable
  = help: consider changing this to be mutable (src/main.rt:11)
```

### One writer at a time

Rust's rule "one mutable reference at a time" still applies to `mut`
arguments, because the generated code uses real mutable references. You can
pass two different variables as `mut`:

```rt
fn transfer(mut from: int, mut to: int, amount: int) {
    from -= amount
    to += amount
}

fn main() {
    var savings = 100
    var checking = 20
    transfer(mut savings, mut checking, 30)
    print(savings, checking)
}
```

```output
70 50
```

But not the same variable twice in one call:

```rt,compile_fail
fn transfer(mut from: int, mut to: int, amount: int) {
    from -= amount
    to += amount
}

fn main() {
    var savings = 100
    transfer(mut savings, mut savings, 10)
    print(savings)
}
```

```text
error[E0499]: cannot borrow `savings` as mutable more than once at a time
  --> src/main.rt:8
  |
8 |     transfer(mut savings, mut savings, 10)
  |     ^ second mutable borrow occurs here
  = note: first mutable borrow occurs here (src/main.rt:8)
  = note: first borrow later used by call (src/main.rt:8)
```

This is the rule doing its job: inside `transfer`, `from` and `to` would be the
same variable, and code that assumes they are different (like this one) would
quietly compute the wrong thing. In practice you meet this rule rarely in RT,
because a `mut` borrow lasts only for one call.

## ref: read without copying

A `ref` parameter lets a function read the caller's value in place. This is the
fix for the `count_above` example of the previous section, and the right choice
whenever a function only reads a list, a map, a long text or a big struct:

```rt
struct Item {
    name: str
    price: float
}

fn total(ref items: list[Item]) -> float {
    var sum = 0.0
    for it in items {
        sum += it.price
    }
    sum
}

fn cheapest(ref items: list[Item]) -> Item {
    var best = items[0]
    for it in items {
        if it.price < best.price {
            best = it
        }
    }
    best
}

fn main() {
    let cart = [
        Item(name: "tea", price: 4.5),
        Item(name: "bread", price: 2.25),
        Item(name: "jam", price: 3.0),
    ]
    print("total: {total(ref cart):.2}")
    print("cheapest: {cheapest(ref cart).name}")
}
```

```output
total: 9.75
cheapest: bread
```

Neither call copies the cart. A `ref` parameter becomes a shared reference in
Rust; a `ref` list becomes a *slice* reference, `&[Item]`, which accepts a whole
list or part of one (see [Slices](ch04-04-slices.md)):

```rust
pub fn total(items: &[Item]) -> f64 {
    let mut sum = 0.0;
    for it in items.iter() {
        sum += it.price.clone();
    }
    sum
}
pub fn cheapest(items: &[Item]) -> Item {
    let mut best = items[0].clone();
    for it in items.iter() {
        if it.price < best.price {
            best = it.clone();
        }
    }
    best
}
```

Inside a `ref` function, the usual rules still apply to what you hand over:

- `for it in items` walks the caller's list in place (`items.iter()`), with no
  copy of the list.
- Reading `it.price` or `it.name` copies nothing (the `.clone()` on a `float`
  is a free copy).
- Handing an element over, as in `best = it`, copies that one element, because
  the caller still owns the original. `cheapest` copies only the items that were
  the best so far, not the whole cart.
- Handing over the whole parameter, for example returning `items` from a
  function that returns `list[Item]`, copies it (`items.to_owned()`).

A `ref` parameter is read-only. Trying to change it is a compile error:

```rt,compile_fail
struct Player {
    name: str
    score: int
}

fn reset(ref p: Player) {
    p.score = 0
}

fn main() {
    var p = Player(name: "Ann", score: 7)
    reset(ref p)
    print(p.score)
}
```

```text
error[E0594]: cannot assign to `p.score`, which is behind a `&` reference
  --> src/main.rt:7
  |
7 |     p.score = 0
  |     ^ `p` is a `&` reference, so it cannot be written to
  = help: consider changing this to be a mutable reference (src/main.rt:6)
```

If the function should change the player, make the parameter `mut`.

### ref with text and numbers

A `ref` text parameter becomes Rust's `&str`, the borrowed form of text. It
accepts `str` variables and literals alike:

```rt
fn count_vowels(ref text: str) -> int {
    var n = 0
    for c in text.chars() {
        if "aeiou".contains(c) {
            n += 1
        }
    }
    n
}

fn main() {
    let title: str = "ownership and borrowing"
    print(count_vowels(ref title))
    print(count_vowels(ref "tea time"))
}
```

```output
7
4
```

For numbers, `bool` and `char`, `ref` changes nothing: they are copied for free,
so RT passes them by value.

### ref with Rust's own methods

`ref` works on any call, including calls to Rust methods that want a reference
to their argument. `contains` on a text, for example, looks at its argument but
does not keep it:

```rt
fn main() {
    let text: str = "the cat sat"
    let word: str = "cat"
    print(text.contains(ref word))
    print(word)
}
```

```output
true
cat
```

Without `ref`, RT would hand `contains` its own copy of `word`, which is not
what `contains` accepts. When Rust reports that a trait such as `Pattern` "is
not implemented for `String`" and suggests borrowing, adding `ref` is the fix.

## Returning from a function that borrows

In Rust, a function that returns a reference must say which input it borrows
from. That is where lifetimes come from, as you saw in
[What Is Ownership?](ch04-01-what-is-ownership.md). In RT, whatever a function
returns is handed over, so the caller gets a value of its own:

```rt
fn longest(ref a: str, ref b: str) -> str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let first: str = "apple"
    var second: str = "fig"
    let winner = longest(ref first, ref second)
    second = "dragon fruit"
    print(winner, second)
}
```

```output
apple dragon fruit
```

```rust
pub fn longest(a: &str, b: &str) -> String {
    if a.len() >= b.len() {
        a.to_owned()
    } else {
        b.to_owned()
    }
}
```

The result is a copy of the longer text, so it does not depend on `first` or
`second` any more. Changing `second` afterwards is fine. Rust's version would
return a reference into one of the inputs and would refuse to let you change
`second` while `winner` is still in use.

## How this compares to Rust references

`ref` and `mut` *are* Rust references; RT only decides where they go. The
difference is in how long they live. In Rust, a reference is an ordinary value:
you can keep it in a variable, store it in a struct or return it, and the
compiler's lifetime checks follow it everywhere. In RT, a `ref` or `mut` borrow
exists only for the duration of one call. Nothing can keep it, so nothing can
outlive the value it points to, and there is never a lifetime to write.

The trade-off is that a value you want to keep is always a copy. If a struct
needs to hold on to some data, it holds its own copy, not a reference. When you
really need a long-lived reference, Rust's `&T` and `&mut T` types still work in
RT, and so do the lifetime annotations that come with them; most programs never
need them.

| Rust | RT |
|---|---|
| `fn f(x: &T)`, called as `f(&x)` | `fn f(ref x: T)`, called as `f(ref x)` |
| `fn f(x: &mut T)`, called as `f(&mut x)` | `fn f(mut x: T)`, called as `f(mut x)` |
| `fn f(x: &str)` | `fn f(ref x: str)`, or `fn f(x: str)` if a copy is fine |
| `fn f(x: &[T])` | `fn f(ref x: list[T])` |
| `fn f(mut x: T)` | `fn f(var x: T)` |
| `&self`, `&mut self`, `self` | `self`, `mut self`, `own self` ([Methods](ch05-03-methods.md)) |
| returning `&T` with a lifetime | returning `T`: the caller gets a copy |

Methods follow the same idea: a method declared with `self` reads the value it
is called on, and one declared with `mut self` changes it. You will write both
in [Chapter 5](ch05-00-structs.md).
