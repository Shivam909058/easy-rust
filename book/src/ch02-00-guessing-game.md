# Programming a Guessing Game

Let's jump into RT by building a small project together. This chapter shows
several common ideas in a real program: `let` and `var`, `match`, methods,
loops, error handling with `?`, and using a crate from the Rust ecosystem. Do
not worry about understanding every detail. Later chapters explain each idea
properly. Here you get to use them.

The program is a classic: a guessing game. It picks a random whole number from
1 to 100, and you guess it. After each guess, it says whether you were too low
or too high, and when you are right, it congratulates you and exits.

## Setting up a new project

Create a project and go into it:

```console
$ rt new guessing_game
$ cd guessing_game
```

The program that `rt new` wrote prints a greeting. You will replace it step by
step. Because this program reads input, the examples show what you would type
in a `stdin` block, between the program and its output.

## Processing a guess

The first part asks for a guess, reads it and prints it back:

```rt
use std.io

fn main() -> ! {
    print("Guess the number!")
    print("Please input your guess.")

    var guess = ""
    io.stdin().read_line(mut guess)?
    print("You guessed: {guess.trim()}")
}
```

```stdin
6
```

```output
Guess the number!
Please input your guess.
You guessed: 6
```

There is a lot in these few lines, so let's take them one at a time.

`use std.io` brings the input and output module of Rust's standard library into
scope, so you can write `io.stdin()`. RT writes paths with dots where Rust uses
`::`. [Chapter 7](ch07-03-paths-and-use.md) covers `use`.

`fn main() -> !` declares a `main` that can fail. The `!` after the arrow reads
"returns nothing, but may return an error". We need it because of the `?` two
lines down.

`var guess = ""` creates a variable. `let` makes a variable that never changes;
`var` makes one that can. We need to change `guess`, because reading input
fills it in. The value `""` is empty text, and the variable will hold a `str`.
[Variables and Mutability](ch03-01-variables.md) explains `let` and `var`.

`io.stdin().read_line(mut guess)?` is the line that reads input. `io.stdin()`
gives you a handle on the standard input, the keyboard. `read_line` reads one
line and adds it to the end of `guess`, newline included. Writing `mut guess`
hands over the variable itself instead of a copy, which is what lets
`read_line` change it. Rust spells this `&mut guess`:

```rust
    let mut guess = "".to_string();
    io::stdin().read_line(&mut guess)?;
```

Reading can fail, for instance if the input is closed. Putting `?` after the
call means: if it failed, stop `main` here and report the error; if it
worked, carry on. [Chapter 9](ch09-00-error-handling.md) covers errors.

Finally, `"You guessed: {guess.trim()}"` inserts the guess into the message.
`trim()` removes the newline and any spaces around the text.

## Turning the guess into a number

`guess` is text, but the secret number will be a number, and you cannot compare
the two. This version converts the guess and compares it with a secret that we
fix at 42 for now, so that the output is predictable:

```rt
use std.cmp.Ordering
use std.io

fn main() -> ! {
    let secret: int = 42
    print("Please input your guess.")

    var guess = ""
    io.stdin().read_line(mut guess)?
    let guess: int = guess.trim().parse()?

    match guess.cmp(ref secret) {
        Ordering.Less => print("Too small!")
        Ordering.Greater => print("Too big!")
        Ordering.Equal => print("You win!")
    }
}
```

```stdin
50
```

```output
Please input your guess.
Too big!
```

The line `let guess: int = guess.trim().parse()?` makes a new variable, also called
`guess`, that holds a number. RT lets a new `let` reuse the name of an earlier
variable, which is called *shadowing*. It saves you from inventing names such as
`guess_text` and `guess_number` ([Chapter 3](ch03-01-variables.md) has more).
`parse` converts text to another type, and the `: int` after the name says
which one. Parsing can fail, so it ends in `?` as well.

The `match` compares the numbers. `guess.cmp(ref secret)` returns an `Ordering`,
another type from the standard library, which the first `use` line brings in.
An `Ordering` is `Less`, `Greater` or `Equal`. `ref secret` gives `cmp` a
read-only view of `secret` instead of a copy; Rust spells it `&secret`, and
[Chapter 4](ch04-03-borrowing.md) explains it. A `match` runs the first arm
whose pattern fits the value. Here exactly one does, so exactly one message
prints. [Chapter 6](ch06-02-match.md) covers `match` in depth.

What happens if you type something that is not a number? The `?` after `parse`
stops the program with an error:

```console
$ rt run
Please input your guess.
abc
Error: invalid digit found in string
```

That is not a friendly way to end a game, and we will fix it next.

## Allowing several guesses

