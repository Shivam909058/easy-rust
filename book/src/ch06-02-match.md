# The match Expression

`match` compares a value with a list of *patterns*, from top to bottom, and
runs the first *arm* whose pattern fits. A pattern can be a plain value, a
name that takes whatever is there, a range, an enum variant that opens up the
data inside it, or a combination of these.

```rt
enum Command {
    Insert(text: str)
    Delete(count: int)
    Move(dx: int, dy: int)
    Undo
}

fn describe(cmd: Command) -> str {
    match cmd {
        Insert(text) => "insert \"{text}\""
        Delete(count) => "delete {count} characters"
        Move(dx, dy) => "move by {dx},{dy}"
        Undo => "undo the last change"
    }
}

fn main() {
    print(describe(Command.Insert("hello")))
    print(describe(Command.Delete(3)))
    print(describe(Command.Move(dx: -2, dy: 0)))
    print(describe(Command.Undo))
}
```

```output
insert "hello"
delete 3 characters
move by -2,0
undo the last change
```

An arm is `pattern => expression`, one per line. `match` is an expression, so
its value is the value of the arm that ran, and it can be the last line of a
function, as here, or the right side of a `let`. All arms must produce the same
type. An arm that needs several statements uses a block, `=> { ... }`, whose
last line is its value.

In a variant's pattern, names are matched by position, like the arguments of
a call: `Move(dx, dy)` binds the first field to `dx` and the second to `dy`.
Two shorthands skip data you don't need: `_` ignores one field, `..` ignores
all the rest, so `Move(_, dy)` and `Move(..)` are both valid patterns.

## Every case must be covered

A `match` must be *exhaustive*: for every possible value, some arm has to fit.
Forget a variant and the program does not build:

```rt,compile_fail
enum Light {
    Red
    Yellow
    Green
}

fn action(light: Light) -> str {
    match light {
        Light.Red => "stop"
        Light.Yellow => "slow down"
    }
}

fn main() {
    print(action(Light.Green))
}
```

```text
error[E0004]: non-exhaustive patterns: `Light::Green` not covered
  --> src/main.rt:8
  |
8 |     match light {
  |     ^ pattern `Light::Green` not covered
  = note: `Light` defined here (src/main.rt:1)
  = note: the matched value is of type `Light`
  = help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown (src/main.rt:10)
```

This check is the main reason to prefer enums over strings or numbers for
"one of these": add a variant later and the compiler lists every `match` that
has to learn about it. Adding the missing arm, `Light.Green => "go"`, fixes the
program.

When you really want "everything else", end the `match` with a catch-all. A
name binds the value (`other => ...`), and `_` ignores it (`_ => ...`). A
catch-all also switches the check off for the cases it covers, so a variant
added later silently lands in it. Use one when the leftover cases really are
alike, not as a way to silence the compiler.

## Guards, alternatives and ranges

More tools for patterns, all in one program:

```rt
fn classify(n: int) -> str {
    match n {
        0 => "zero"
        1 | 2 | 3 => "a few"
        4..=9 => "several"
        x if x < 0 => "negative, {x}"
        _ => "many"
    }
}

fn main() {
    for n in [0, 2, 7, -4, 100] {
        print("{n}: {classify(n)}")
    }
}
```

```output
0: zero
2: a few
7: several
-4: negative, -4
100: many
```

- `1 | 2 | 3` matches any of the alternatives.
- `4..=9` matches a range, both ends included. `4..9` leaves out the 9.
- `x if x < 0` is a *guard*: the arm fits only when the pattern fits and the
  condition is true. The name `x` is available in the condition and in the arm.
- The compiler does not look inside guards, so after guarded arms you still
  need an arm that catches everything left, here the final `_`.

Guards combine with enum data. Patterns can include fixed values, such as the
`0, 0` in `Move(0, 0)`, and an arm can cover several variants with `|`:

