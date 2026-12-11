# RefCell and Interior Mutability

Rust's borrowing rule is: any number of readers, *or* one writer. The compiler
usually checks it while building your program. Some correct programs are beyond
what it can check. `RefCell<T>` checks the same rule while the program runs
instead.

This pattern, changing data through a value that looks read-only, is called
*interior mutability*.

## Borrowing at run time

`borrow()` gives you read access and `borrow_mut()` gives you write access:

```rt
use std.cell.RefCell

struct Recorder {
    messages: RefCell<list[str]>

    fn record(self, text: str) {
        self.messages.borrow_mut().push(text)
    }
}

fn main() {
    let recorder = Recorder(RefCell.new([]))
    recorder.record("started")
    recorder.record("finished")
    print(recorder.messages.borrow().len())
    print(recorder.messages.borrow()[0])
}
```

```output
2
started
```

`record` takes `self`, not `mut self`, and still adds to the list. This is useful
when a trait fixes the method as read-only but your type needs to remember
something: a cache, a counter, or a test double like this one.

If you break the rule, for instance by asking for two writers at once, the
program panics:

```rt,should_panic
use std.cell.RefCell

fn main() {
    let value = RefCell.new(5)
    let mut first = value.borrow_mut()
    let mut second = value.borrow_mut()
    *first += 1
    *second += 1
}
```

A borrow ends when the value that holds it goes out of scope.

## Rc and RefCell together

`Rc` gives several owners; `RefCell` allows changes. `Rc<RefCell<T>>` gives you
both: shared data that any owner can change.

```rt
use std.rc.Rc
use std.cell.RefCell

fn deposit(account: Rc<RefCell<int>>, amount: int) {
    *account.borrow_mut() += amount
}

fn main() {
    let balance = Rc.new(RefCell.new(100))
    deposit(Rc.clone(&balance), 20)
    deposit(Rc.clone(&balance), 5)
    print(*balance.borrow())
}
```

```output
125
```

When you only want a function to change your value, `mut` parameters are
simpler: see [Borrowing](ch04-03-borrowing.md). Use `Rc<RefCell<T>>` when the
value must be *kept* in several places. For small `Copy` values, `Cell<T>` does
the same job with `get` and `set`. Across threads, use
[`Mutex`](ch16-03-shared-state.md).
