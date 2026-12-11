# A State Pattern

In the *state pattern*, an object changes what it does when its internal state
changes. As an example, take a blog post that moves from draft, to review, to
published. Its text is visible only once published.

## The object-oriented way

In object-oriented languages, each state is a class, and the post holds a
reference to the current one behind a shared interface. In RT that is a
`Box<dyn State>` field, as in the Rust Book. Here is the whole design:

- `Post` holds its state in a `Box<dyn State>?`. It is optional so that a
  method can take the state out, replace it and put the new one back.
- Each state implements the `State` trait. `request_review` and `approve` take
  `self: Box<Self>`: they consume the box holding the old state and return a
  box holding the next one.
- `content` is a default method that returns an empty text. Only `Published`
  overrides it, so the text stays hidden until the post is approved.

```rt
trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>
    fn approve(self: Box<Self>) -> Box<dyn State>
    fn content(self, ref _post: Post) -> str {
        ""
    }
}

struct Draft {}
struct PendingReview {}
struct Published {}

impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        Box.new(PendingReview())
    }
    fn approve(self: Box<Self>) -> Box<dyn State> {
        self
    }
}

impl State for PendingReview {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn approve(self: Box<Self>) -> Box<dyn State> {
        Box.new(Published())
    }
}

impl State for Published {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn approve(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn content(self, ref post: Post) -> str {
        post.text.clone()
    }
}

struct Post {
    state: Box<dyn State>?
    text: str

    fn new() -> Post {
        Post(state: Some(Box.new(Draft())), text: "")
    }

    fn add_text(mut self, text: str) {
        self.text.push_str(ref text)
    }

    fn content(self) -> str {
        self.state.as_ref().unwrap().content(ref self)
    }

    fn request_review(mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.request_review())
        }
    }

    fn approve(mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.approve())
        }
    }
}

fn main() {
    var post = Post.new()
    post.add_text("I ate a salad for lunch today")
    print("[{post.content()}]")
    post.request_review()
    print("[{post.content()}]")
    post.approve()
    print("[{post.content()}]")
}
```

```output
[]
[]
[I ate a salad for lunch today]
```

`Post` never learns what the states do. It calls `state.take()`, hands the box
to `request_review` or `approve`, and stores whatever comes back. Adding a state
means adding a struct and an `impl State`, with no change to `Post`.

The cost is the dance around `take()`: while a transition runs, the post briefly
has no state, which is why the field is optional and why `content` needs
`unwrap`. Each state also repeats `request_review` and `approve` methods that
just return `self`, and the rules of the workflow are spread over several
types.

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

Compare the two. In the trait-object version, calling `approve` on a draft is
legal and does nothing, and a post can be asked for its `content` before it is
published and quietly returns an empty text. Here a `Draft` has no way to show
or approve itself: those methods do not exist on it. Mistakes are found by the
compiler instead of at run time, and the code is much shorter. The trait-object
version is the one to pick when the set of states changes while the program
runs, or when one variable must hold a post in any state. The price of the typed
version is that one variable cannot hold a post in any state.
For that, use an enum and `match`.

## Summary

- Structs with methods are RT's objects; `private` encapsulates.
- There is no inheritance. Use traits and composition.
- `Box<dyn Trait>` mixes types behind one interface.
- Encoding states as types lets the compiler check your transitions.
