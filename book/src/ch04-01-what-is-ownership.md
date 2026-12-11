# What Is Ownership?

Ownership is a set of rules about who is responsible for a piece of data and
when that data is freed. Rust checks these rules while it compiles your
program, so they cost nothing while the program runs. This section explains
the problem the rules solve, the rules themselves, and the errors Rust reports
when code breaks them. The next section shows how RT applies the same rules for
you.

You don't need to write any Rust to use RT. The Rust snippets here are for
understanding: they show what RT protects you from and what it generates.

## Memory has to be given back

Every value your program creates lives somewhere in memory. A number in a loop
counter, the text of a request, a list of a million rows: each takes space,
and when the program is done with a value, that space should be handed back so
it can be reused. Languages differ mostly in *who* hands it back.

**You do it yourself.** In C you ask for memory with `malloc` and give it back
with `free`. This is fast and gives full control, but every mistake is a bug
that the compiler cannot see:

- *Use after free*: the program keeps reading memory it already gave back. By
  then something else may live there.
- *Double free*: the program gives the same memory back twice, which corrupts
  the bookkeeping of the memory allocator.
- *Dangling pointer*: a pointer that still points to memory that was freed or
  reused. Using it is a use after free waiting to happen.
- *Memory leak*: the program forgets to give memory back and slowly grows.

These bugs cause crashes and wrong results, and they are behind a large share
of the security holes found in C and C++ programs.

**A garbage collector does it.** Python, JavaScript, Java and Go run a garbage
collector next to your program. Every so often it finds the values nothing
refers to any more and frees them. This is safe and convenient, but it costs
extra memory and CPU time, and the collector runs when *it* decides, which can
pause your program at awkward moments.

**The compiler does it.** Rust tracks, at every line, which variable owns each
value. When the owner goes away, the compiler inserts the code that frees the
value. Nothing runs in the background, there is no pause, and you never call
`free`. The price is a set of rules your code must follow so that the compiler
can prove every value is freed exactly once and never used afterwards.

### The same problem, with threads

A program with several threads has one more way to go wrong. A *data race*
happens when two threads touch the same memory at the same time, at least one
of them writes, and nothing makes them take turns. The result depends on
timing: the program works on your laptop and fails under load, and the bug is
hard to reproduce. The rules that make Rust memory safe also make data races
impossible to compile. You will see how in
[Sharing Data Safely](ch04-05-sharing.md).

## The stack and the heap

To see why ownership is needed, it helps to know the two places where a
program keeps its values.

The **stack** is where a function keeps its local variables. Think of a stack
of plates: you put a plate on top and take plates off the top. When a function
starts, its variables are pushed on top; when it returns, they are popped off
in one go. This is very fast, because there is nothing to search for. The
catch is that everything on the stack must have a size that is known when the
program is compiled: an `int` is always 8 bytes, a `bool` is 1 byte.

The **heap** is for data whose size is only known while the program runs, or
that can grow: text, lists, maps. The program asks the memory allocator for a
block of a certain size; the allocator finds free space and returns its
address, a *pointer*. Asking for heap memory is slower than using the stack,
reading it means following a pointer, and, most importantly, someone has to
give the block back.

A piece of text uses both. Rust's `String` (RT's `str`) is a small, fixed-size
record on the stack that points to the characters on the heap:

```text
  stack: the variable `name`           heap: the characters
  +----------+-------+                 +---+---+---+
  | pointer  |   o---+---------------> | A | d | a |
  | length   |   3   |                 +---+---+---+
  | capacity |   3   |
  +----------+-------+
```

The stack part disappears by itself when the function returns. The heap part
does not: it must be freed, exactly once, after its last use. Free it too early
and you get a use after free. Free it twice and you get a double free. Never
free it and you leak memory. Ownership is how Rust gets this right without a
garbage collector.

## Rust's three rules

