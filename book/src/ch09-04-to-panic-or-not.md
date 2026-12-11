# To panic or Not to panic

When you write a function that can fail, you choose for your callers. Returning
a result lets them decide what to do. Panicking decides for them.

## Return a result by default

If failure is a normal possibility, return `T!` or `T?`: bad input, a missing
file, a network that is down, a user that does not exist. The caller can retry,
use a default or tell the user.

## Panic when it is a bug

Panic when the program's own rules have been broken and there is nothing
sensible to continue with. An index that your code computed and that is out of
range is such a case. So is a value your code promised would never happen.

`unwrap` and `expect` are fine when you know more than the compiler:

```rt
fn main() {
    let home: std.net.IpAddr = "127.0.0.1".parse().expect("hard-coded address")
    print(home)
}
```

```output
127.0.0.1
```

They are also fine in tests and quick experiments, where stopping at the first
problem is what you want.

## Check once, in a type

If a value must follow a rule, check it where it is created and let the type
carry the guarantee. Everything that receives the type can then rely on it:

```rt
struct Percent {
    private value: int

    fn new(value: int) -> Percent! {
        if value < 0 or value > 100 {
            return Err("{value} is not a percentage")
        }
        Percent(value: value)
    }

    fn get(self) -> int {
        self.value
    }
}

fn main() {
    for n in [40, 250] {
        match Percent.new(n) {
            Ok(p) => print("{p.get()}%")
            Err(e) => print(e)
        }
    }
}
```

```output
40%
250 is not a percentage
```

The field is `private`, so code in other modules cannot build a `Percent`
without going through `new`.

## Summary

- `panic` stops the program; it is for bugs.
- `T!` is "a value or an error"; `?` passes an error to the caller, and RT
  wraps success values for you.
- `Result<T, E>` with your own enum lets callers react to each kind of failure.
- `fn main() -> !` lets the program end with a clean error message.

Next: [Generics, Traits and Lifetimes](ch10-00-generics-traits.md).
