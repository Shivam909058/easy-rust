# Comparing Performance: Loops vs. Iterators

Does the nicer iterator style make the program slower? The answer is no, and it
is worth knowing why, so that you can choose by readability.

## A test you can run

Search the text of a long book for a word, once with a `for` loop and once with
an iterator chain, and count the matching lines. The program below builds a
large text itself, so that you do not need a file. It checks that both versions
find the same number, and prints the timings only on request, because timings
vary from run to run.

```rt
use std.time.Instant

fn count_with_loop(ref text: str, ref word: str) -> int {
    var count = 0
    for line in text.lines() {
        if line.contains(word) {
            count += 1
        }
    }
    count
}

fn count_with_iterator(ref text: str, ref word: str) -> int {
    text.lines().filter(|line| line.contains(word)).count() as int
}

fn main() {
    var text = ""
    for i in 0..200000 {
        text.push_str(ref "line {i} has a frog in it\n")
        text.push_str(ref "line {i} has nothing\n")
    }

    let started = Instant.now()
    let a = count_with_loop(ref text, ref "frog")
    let loop_time = started.elapsed()

    let started = Instant.now()
    let b = count_with_iterator(ref text, ref "frog")
    let iterator_time = started.elapsed()

    print("loop: {a}, iterator: {b}")
    print("same answer: {a == b}")
    if std.env.var("SHOW_TIMES").is_ok() {
        print("loop took {loop_time:?}, iterator took {iterator_time:?}")
    }
}
```

```output
loop: 200000, iterator: 200000
same answer: true
```

To see the times, run it in release mode (an optimized build) with the
variable set:

```sh
SHOW_TIMES=1 rt run --release
```

The two numbers come out nearly the same, with the iterator version sometimes a
little faster, sometimes a little slower. Do not read anything into small
differences; they are noise. The Rust Book runs a larger experiment with a
whole novel and reaches the same result.

## Why: zero-cost abstractions

Iterators are a *zero-cost abstraction*: using them costs nothing extra at run
time compared with writing the loop by hand. Bjarne Stroustrup, the author of
C++, put it this way: what you do not use, you do not pay for, and what you do
use, you could not code any better by hand.

How can that be? The `filter(..).count()` chain is made of small types and
closures, and the compiler knows all of them at build time. It inlines each
`next` call and each closure, and what remains is a plain loop with an `if`:
the loop you would have written. Nothing is looked up while the program runs;
there are no function pointers to follow and no memory allocated for the
intermediate steps. That is also why an iterator chain with five adapters does
not make five passes: it is a single pass.

The compiler can often do better than a hand-written loop. When the chain has
a known length, for example when you add up the first twenty values, it can
unroll the loop: copy the body several times and remove the checks that
the loop would otherwise do on each round. Tricks like this are applied to
iterators the same way as to loops, so you never have to choose between a clean
program and a fast one.

## What does cost something

Iterators are free, but copying is not. RT adds a copy when you use a value
again after handing it over (see
[seeing what RT does](ch04-06-seeing-what-rt-does.md)). A copy of a number is
free; a copy of a large list or text is not. In code that handles big data, or
runs inside a hot loop:

- pass `ref` parameters, so that the function borrows;
- use `iter()` instead of `into_iter()` when you need the list again;
- avoid `to_string()` and `clone()` on every item when a borrow is enough.

`minigrep`'s `search` copies each matching line with `to_string()`. That is the
right trade for a tool whose results are printed once. If it were a hot path,
you could return an iterator of borrowed lines instead.

And measure before you tune. Use a release build, since debug builds are slow
on purpose:

```sh
rt run --release
```

## Summary

Closures capture what they need and come in three flavors, `Fn`, `FnMut` and
`FnOnce`. Iterators process items lazily, through adapters such as `map` and
`filter`, until a consuming method such as `sum` or `collect` runs them. You
rewrote part of `minigrep` with them and saw that, at run time, iterators
and loops come out as the same machine code: write whichever reads better.

With these tools you can write programs that are both high-level and fast. The
next chapter looks at what else the tooling can do:
[more about rt and crates.io](ch14-00-more-about-rt.md).