1. Each value has an *owner*: a variable, a field of a struct, a slot in a list.
2. There is exactly one owner at a time.
3. When the owner goes out of scope, the value is *dropped*: its heap memory is
   freed.

A *scope* is the part of the program where a variable is valid, usually the
block between `{` and `}` in which it is declared:

```rust
fn main() {
    let greeting = String::from("hello"); // greeting owns the text from here
    println!("{greeting}");
} // greeting goes out of scope: Rust frees the text here
```

### Moves

Rule 2 is the interesting one. Suppose two variables both pointed to the same
heap text. When both go out of scope, both would free it: a double free. Rust
avoids this by *moving* the value. Assigning it to a new variable transfers
ownership, and the old variable can no longer be used:

```rust
fn main() {
    let names = vec![String::from("Ana"), String::from("Bo")];
    let team = names;
    println!("{} people", team.len());
    println!("{} names", names.len());
}
```

```text
error[E0382]: borrow of moved value: `names`
 --> src/main.rs:5:26
  |
2 |     let names = vec![String::from("Ana"), String::from("Bo")];
  |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     let team = names;
  |                ----- value moved here
4 |     println!("{} people", team.len());
5 |     println!("{} names", names.len());
  |                          ^^^^^ value borrowed here after move
```

A move copies only the small stack part (the pointer, the length and the
capacity). The heap data stays where it is, and only `team` will free it. It is
cheap and safe, but now `names` is gone.

If you want two independent lists, you ask for a deep copy with `clone`:
`let team = names.clone();`. That copies the heap data too, so it costs time
and memory in proportion to the size of the list.

Small values that live entirely on the stack, such as integers, floats, `bool`
and `char`, are different: copying them is as cheap as moving them, so Rust
copies them and the old variable stays valid. Rust calls these `Copy` types.

### Functions take ownership too

Passing a value to a function moves it, in the same way as assigning it to a
variable. Returning a value moves it out to the caller:

```rust
fn shout(text: String) -> String {
    text.to_uppercase()
}

fn main() {
    let name = String::from("Ada");
    let loud = shout(name);
    println!("{loud} {name}");
}
```

```text
error[E0382]: borrow of moved value: `name`
 --> src/main.rs:8:23
  |
6 |     let name = String::from("Ada");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
7 |     let loud = shout(name);
  |                      ---- value moved here
8 |     println!("{loud} {name}");
  |                       ^^^^ value borrowed here after move
```

### Borrowing

Moving every value into every function that only wants to read it would be
clumsy, so Rust lets a function *borrow* a value instead. `&name` is a
*reference*: a pointer to the value that does not own it. The function reads
through the reference, and ownership stays with the caller:

```rust
fn shout(text: &str) -> String {
    text.to_uppercase()
}

fn main() {
    let name = String::from("Ada");
    let loud = shout(&name);
    println!("{loud} {name}"); // fine: `name` was only borrowed
}
```

A *mutable reference*, `&mut T`, lets a function change the caller's value.
References come with two rules of their own:

- At any moment you can have **either** one mutable reference **or** any number
  of shared (read-only) references to a value, never both.
- A reference must never outlive the value it points to.

Here is the first rule at work:

```rust
fn main() {
    let mut scores = vec![10, 20, 30];
    let first = &scores[0];
    scores.push(40);
    println!("first score: {first}");
}
```

```text
error[E0502]: cannot borrow `scores` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &scores[0];
  |                  ------ immutable borrow occurs here
4 |     scores.push(40);
  |     ^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("first score: {first}");
  |                             ----- immutable borrow later used here
```

This error prevents a real bug. When a list is full, `push` moves all its
elements to a bigger block of heap memory and frees the old block. `first` would
then point into freed memory: a dangling pointer. In C this program compiles
and sometimes prints garbage. Rust refuses to build it.

The same rule forbids two writers at once:

```rust
fn main() {
    let mut total = 0;
    let a = &mut total;
    let b = &mut total;
    *a += 1;
    *b += 1;
}
```

