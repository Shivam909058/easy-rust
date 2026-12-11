# Closures: Functions That Capture Their Environment

A *closure* is a function without a name. You can store it in a variable, pass
it to a function, return it from one, and, unlike a `fn`, it can use the
variables that were in scope where you wrote it.

## Capturing the environment

Say a program lets a user pick a color theme, and falls back to a default when
they have not chosen one. The default depends on a setting of the program, so a
fixed value does not do:

```rt
struct Settings {
    dark_mode: bool
    theme: str?
}

fn default_theme(ref settings: Settings) -> str {
    if settings.dark_mode { "night" } else { "day" }
}

fn main() {
    let settings = Settings(dark_mode: true, theme: None)
    let theme = settings.theme.clone().unwrap_or_else(|| default_theme(ref settings))
    print("theme: {theme}")

    let chosen = Settings(dark_mode: true, theme: Some("forest"))
    let theme = chosen.theme.clone().unwrap_or_else(|| default_theme(ref chosen))
    print("theme: {theme}")
}
```

```output
theme: night
theme: forest
```

`unwrap_or_else` takes a closure. If the option holds a value, it returns it and
never calls the closure. If it is `None`, it calls the closure and returns the
result. The closure `|| default_theme(ref settings)` has no parameters, so
there is nothing between the bars, and it uses `settings` without being
given it. That is capturing. The closure borrows `settings` immutably.

(`.clone()` on `theme` is there because `unwrap_or_else` consumes the option.
RT would add the copy for you if you used `settings` again later; writing it
shows what happens.)

Compare with `unwrap_or`, which takes a plain value: it always computes the
fallback, even when it is not needed. A closure runs only when it is called, so
it is the right tool for fallbacks that cost something.

## Closure type inference and annotation

A `fn` needs types on its parameters and return value, because it is part of an
interface other code relies on. A closure is short and used in one place, so
the compiler can infer the types from the first use. You may still write them:

```rt
fn main() {
    let add_one_full = |x: int| -> int { x + 1 }
    let add_one_short = |x: int| x + 1
    let add_one_inferred = |x| x + 1

    print(add_one_full(1))
    print(add_one_short(2))
    print(add_one_inferred(3))
}
```

```output
2
3
4
```

All three are the same closure with different amounts of detail. A closure with
a body of one expression needs no braces. An inferred closure has its types
fixed by its first call; a second call with a different type is an error:

```rt,compile_fail
fn main() {
    let identity = |x| x
    let a = identity("text")
    let b = identity(5)
    print(a)
    print(b)
}
```

The first call fixes `x` as a `str`, so the second call, with a number, fails
with "mismatched types".

## Capturing by borrow, by mutable borrow, or by move

A closure can use a captured value in three ways, and it picks the least it
needs:

1. borrow it to read it;
2. borrow it mutably to change it;
3. take ownership of it.

Reading only:

```rt
fn main() {
    let list = [1, 2, 3]
    print("before: {list}")

    let show = || print("from closure: {list}")

    print("between: {list}")
    show()
    print("after: {list}")
}
```

```output
before: [1, 2, 3]
between: [1, 2, 3]
from closure: [1, 2, 3]
after: [1, 2, 3]
```

Several immutable borrows can exist together, so the program can use `list`
while `show` exists.

Changing the value needs a mutable borrow, and the closure variable must be
declared with `var` since calling it changes its state:

```rt
fn main() {
    var list = [1, 2, 3]
    print("before: {list}")

    var add_item = || list.push(4)
    add_item()

    print("after: {list}")
}
```

```output
before: [1, 2, 3]
after: [1, 2, 3, 4]
```

Between the closure's definition and its last call, nothing else may use `list`:
a mutable borrow excludes every other one. A `print("{list}")` between the two
lines would not compile. After the last call of `add_item` the borrow ends, so
the last `print` is fine. This is the same rule as in
[borrowing](ch04-03-borrowing.md), applied to a closure.

## Moving ownership into a closure

Put `move` before the bars to force the closure to take ownership of what it
uses. This matters when the closure outlives the code that made it. The classic
case is a new thread:

