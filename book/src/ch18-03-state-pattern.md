# A State Pattern

In the *state pattern*, an object changes what it does when its internal state
changes. As an example, take a blog post that moves from draft, to review, to
published. Its text is visible only once published.

## The object-oriented way

In object-oriented languages, each state is a class, and the post holds a
reference to the current one behind a shared interface. In RT that would be a
`Box<dyn State>` field. It works against ownership, because replacing the state
means taking it apart while the post still holds it. The next design is
shorter and safer.

## With types

RT can also make invalid states impossible to write. Give each state its own
struct, and let the methods that change state return the next one:

```rt
struct Draft {
    text: str

    fn submit(own self) -> Review {
        Review(self.text)
    }
}

struct Review {
    text: str

    fn approve(own self) -> Published {
        Published(self.text)
    }
}

struct Published {
    text: str
}

fn main() {
    let post = Draft("I ate a salad").submit().approve()
    print(post.text)
}
```

```output
I ate a salad
```

A `Draft` has no way to show or approve itself: those methods do not exist on
it. Mistakes are found by the compiler instead of at run time, and the code is
much shorter. The price is that one variable cannot hold a post in any state.
For that, use an enum and `match`.

## Summary

- Structs with methods are RT's objects; `private` encapsulates.
- There is no inheritance. Use traits and composition.
- `Box<dyn Trait>` mixes types behind one interface.
- Encoding states as types lets the compiler check your transitions.