```text
error[E0499]: cannot borrow `total` as mutable more than once at a time
 --> src/main.rs:4:13
  |
3 |     let a = &mut total;
  |             ---------- first mutable borrow occurs here
4 |     let b = &mut total;
  |             ^^^^^^^^^^ second mutable borrow occurs here
5 |     *a += 1;
  |     ------- first borrow later used here
```

### Lifetimes

To enforce the second rule, the compiler tracks how long each reference stays
valid: its *lifetime*. Most of the time it works this out by itself. When a
function returns a reference, though, Rust needs to know which input the result
borrows from, and you have to say it with a lifetime annotation:

```rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}
```

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:33
  |
1 | fn longest(a: &str, b: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
1 | fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
  |           ++++     ++          ++          ++
```

The fixed signature, `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`, says
"the result may be used only while both inputs are alive". Lifetimes are also
what stops a function from returning a reference to its own local variable,
which would dangle the moment the function returns:

```rust
fn make_name() -> &String {
    let name = String::from("Ada");
    &name
}
```

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:19
  |
1 | fn make_name() -> &String {
  |                   ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
```

### Threads

The borrowing rules cover threads too. A new thread may outlive the function
that started it, so it cannot borrow that function's variables, and two threads
cannot both hold a mutable reference:

```rust
use std::thread;

fn main() {
    let mut visits = vec![1, 2];
    let worker = thread::spawn(|| {
        visits.push(3);
    });
    visits.push(4);
    worker.join().unwrap();
}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `visits`, which is owned by the current function
 --> src/main.rs:5:32
  |
5 |     let worker = thread::spawn(|| {
  |                                ^^ may outlive borrowed value `visits`
6 |         visits.push(3);
  |         ------ `visits` is borrowed here

error[E0499]: cannot borrow `visits` as mutable more than once at a time
 --> src/main.rs:8:5
```

That is a data race caught before the program exists.

## What the rules buy, and what they cost

Together, these rules give Rust memory safety without a garbage collector and
without data races. The cost is paid while writing code: you decide who owns
each value, borrow instead of moving, add `.clone()` where you need a second
copy, annotate lifetimes, and restructure code until the borrow checker agrees.
This is the learning curve people talk about when they talk about Rust.

## Ownership in RT

RT keeps the three rules exactly. Every value has one owner, it is freed when
its owner goes out of scope, and there is no garbage collector. You can watch it
happen. The program below gives a struct a *drop hook*, a piece of code that
runs at the moment a value is freed. (Structs are covered in
[Chapter 5](ch05-00-structs.md); `impl Drop` comes much later. For now, read it
as "print a line when a `Ticket` goes away".)

```rt
struct Ticket {
    name: str
}

impl Drop for Ticket {
    fn drop(mut self) {
        print("  freeing {self.name}")
    }
}

fn main() {
    let a = Ticket(name: "a")
    for i in 1..=2 {
        let t = Ticket(name: "loop {i}")
        print("made {t.name}")
    }
    var b = Ticket(name: "b1")
    print("made {b.name}")
    b = Ticket(name: "b2")
    print("main ends while {a.name} and {b.name} are alive")
}
```

```output
made loop 1
  freeing loop 1
made loop 2
  freeing loop 2
made b1
  freeing b1
main ends while a and b2 are alive
  freeing b2
  freeing a
```

Each ticket made inside the loop is freed at the end of its own iteration,
because that is where its owner `t` goes out of scope. Giving `b` a new value
frees the old one on the spot. At the end of `main`, the remaining owners are
freed in reverse order of creation. No collector decides when; the program
does it at these exact points, every time.

What RT removes is the bookkeeping you saw in the Rust errors above. You don't
choose between moving, cloning and borrowing for every value: RT chooses for
you, and it chooses in a way that satisfies these rules. The next section shows
how.