```rt
fn main() {
    let list = [1, 2, 3]
    print("before: {list}")

    let worker = std.thread.spawn(move || print("from thread: {list}"))
    worker.join().expect("thread failed")
}
```

```output
before: [1, 2, 3]
from thread: [1, 2, 3]
```

The thread may keep running after `main` finishes with `list`, so it cannot only
borrow it; it needs its own. In Rust, if you also wanted to use `list` after
spawning, you would have to write `list.clone()` first and move the clone. In RT
you do not have to:

```rt
fn main() {
    let name: str = "worker"
    let task = std.thread.spawn(move || print("hello from {name}"))
    task.join().expect("thread failed")
    print("main still has {name}")
}
```

```output
hello from worker
main still has worker
```

`name` is used again after the `move` closure, so RT gives the closure its own
copy. If you do not use it again, the value is moved and no copy is made. See
[sharing](ch04-05-sharing.md) for the rule.

## The Fn traits

What a closure does with its captured values decides which of three traits it
has. Functions that accept closures say which one they need. Think of them as
three promises:

| Trait | What the closure does | How often it can be called |
|---|---|---|
| `FnOnce` | may move a captured value out | at least once; maybe only once |
| `FnMut` | changes captured values, moves none out | many times |
| `Fn` | only reads captured values, or captures nothing | many times, even at the same time from several places |

Every closure can be called once, so every closure is `FnOnce`. A closure that
does not move values out is also `FnMut`. One that does not change anything is
also `Fn`. The traits are nested: `Fn` is the strictest promise.

`unwrap_or_else` asks for `FnOnce`, since it calls the closure at most once. The
closure below returns its captured `str`, which moves it out. That is fine for
`FnOnce`:

```rt
fn run_once<F: FnOnce() -> str>(f: F) -> str {
    f()
}

fn main() {
    let greeting: str = "hello"
    let result = run_once(move || greeting)
    print(result)
}
```

```output
hello
```

`sort_by_key` calls its closure once per element, so it needs `FnMut`. This
closure counts how often it ran; counting changes a captured variable, so it is
`FnMut`:

```rt
fn main() {
    var words = ["pear", "fig", "banana"]
    var calls = 0

    words.sort_by_key(|w| {
        calls += 1
        w.len()
    })

    print(words)
    print("closure was called: {calls > 0}")
}
```

```output
["fig", "pear", "banana"]
closure was called: true
```

How many times the closure runs is up to the sorting algorithm, so the example
prints only whether it ran.

## Writing functions that take closures

Your own functions can accept closures. A parameter of type `fn(A) -> B` means
"any closure or function that takes an `A` and returns a `B`", and works for
closures that only read their surroundings:

```rt
fn apply_twice(f: fn(int) -> int, x: int) -> int {
    f(f(x))
}

fn main() {
    let step = 3
    print(apply_twice(|n| n + step, 10))
}
```

```output
16
```

For a closure that changes its environment, say so with `impl FnMut`, and make
the parameter `var` because calling it changes it:

```rt
fn call_twice(var f: impl FnMut()) {
    f()
    f()
}

fn main() {
    var count = 0
    call_twice(|| { count += 1 })
    print("count: {count}")
}
```

```output
count: 2
```

And to return a closure, use `impl Fn(..)`, with `move` so that it owns what it
captured:

```rt
fn make_adder(n: int) -> impl Fn(int) -> int {
    move |x| x + n
}

fn main() {
    let add_five = make_adder(5)
    print(add_five(1))
    print(add_five(10))
}
```

```output
6
15
```

Behind the scenes, `fn(int) -> int` as a parameter becomes `impl Fn(i64) -> i64`
in the generated Rust. Write `impl Fn`, `impl FnMut` or `impl FnOnce` yourself
when you need to be exact. A generic form works too, with the trait written as
a bound, as `run_once` did above.

## Summary

A closure is an anonymous function written as `|params| body`. It captures the
variables it uses by borrowing, by mutable borrowing or, with `move`, by taking
ownership, and RT copies a value for it when you use that value again. Which of
`Fn`, `FnMut` and `FnOnce` a closure implements follows from what it does with
what it captured. Closures are what make the iterator adapters of the
[next section](ch13-02-iterators.md) flexible.
