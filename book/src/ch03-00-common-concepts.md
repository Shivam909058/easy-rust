# Common Programming Concepts

This chapter covers the ideas that nearly every programming language has, and
shows how each one works in RT: variables, basic types, functions, comments and
control flow. You already know most of them from other languages. What you will
learn here is how RT spells them, and the few places where RT differs from what
you might expect.

Here is a small program that uses all five:

```rt
// FizzBuzz: print a word for multiples of 3 and 5, and the number otherwise.
const LIMIT: int = 6

fn label(n: int) -> str {
    if n % 15 == 0 {
        "FizzBuzz"
    } else if n % 3 == 0 {
        "Fizz"
    } else if n % 5 == 0 {
        "Buzz"
    } else {
        str(n)
    }
}

fn main() {
    for n in 1..=LIMIT {
        print(label(n))
    }
}
```

```output
1
2
Fizz
4
Buzz
Fizz
```

`LIMIT` is a constant, `label` is a function with a parameter and a return
type, `n % 15 == 0` is an expression with a type, `if` chooses between values,
`for` repeats, and the first line is a comment. You will understand every line
of it by the end of this chapter.

- [Variables and Mutability](ch03-01-variables.md) explains `let`, `var`,
  constants and shadowing.
- [Data Types](ch03-02-data-types.md) covers numbers, booleans, characters and
  text, tuples, lists, and how to convert between types.
- [Functions](ch03-03-functions.md) covers parameters, return values, and the
  difference between statements and expressions.
- [Comments](ch03-04-comments.md) covers `//`, `/* */` and the `///` comments
  that become documentation.
- [Control Flow](ch03-05-control-flow.md) covers `if`, `loop`, `while` and
  `for`, with ranges, labels and values returned from loops.

## Keywords

Like every language, RT reserves some words for itself: `fn`, `let`, `var`,
`if`, `for` and a few dozen more. You cannot use them as the names of your
variables or functions. [Appendix A](appendix-01-keywords.md) has the full
list.
