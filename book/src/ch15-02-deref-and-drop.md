# Deref and Drop

Two traits give a smart pointer its behavior. `Deref` says what `*value` means.
`Drop` says what happens when the value goes away.

## Deref: using a wrapper like the thing inside

Here is a small box of our own. It is a tuple struct with one field:

```rt
use std.ops.Deref

struct MyBox(str)

impl Deref for MyBox {
    type Target = String

    fn deref(self) -> &String {
        &self.0
    }
}

fn shout(text: &str) {
    print(text.to_uppercase())
}

fn main() {
    let name = MyBox("rust")
    print((*name).len())
    print(name.len())
    shout(&name)
}
```

```output
4
4
RUST
```

`type Target` names what the wrapper points to, and `deref` returns a reference
to it. Rust then writes `*name` as `*(name.deref())`.

The last two lines show *deref coercion*. A method call such as `name.len()`
looks inside the wrapper, and `&name`, a `&MyBox`, is accepted where a `&str` is
expected. Rust follows `Deref` as many times as needed, at compile time, so it
costs nothing. `DerefMut` does the same for changing the value.

## Drop: running code at the end

`drop` is called automatically when a value goes out of scope. Files close,
locks unlock and memory is freed this way, so you rarely write it yourself.

```rt
struct Guard {
    name: str
}

impl Drop for Guard {
    fn drop(mut self) {
        print("closing {self.name}")
    }
}

fn main() {
    let _first = Guard("first")
    let _second = Guard("second")
    print("working")
}
```

```output
working
closing second
closing first
```

Values are dropped in the reverse order of their creation. The names start with
`_` because we never read them. Writing only `_` would drop the value at once.

## Dropping early

You may not call `value.drop()` yourself, or the value would be dropped twice.
Use the function `drop`, which takes the value and lets it go:

```rt
struct Lock {
    name: str
}

impl Drop for Lock {
    fn drop(mut self) {
        print("released {self.name}")
    }
}

fn main() {
    let lock = Lock("db")
    print("holding the lock")
    drop(lock)
    print("done")
}
```

```output
holding the lock
released db
done
```

RT [moves a value on its last use](ch04-02-values-moves-copies.md) and copies it
before that. `drop(lock)` is the last use here, so the value itself is dropped.
If you used `lock` again after `drop(lock)`, only a copy would be dropped. For a
guard whose end matters, make `drop` its last use.
