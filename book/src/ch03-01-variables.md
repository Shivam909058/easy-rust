# Variables and Mutability

RT has two ways to create a variable, and they differ in one thing: whether the
variable can change later. A variable made with `let` keeps its value for good.
A variable made with `var` can be given a new one. This section shows what that
means, why RT starts from "fixed", and two related tools: constants and
shadowing.

## Fixed and changeable variables

Try to change a `let` variable:

```rt,compile_fail
fn main() {
    let x = 5
    print("The value of x is: {x}")
    x = 6
    print("The value of x is: {x}")
}
```

The compiler refuses, before the program ever runs:

```text
error[E0384]: cannot assign twice to immutable variable `x`
  --> src/main.rt:4
  |
4 |     x = 6
  |     ^ cannot assign twice to immutable variable
  = note: first assignment to `x` (src/main.rt:2)
  = help: consider making this binding mutable (src/main.rt:2)
```

"Immutable" means "can't change", and "binding mutable" in the `help` line is
Rust's way of saying `var`. The error is a mistake you made, caught early.

Why fixed by default? When you read `let x = 5`, you know that `x` is 5 on every
line below it. You do not have to scan the rest of the function for something
that might have changed it, and in a program with many parts, or many threads,
that guarantee prevents whole families of bugs.

Changing values is still useful, and `var` is how you ask for it:

```rt
fn main() {
    var x = 5
    print("The value of x is: {x}")
    x = 6
    print("The value of x is: {x}")
}
```

```output
The value of x is: 5
The value of x is: 6
```

A good habit is to start with `let` and switch to `var` when the program needs
it, for a counter or a running total. Then every `var` in your code tells the
reader "this one changes".

A `var` can get a new value, but not a value of a different type. Assigning
`"six"` to `x` above would be an error, because `x` holds an integer.

A `let` fixes more than the name. The value itself cannot be changed through
it, so `let names = ["Ana", "Bo"]` followed by `names.push("Cy")` is an error
too, and [Chapter 4](ch04-02-values-moves-copies.md#changing-values-var) shows
it.

RT follows Rust's naming conventions: variables and functions are written in
`snake_case`, with lowercase words joined by underscores. The compiler warns when
a name breaks the convention, for example `myVar`.

## Constants

A *constant* also never changes, but it differs from a `let` variable in a few
ways:

- You declare it with `const`, and it cannot be made changeable. There is no
  `const var`.
- A constant can be declared anywhere, including outside every function, which
  makes it visible to the whole file. A `let` has to be inside a function.
- Its value must be known when the program is compiled: a literal, or
  arithmetic on literals and other constants. The result of a function call or
  of anything computed while the program runs is not allowed.
- By convention its name is written in `SCREAMING_SNAKE_CASE`.

```rt
const SECONDS_PER_HOUR: int = 60 * 60
const MAX_PLAYERS = 4
const GREETING: str = "hello"

fn main() {
    let session: int = 3 * SECONDS_PER_HOUR
    print("{GREETING}: a session lasts {session} seconds")
    print("at most {MAX_PLAYERS} players")
}
```

```output
hello: a session lasts 10800 seconds
at most 4 players
```

RT must know a constant's type when it translates the file. For a plain
literal, such as `MAX_PLAYERS = 4`, it works the type out. For anything else,
such as `60 * 60`, write the type after the name, as `SECONDS_PER_HOUR` does. A
`str` constant is fixed text built into the program, which Rust calls a `&str`.
Where an owned `str` is needed, for instance to store it in a struct field, write
`GREETING.to_string()`.

Constants are the right home for a value that has a meaning and appears in
several places: a limit, a rate, the number of seconds in three hours. Giving
it a name documents what it is, and when the value changes, you change it
once.

## Shadowing

You can declare a new variable with the same name as an earlier one. The new
variable *shadows* the first: from that line on, the name means the new one.

```rt
fn main() {
    let x = 5
    let x = x + 1
    if x > 0 {
        let x = x * 2
        print("The value of x in the inner scope is: {x}")
    }
    print("The value of x is: {x}")
}
```

```output
The value of x in the inner scope is: 12
The value of x is: 6
```

The first `let` makes `x` equal to 5. The second makes a new `x` from the old
one, so it is 6. Inside the `if`, a third `let` shadows `x` again, with 12. That
shadow lasts only until the closing brace; after it, `x` is 6 once more.

Shadowing is not the same as `var`. It makes a new variable, so you must write
`let` each time, and an accidental assignment is still an error. And because
the variable is new, it can have a different type:

```rt
fn main() {
    let spaces = "   "
    let spaces = spaces.len()
    print("{spaces} spaces")
}
```

```output
3 spaces
```

The first `spaces` is text, and the second is the length of that text. The name
stays the same, and you do not need `spaces_text` and `spaces_count`.
You used this in [Chapter 2](ch02-00-guessing-game.md), where `guess` first held
text and then a number.

With `var`, the same change is an error, because a variable keeps its type:

```rt,compile_fail
fn main() {
    var spaces = "   "
    spaces = spaces.len()
    print(spaces)
}
```

```text
error[E0308]: mismatched types
  --> src/main.rt:3
  |
3 |     spaces = spaces.len()
  |     ^ expected `String`, found `usize`
  = note: expected due to this value (src/main.rt:2)
  = help: try using a conversion method (src/main.rt:3)
```

The error uses Rust's names for two types: `String` is RT's `str`, and `usize`
is the type of lengths and indexes. The next section lists all of the names.