```rt
enum Command {
    Insert(text: str)
    Delete(count: int)
    Move(dx: int, dy: int)
    Undo
}

fn check(cmd: Command) -> str {
    match cmd {
        Delete(n) if n > 100 => "refusing to delete {n} characters"
        Delete(n) => "deleting {n}"
        Move(0, 0) => "standing still"
        Move(dx, _) if dx < 0 => "moving left"
        Move(..) => "moving"
        Insert(text) if text.is_empty() => "nothing to insert"
        Insert(_) | Undo => "fine"
    }
}

fn main() {
    let cmds = [Command.Delete(500), Command.Delete(2), Command.Move(0, 0)]
    for cmd in cmds {
        print(check(cmd))
    }
    print(check(Command.Move(-1, 4)), check(Command.Insert("")), check(Command.Undo))
}
```

```output
refusing to delete 500 characters
deleting 2
standing still
moving left nothing to insert fine
```

Arms are tried in order, so put the specific ones first. `Delete(n)` comes after
`Delete(n) if n > 100`, otherwise the guarded arm could never run.

## Text, characters and tuples

Patterns work on text and characters, too. When an arm uses a text literal,
RT matches the value as text, so a `str` variable works with literals:

```rt
fn run(line: str) -> str {
    match line {
        "start" | "go" => "starting"
        "stop" => "stopping"
        other if other.is_empty() => "empty line"
        other => "unknown command {other}"
    }
}

fn main() {
    print(run("go"), run("stop"), run("fly"))
    match (3, "pm") {
        (12, _) => print("noon")
        (h, "pm") => print("{h} in the evening")
        (h, _) => print("{h} in the morning")
    }
}
```

```output
starting stopping unknown command fly
3 in the evening
```

The last `match` looks at a tuple, which lets one `match` test two values at
once. Characters work like numbers and text: `'a'..='z'` is a range of
characters, and `'a' | 'e'` lists alternatives.

## Matching optional values

`T?` is an enum like any other, so `match` handles it with `Some(x)` and
`None`, and patterns nest: `Some(Move(dx, dy))` looks for a `Some` that holds a
`Move`. To match text inside an optional text, turn the `str?` into a view with
`as_deref()` first, so literals can match:

```rt
enum Command {
    Insert(text: str)
    Move(dx: int, dy: int)
}

fn greeting(name: str?) -> str {
    match name.as_deref() {
        Some("admin") => "welcome back, administrator"
        Some(n) => "hello, {n}"
        None => "hello, stranger"
    }
}

fn first_move(cmds: list[Command]) -> str {
    match cmds.first() {
        Some(Move(dx, dy)) => "starts by moving {dx},{dy}"
        Some(_) => "starts with something else"
        None => "no commands"
    }
}

fn main() {
    print(greeting(Some("admin")), greeting(Some("Ana")), greeting(None))
    print(first_move([Command.Move(1, 2), Command.Insert("x")]))
    print(first_move([Command.Insert("x")]))
    print(first_move([]))
}
```

```output
welcome back, administrator hello, Ana hello, stranger
starts by moving 1,2
starts with something else
no commands
```

## match and copies

A `match` whose patterns bind names hands the value over, so the rules from
[Values, Moves and Copies](ch04-02-values-moves-copies.md) apply: RT copies the
value if you use it again later, and moves it on its last use. A `match`
whose patterns bind nothing, such as one over variants without data, only looks
at the value and copies nothing. In the generated Rust, the difference is in
the first line:

```rust
match self {                // `match self { Red => 30 ... }`: nothing bound
    // ...
}
match name.clone() {        // `match name { Some(n) => ... }`, and `name` is used later
    // ...
}
```

The copy is of the whole matched value, which is cheap for the small data most
enums carry. When a variant holds something big and the `match` sits in a hot
loop, `rt emit` shows you the `.clone()`, and
[Borrowing](ch04-03-borrowing.md) shows how to avoid copies.
