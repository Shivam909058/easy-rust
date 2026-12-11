# Values, Moves and Copies in RT

This section is the heart of RT. It explains the one rule that replaces Rust's
moves, clones and borrow errors, then shows exactly how RT turns that rule into
fast Rust: when it moves a value, when it copies one, and what a copy costs.

## The rule: the receiver gets its own copy

In RT, values behave like values. Whenever you hand a value over, the receiver
gets its own copy, and the variable you handed over stays valid and unchanged.

```rt
fn main() {
    let original = [1, 2, 3]
    var copy = original
    copy.push(4)
    print(original)
    print(copy)
}
```

```output
[1, 2, 3]
[1, 2, 3, 4]
```

If you come from Python or JavaScript, notice what did *not* happen. In those
languages `copy = original` makes a second name for the same list, so adding to
one changes both:

```python
original = [1, 2, 3]
copy = original
copy.append(4)
print(original)  # [1, 2, 3, 4]: both names share one list
```

In RT, `copy` is a list of its own. Changing it can never surprise the code that
still uses `original`. The same holds for numbers, text, maps, structs and
everything else.

"Handing over" covers every place where a value goes somewhere new:

- passing it as an argument to a function or method;
- initializing a variable with `let` or `var`, or assigning it with `=`;
- storing it in a struct field, or as an element of a list, map or tuple;
- returning it from a function, or giving it to `break`;
- looping over it with `for ... in`;
- matching on it with `match` or `if let` when the patterns bind names.

A function receives its own copy too. This one changes the list it was given,
and the caller's list is untouched:

```rt
fn with_bonus(var scores: list[int]) -> list[int] {
    for i in 0..scores.len() {
        scores[i] += 10
    }
    scores
}

fn main() {
    let scores = [50, 72]
    let boosted = with_bonus(scores)
    print(scores)
    print(boosted)
}
```

```output
[50, 72]
[60, 82]
```

`var scores` in the parameter list says "this function's copy may be changed
inside the function". The caller never sees those changes; it sees only what
the function returns.

Storing a value in a struct stores a copy, so the struct and the variable go
their separate ways:

```rt
struct Team {
    name: str
    members: list[str]
}

fn main() {
    var members = ["Ana", "Bo"]
    let team = Team(name: "red", members: members)
    members.push("Cy")
    print(team.name, team.members)
    print(members)
}
```

```output
red ["Ana", "Bo"]
["Ana", "Bo", "Cy"]
```

## Reading is not handing over

Many uses of a value only *read* it, and reading never copies anything:

- comparisons and arithmetic: `a == b`, `total + price`;
- printing and text interpolation: `print(x)`, `"{user.name}"`;
- calling a method on it: `names.len()`, `text.to_uppercase()`;
- reading a field or an element inside an expression: `users[0].age + 1`.

So `print(scores)` above did not copy `scores`, and `names.len()` never copies
the list. Only the hand-overs listed earlier do.

## Moves on the last use

Copying a big list every time you pass it somewhere would be slow, so RT does
something smarter. For each function, it looks at every use of every variable
and asks: *is this the last time the variable is used?*

- On the **last use**, nobody will look at the variable again, so there is no
  need for a copy. RT *moves* the value: the receiver takes over the original,
  which costs nothing.
