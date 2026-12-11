# B - Operators and Symbols

This appendix lists the operators and punctuation of RT: what each one does,
and the Rust it becomes. RT keeps Rust's operators and Rust's precedence, and
adds the word forms `and`, `or` and `not`.

## Operator precedence

From the tightest-binding operator to the loosest. Operators on one row have
the same precedence and group from left to right.

| Precedence | Operators | Notes |
|---|---|---|
| 1 | `.` `(...)` `[...]` `?` `.await` `::` | field, method call, call, index, error propagation, await |
| 2 | `-x` `!x` `not x` `*x` `&x` `&mut x` | prefix operators |
| 3 | `as` | cast: `x as float` |
| 4 | `*` `/` `%` | |
| 5 | `+` `-` | |
| 6 | `<<` `>>` | |
| 7 | `&` | bitwise and |
| 8 | `^` | bitwise xor |
| 9 | `\|` | bitwise or |
| 10 | `==` `!=` `<` `<=` `>` `>=` | comparison; cannot be chained (`a < b < c` is a Rust error) |
| 11 | `&&` `and` | |
| 12 | `\|\|` `or` | |
| 13 | `..` `..=` | ranges |

Assignment (`=`, `+=` and the other compound forms) is a statement, not an
expression: it has no value, so `let x = (y = 3)` is an error and `a = b = c`
does not parse.

This program shows the order at work:

```rt
fn main() {
    let a = 2 + 3 * 4
    let b = 1 << 2 + 1
    let c = 6 & 3 == 2
    let d = 10 - 4 - 3
    let e = -2 as float * 1.5
    let f = 1.0 + 2 as float * 2.0
    let g = not true or true and false
    print(a, b, c, d, e, f, g)
}
```

```output
14 8 true 3 -3 5 false
```

- `a` is `2 + (3 * 4)`: `*` binds tighter than `+`.
- `b` is `1 << (2 + 1)`: `+` binds tighter than `<<`.
- `c` is `(6 & 3) == 2`: `&` binds tighter than `==`. This differs from C,
  and matches Rust.
- `d` is `(10 - 4) - 3`: operators of one row group from the left.
- `e` is `((-2) as float) * 1.5`: the minus sign binds tighter than `as`, and
  `as` binds tighter than `*`.
- `f` is `1.0 + ((2 as float) * 2.0)`.
- `g` is `(not true) or (true and false)`.

When a line mixes several operators and you have to stop to work it out,
add parentheses.

## Operators

| Operator | Meaning | Rust |
|---|---|---|
| `+` `-` `*` `/` `%` | arithmetic; integer division truncates | same |
| `+` on text | `a + b` with a `str` on one side joins them (see [Strings](reference-language.md#strings-and-interpolation)) | `a + &b` |
| `-x` | negation | same |
| `==` `!=` `<` `<=` `>` `>=` | comparison | same |
| `and` `or` `not` | logical and, or, not | `&&` `\|\|` `!` |
| `&&` `\|\|` `!` | the Rust spellings work too | same |
| `&` `\|` `^` `<<` `>>` | bitwise and, or, xor, shift | same |
| `=` | assign | same |
| `+=` `-=` `*=` `/=` `%=` `&=` `\|=` `^=` `<<=` `>>=` | compound assignment | same |
| `m[k] = v` and `m[k] += v` on a map | insert, and add to the entry (a missing key starts from the default) | `m.insert(k, v)`, `*m.entry(k).or_default() += v` |
| `a..b` `a..=b` `..b` `a..` `..` | ranges: end excluded, end included, open ends | same |
| `x as T` | numeric cast; RT type names work (`as float`, `as int`) | same |
| `e?` | return the error (or `None`) to the caller | same |
| `e.await` | wait for a future | same |
| `*x` | read through a reference | same |
| `&x` `&mut x` | borrow, in Rust-style code | same |
| `ref x` `mut x` | borrow as an argument: `f(ref x)`, `f(mut x)` | `&x`, `&mut x` |
| `..base` | in `User(..base, age: 2)`: fill the other fields from `base` | `User { age: 2, ..base }` |

## Symbols

| Symbol | Where | Meaning |
|---|---|---|
| `.` | `a.b`, `a.b()` | field, method, or module path: `std.fs.read_to_string(p)` |
| `::` | `a::b` | module path; always accepted in place of `.` |
| `->` | `fn f() -> int`, `\|x\| -> int { x }` | return type |
| `=>` | `match` arms | separates a pattern from its result |
| `T?` | types | `Option<T>` |
| `T!` | types | `anyhow::Result<T>` |
| `-> !` | return type | may fail, returns nothing: `anyhow::Result<()>` |
| `?` | after an expression | propagates an error or `None` |
| `!` | `name!(...)` | calls a Rust macro; the arguments stay Rust |
| `_` | patterns, types | matches anything; "infer this type" |
| `\|a, b\|` | closures | the parameter list of a closure |
| `\|` | patterns | alternatives: `1 \| 2` |
| `..` | patterns, struct patterns | "the rest": `[first, ..]`, `User(name, ..)` |
| `'a` | `'outer: loop`, `break 'outer` | a loop label; also a Rust lifetime in Rust-style types |
| `@name` | before an item, field or variant | an attribute: `@derive(Serialize)` |
| `#[name]` | before an item, field or variant | the Rust spelling of an attribute |
| `///` | above an item, field or variant | documentation comment |
| `//` `/* */` | anywhere | comments; block comments nest |
| `{ }` | blocks, bodies, map literals, `{x}` in strings | see below |
| `[ ]` | list literals, indexes, generic arguments (`list[int]`) | |
| `( )` | calls, tuples, grouping | |
| `,` | separators | a trailing comma is allowed |
| `;` | optional statement separator | lets two statements share a line |
| `:` | `name: Type`, named arguments, map entries, labels, format specs | |
| `$` `~` | | accepted by the tokenizer for use inside macros and `rust { }`; RT gives them no meaning |

`{ }` has three jobs, which the parser tells apart by position: after `if`,
`while`, `for`, `match`, `fn`, `loop` and similar it is a block; where an
expression is expected (`let m = {"a": 1}`) it is a map literal; inside a
string literal it wraps an interpolated expression, and `{{` and `}}` are
literal braces.
