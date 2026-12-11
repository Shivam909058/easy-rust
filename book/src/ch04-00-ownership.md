# Understanding Ownership

Every program has to answer a question that many languages hide from you: when
a piece of data is no longer needed, who cleans it up, and when? Rust's answer
is *ownership*, a small set of rules that the compiler checks before your
program ever runs. Ownership is the reason Rust programs are fast and memory
safe at the same time. It is also the part of Rust that newcomers find hardest.

RT keeps Rust's model underneath. The program that `rt` builds has a single
owner for every value, no garbage collector, and frees memory at precise,
predictable points. What changes is what *you* write. In RT, values behave like
values: when you hand one to a function, a variable, a list or a struct, the
receiver gets its own copy, and your variable stays usable. RT works out the
moves, copies and borrows that Rust needs and writes them for you.

Here is the idea in one program:

```rt
fn shout(text: str) -> str {
    text.to_uppercase()
}

fn main() {
    let name: str = "ada"
    let loud = shout(name)
    print(loud)
    print(name)
}
```

```output
ADA
ada
```

Written the same way in Rust, this program does not compile: passing `name` to
`shout` *moves* it into the function, and the last line then uses a value that
has moved away. In RT it runs, and `name` is still `"ada"`. This chapter
explains how that works, what it costs, and how to avoid the cost when it
matters.

It is worth reading closely even though RT does the work. Knowing what happens
underneath helps you write fast RT code, read the Rust that RT generates, and
understand the few Rust errors that can still reach you.

- [What Is Ownership?](ch04-01-what-is-ownership.md) covers the problems
  ownership solves, the stack and the heap, and Rust's rules, with the errors
  Rust gives when you break them.
- [Values, Moves and Copies in RT](ch04-02-values-moves-copies.md) explains
  RT's value model: when RT moves a value, when it copies one, and what a copy
  costs.
- [Borrowing: ref and mut](ch04-03-borrowing.md) shows how to let a function
  read a big value without copying it, or change the caller's value.
- [Slices](ch04-04-slices.md) covers views into part of a list or a text.
- [Sharing Data Safely](ch04-05-sharing.md) is about data that several parts of
  a program, or several threads, must see and change together.
- [Seeing What RT Does](ch04-06-seeing-what-rt-does.md) teaches you to read the
  generated Rust with `rt emit`, and ends with a table of Rust concepts and
  their RT equivalents.