- On **every earlier use**, the variable is still needed afterwards, so RT
  gives the receiver a copy (a *clone*, in Rust's words).

You can watch this happen with the drop hook from the previous section, which
prints a line whenever a `Ticket` is freed:

```rt
struct Ticket {
    name: str
}

impl Drop for Ticket {
    fn drop(mut self) {
        print("  freeing {self.name}")
    }
}

fn use_ticket(t: Ticket) {
    print("using {t.name}")
}

fn main() {
    let a = Ticket(name: "a")
    use_ticket(a)
    use_ticket(a)
    print("end of main")
}
```

```output
using a
  freeing a
using a
  freeing a
end of main
```

Two tickets were freed, both inside `use_ticket`, and nothing was left to free
at the end of `main`. The first call received a copy, which died when that call
returned. The second call was the last use of `a`, so it received the original
itself, and the original died inside the call. This is the Rust that RT
generated for `main`:

```rust
fn main() {
    let a = Ticket { name: "a".to_string() };
    use_ticket(a.clone());
    use_ticket(a);
    println!("end of main");
}
```

`a.clone()` is the copy; the plain `a` is the move. In Rust you would have had
to write that `.clone()` yourself, after the compiler complained. In RT you
write `use_ticket(a)` both times and get the cheapest correct version.

The practical result: **a value is copied only if you use it again later.** If
you build a value, pass it on and never touch it again, nothing is copied at
all.

## Uses inside loops

A loop runs its body more than once, so a use inside a loop is never the last
use of a variable declared *outside* that loop, even if it is the last one in
the text:

```rt
fn count_words(text: str) -> int {
    int(text.split(" ").count())
}

fn main() {
    let sentence: str = "the quick brown fox"
    var total = 0
    for _ in 0..3 {
        total += count_words(sentence)
    }
    print(total)
    print(count_words(sentence))
}
```

```output
12
4
```

```rust
    for _ in 0..3 {
        total += count_words(sentence.clone());
    }
    // ...
    println!("{}", count_words(sentence));
```

Each turn of the loop gets a fresh copy, because the next turn needs `sentence`
again. The call after the loop is the real last use, so it moves.

Variables declared *inside* the loop body are new on every turn, so they follow
the normal rule within that turn.

## Uses inside closures

A closure is a small function written inline, such as `|x| x * 2`. A closure can
be called many times, so when it hands over a variable from outside, RT always
copies it:

```rt
fn main() {
    let base = [1, 2]
    let extend = || {
        var b = base
        b.push(3)
        b
    }
    print(extend())
    print(extend())
    print(base)
}
```

```output
[1, 2, 3]
[1, 2, 3]
[1, 2]
```

Every call to `extend` starts from its own copy of `base`, and `base` itself
never changes.

A `move` closure takes its captured variables with it, which is what you need
when the closure runs on another thread and may outlive the current function.
In Rust, a variable moved into a closure is gone for the rest of the function,
which is why Rust code is full of `let x = x.clone();` lines right before
`thread::spawn`. RT writes those lines for you: if a variable captured by a
`move` closure is used again after the closure (or the closure sits in a loop
that runs again), the closure gets a copy made right before it.

```rt
use std.thread

fn main() {
    let label: str = "worker"
    let handle = thread.spawn(move || {
        "{label} finished"
    })
    print(handle.join().unwrap())
    print("{label} is still usable here")
}
```

```output
worker finished
worker is still usable here
```

```rust
    let handle = thread::spawn({ let label = label.clone(); move || {
        format!("{} finished", label)
    } });
```

`async move` blocks, the async version of `move` closures, follow exactly the
same rule. Here a tokio task gets its own copy of `label`:

```rt
async fn fetch(id: int) -> str {
    "item {id}"
}

async fn main() {
    let label: str = "batch-1"
    let task = tokio.spawn(async move {
        let item = fetch(1).await
        "{label}: {item}"
    })
    print(task.await.unwrap())
    print("{label} is still here")
}
```

```output
batch-1: item 1
batch-1 is still here
```

```rust
    let task = tokio::spawn({ let label = label.clone(); async move {
        let item = fetch(1).await;
        format!("{}: {}", label, (&&crate::__rt::Show(&item)).rt_fmt())
    } });
```

(`crate::__rt::Show` is RT's printing helper, which picks `Display` or `Debug`
for a value whose type RT can't see.) Async code is the subject of
[Chapter 17](ch17-00-async.md).

## Fields and list elements are always copied

When you hand over a field (`user.name`) or an element (`users[0]`), RT always
copies it, even on the last use:

```rt
struct User {
    name: str
    age: int
}

fn main() {
    let users = [User(name: "Ana", age: 31), User(name: "Bo", age: 25)]
    var first = users[0]
    first.age += 1
    let name = first.name
    print(name, first.age, users[0].age)
    print(users[0].name.len())
}
```

```output
Ana 32 31
3
```

`first` is a copy of the first user, so making it older does not change the
user stored in the list. `let name = first.name` copies the text of the name.
The two `print` lines only read, so they copy nothing.

Why always copy? Moving one field out of a struct, or one element out of a
list, would leave a hole in it: a struct with a missing name, a list with an
empty slot. Rust allows that only in narrow cases, so RT plays it safe and
copies. When you want the whole value, use the whole value: `for user in users`
walks the list itself and moves each user out of it, if that is the list's last
use.

## What is copied for free

Some values are so small that copying them costs the same as moving them: a few
bytes, no heap memory. These are:

- numbers: `int`, `float`, `byte` and Rust's other number types;
- `bool` and `char`;
- plain text literals such as `"hello"`, which are constants built into the
  program, so a copy is only a pointer and a length.

For these, "move or copy" makes no difference, and RT doesn't count them as
copies at all. When RT knows a variable has one of these types, because you
declared it (`let n: int = 7`), it is a parameter, or it was assigned from a
text literal, the generated Rust passes it along with no `.clone()`. When RT
cannot tell (for example `let flag = true`), the generated code may say
`flag.clone()`, which for a `bool` is the same one-byte copy.

Interpolated text is different: `"hello {name}"` builds a new `str` on the heap,
and a `str` variable is copied like any other value.

## Changing values: var

A variable declared with `let` never changes. To change a value, declare it
with `var`:

```rt,compile_fail
fn main() {
    let names = ["Ana", "Bo"]
    names.push("Cy")
    print(names)
}
```

```text
error[E0596]: cannot borrow `names` as mutable, as it is not declared as mutable
  --> src/main.rt:3
  |
3 |     names.push("Cy")
  |     ^ cannot borrow as mutable
  = help: consider changing this to be mutable (src/main.rt:2)
```

Changing `let names` to `var names` fixes it. Because every variable holds its
own value, a change through one variable is visible only through that
variable. To let a function change *your* variable, rather than its own copy,
use a `mut` parameter, covered in the [next section](ch04-03-borrowing.md).

## Matching on a value

`match` and `if let` hand their value over to the patterns when the patterns
bind names, so the usual rule applies: a copy if the value is used later, a
move otherwise.

```rt
fn main() {
    let nickname: str? = Some("Bo")
    if let Some(n) = nickname {
        print("hi {n}")
    }
    print(nickname)
}
```

```output
hi Bo
Some("Bo")
```

A `match` or `if let` whose patterns bind no names, such as `None`, `Some(_)`
or a number, only looks at the value, so it never copies it.

## What a copy costs

A copy is a real copy, so its cost depends on what you copy:

| Value | What a copy does | Cost |
|---|---|---|
| `int`, `float`, `bool`, `char`, `"literal"` | copies a few bytes | none |
| `str` | allocates and copies every character | grows with the length |
| `list[T]`, `map[K, V]`, `set[T]` | allocates and copies every element | grows with the size |
| a struct | copies every field, deeply | the sum of its fields |
| `Arc<T>` | copies a pointer and adds one to a counter | tiny, and the data is shared ([Sharing Data Safely](ch04-05-sharing.md)) |

For most code, this is nothing to worry about. Copies of small values are
cheap, and RT avoids copies entirely on the last use. Copies start to matter
when a big value is copied many times, usually inside a loop:

```rt
fn count_above(values: list[int], limit: int) -> int {
    var n = 0
    for v in values {
        if v > limit {
            n += 1
        }
    }
    n
}

fn main() {
    let readings = [3, 9, 4, 12, 7, 15]
    for limit in [5, 10] {
        print("above {limit}: {count_above(readings, limit)}")
    }
}
```

```output
above 5: 4
above 10: 2
```

The call inside the loop becomes `count_above(readings.clone(), limit)`: every
turn copies the whole list. With six readings, that takes no time at all. With
ten million readings and a hundred limits, it would copy 80 MB a hundred times
over. `count_above` only reads the list, so it doesn't need a copy of its own.
The fix is to let it *borrow* the list with a `ref` parameter, which is the
subject of the [next section](ch04-03-borrowing.md).

The same thinking applies to `for` loops. `for x in items` hands `items` over to
the loop, so if you use `items` again afterwards, the loop works on a copy of
the whole list. When you only need to read the elements, `for x in items.iter()`
walks the list in place and copies nothing.

Some values cannot be copied at all, because a copy would make no sense: a lock
(`Mutex`), an open file, a network connection, a running thread's handle. Using
one of those again after handing it over is a compile error. How to share such
values is the topic of [Sharing Data Safely](ch04-05-sharing.md).

## The rules in one place

For each local variable, RT decides at every use:

1. On its **last use** in the function, the value is **moved**: no copy.
2. On every **earlier use**, it is **copied** (`x.clone()` in the generated
   Rust).
3. A use inside a **loop**, of a variable declared outside that loop, is always
   a copy, because the loop runs again.
4. A use inside a **closure** or an `async` block, of a variable declared
   outside it, is always a copy.
5. **Fields** (`a.b`) and **elements** (`xs[i]`) are always copied when handed
   over.
6. **Numbers, `bool`, `char` and text literals** are copied for free.
7. A **`move` closure** or **`async move` block** gets its own copy, made right
   before it, of each captured variable that is used again after it or that
   was declared outside a loop containing it.
8. **Method calls** read their receiver in place (`names.len()` copies
   nothing). The exceptions are methods that use up their receiver, such as
   `unwrap`, `expect`, `unwrap_or` and `into_iter`, which follow rules 1 to 5.

These rules are designed so that the Rust they produce passes the borrow
checker, which is why RT code almost never stops at "use of moved value". The
few places where a Rust ownership error can still reach you are methods that
take `own self` ([Methods](ch05-03-methods.md)), the `dbg` built-in
([An Example Program Using Structs](ch05-02-example-structs.md#printing-for-debugging)),
and views returned by methods such as `trim()` ([Slices](ch04-04-slices.md)).