A `loop` repeats its body until something says `break`. Wrapping the guessing
code in one gives the player more than one try. At the same time, a `match` on
the result of `parse` can skip a bad guess instead of stopping the program:

```rt
use std.cmp.Ordering
use std.io

fn main() -> ! {
    print("Guess the number!")
    let secret: int = 42

    loop {
        print("Please input your guess.")

        var guess = ""
        io.stdin().read_line(mut guess)?

        let guess = match guess.trim().parse::<int>() {
            Ok(n) => n
            Err(_) => continue
        }

        print("You guessed: {guess}")

        match guess.cmp(ref secret) {
            Ordering.Less => print("Too small!")
            Ordering.Greater => print("Too big!")
            Ordering.Equal => {
                print("You win!")
                break
            }
        }
    }
}
```

```stdin
abc
50
30
42
```

```output
Guess the number!
Please input your guess.
Please input your guess.
You guessed: 50
Too big!
Please input your guess.
You guessed: 30
Too small!
Please input your guess.
You guessed: 42
You win!
```

`parse` does not return a number. It returns a *result*: `Ok(number)` when the
text was a number, and `Err(error)` when it was not. The `match` handles both
cases. `Ok(n) => n` gives the number to `let guess`. `Err(_) => continue` ignores
the details of the error (`_` matches anything) and starts the loop again.
That is why the first guess, `abc`, is followed by another prompt and no
"You guessed" line.

`::<int>` after `parse` names the type to parse into. Here there is no
annotation on `let guess` to say it, so we say it on the call.

When the guess is right, the `Equal` arm prints the message and runs `break`,
which leaves the loop. The loop is the last thing in `main`, so the program
ends.

## Picking a random secret number

A fixed secret is not much of a game. RT has no random numbers built in, but
the Rust ecosystem has the `rand` crate. A *crate* is a package of code, and
`rt add` adds one to your project:

```console
$ rt add rand@0.9
      Adding rand v0.9 to dependencies
```

(It prints more lines, listing the crate's optional features and the packages
it pulled in.) `rt add` edited the `[dependencies]` section of `rt.toml`:

```toml
[dependencies]
anyhow = "1.0"
rand = "0.9"
```

`"0.9"` means any version of `rand` that is compatible with 0.9. The next build
downloads the crate and everything it needs, and `rt` records the exact
versions it chose in `rt.lock`. Later builds keep using them, so your program
builds the same way from one day to the next.

Here is the finished game. It differs from the previous version in the `use`
line that brings in the `Rng` trait, in how `secret` is made, and in a check for
the end of the input:

```rt,no_run
use rand.Rng
use std.cmp.Ordering
use std.io

fn main() -> ! {
    print("Guess the number!")
    let secret: int = rand.rng().random_range(1..=100)

    loop {
        print("Please input your guess.")

        var guess = ""
        if io.stdin().read_line(mut guess)? == 0 {
            break
        }

        let guess = match guess.trim().parse::<int>() {
            Ok(n) => n
            Err(_) => continue
        }

        print("You guessed: {guess}")

        match guess.cmp(ref secret) {
            Ordering.Less => print("Too small!")
            Ordering.Greater => print("Too big!")
            Ordering.Equal => {
                print("You win!")
                break
            }
        }
    }
}
```

`rand.rng()` gives you a random number generator, and `random_range(1..=100)`
asks it for a number from 1 to 100. The range `1..=100` includes both ends.
Calling `random_range` needs the `Rng` trait in scope, which is what
`use rand.Rng` does ([Chapter 10](ch10-02-traits.md) covers traits). The
`: int` on `secret` matters: without it, Rust would pick a smaller number type
for the range, and comparing it with `guess` would not compile.

`read_line` returns how many bytes it read, and `0` means the input has ended,
for example because you pressed Ctrl-D. Without the check, the game would ask
for guesses forever. With it, the program quits.

Run it and play a few rounds. Yours will pick a different number, so your
session will differ:

```console
$ rt run
Guess the number!
Please input your guess.
50
You guessed: 50
Too small!
Please input your guess.
75
You guessed: 75
Too big!
Please input your guess.
sixty
Please input your guess.
62
You guessed: 62
You win!
```

## Summary

This project introduced a lot of RT in one go. You used `let`, `var` and
shadowing; read from the keyboard; converted text to a number and handled the
case where that fails; compared values with `match`; repeated with `loop`,
`break` and `continue`; and added an outside crate with `rt add`.

The next chapters take each idea apart. [Chapter 3](ch03-00-common-concepts.md)
covers variables, types, functions and control flow. [Chapter 4](ch04-00-ownership.md)
explains what `mut guess` and `ref secret` really do. [Chapter 6](ch06-00-enums.md)
covers `match`, and [Chapter 9](ch09-00-error-handling.md) covers `?` and
results.
