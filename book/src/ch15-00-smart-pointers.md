# Smart Pointers

A *pointer* is a value that says where another value is. The plainest kind is a
reference, `&x`. A *smart pointer* is a struct that behaves like a pointer and
does some extra work, such as freeing memory or counting owners. `str` and
`list[T]` already work this way: each owns data on the heap and cleans it up.

RT copies values when you hand them over, so you need smart pointers less often
than you might expect. You reach for them when a copy is not what you want:

- [`Box<T>`](ch15-01-box.md) puts a value on the heap, which is what makes
  recursive types possible.
- [`Deref` and `Drop`](ch15-02-deref-and-drop.md) are the two traits that make a
  type behave like a smart pointer.
- [`Rc<T>`](ch15-03-rc.md) lets several owners share one value.
- [`RefCell<T>`](ch15-04-refcell.md) lets you change a value that is shared.
- [Reference cycles and `Weak<T>`](ch15-05-reference-cycles.md) cover how shared
  ownership can leak memory, and how to avoid it.

These are Rust's own types, used with RT syntax.
