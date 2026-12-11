# Lifetimes, and Why RT Hides Them

A *reference* looks at a value that someone else owns. Rust guarantees that a
reference never outlives the value it looks at. To check this, it tracks the
*lifetime* of every reference, the stretch of the program in which it is valid.

## The problem Rust solves

In some languages, you can keep a pointer to something that has already been
freed, and read garbage through it. Rust rejects such programs at compile time.
Usually it works lifetimes out by itself. Sometimes it cannot: a function that
takes two references and returns one of them must say which input the result
borrows from.

```rt,compile_fail
fn longest(ref a: str, ref b: str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    print(longest(ref "abcd", ref "xyz"))
}
```

```text
error[E0106]: missing lifetime specifier
```

## The RT way: return a value

Return a `str` instead of a reference. The result then owns its text, and
there is no question about how long it lives:

```rt
fn longest(ref a: str, ref b: str) -> str {
    if a.len() >= b.len() { a.to_string() } else { b.to_string() }
}

fn main() {
    let first: str = "abcd"
    print(longest(ref first, ref "xyz"))
}
```

```output
abcd
```

This is why you can write most RT programs without ever seeing a lifetime:
values are passed and returned as values, and RT moves or clones them for you.
`ref` parameters are references, but they only last as long as the call, which
Rust can always check by itself. The cost is a copy where Rust code might have
borrowed. For nearly all programs that cost does not matter.

## When you want to borrow anyway

Everything Rust offers is still here. If a function is in a hot path and you
want to return a slice of the input without copying, write the lifetime. It is
a name starting with `'`, declared like a type parameter:

```rt
fn first_sentence<'a>(text: &'a str) -> &'a str {
    text.split('.').next().unwrap_or("")
}

fn main() {
    let story: str = "It rained. Nobody minded."
    let opening = first_sentence(&story)
    print(opening)
}
```

```output
It rained
```

`<'a>` introduces a lifetime called `a`. The signature reads: "the result
borrows from `text`, and is valid no longer than `text` is". A lifetime does
not change how long anything lives; it only describes the relationship so the
compiler can check it.

## References in structs

A struct that holds a reference needs a lifetime too:

```rt
struct Excerpt<'a> {
    part: &'a str
}

fn main() {
    let story: str = "It rained. Nobody minded."
    let e = Excerpt(part: &story[..9])
    print(e.part)
}
```

```output
It rained
```

An `Excerpt` cannot outlive `story`. Most of the time you want the struct to
own its text, with `part: str`, and then none of this is needed.

`'static` is the lifetime of values that exist for the whole program, such as
text literals.

## Summary

- Generics write code once for many types, with no cost at run time.
- Traits describe behavior; bounds say what a generic type must be able to do.
- Lifetimes check that references stay valid. RT's value passing means you
  seldom write one, and you can when you want to borrow.

Next: [Writing Automated Tests](ch11-00-testing.md).
