# Generics, Traits and Lifetimes

You often want one piece of code to work with many types: the largest of a list
of numbers or of words, a pair of anything, a printer for anything that can
describe itself. Rust has three tools for this, and RT uses all of them:

- *Generics* let a function or type take a type as a parameter.
- *Traits* say what a type can do, so generic code knows what it may call.
- *Lifetimes* describe how long a reference stays valid. In RT you rarely need
  to write them, and this chapter explains why.

- [Generic Types](ch10-01-generics.md)
- [Traits: Shared Behavior](ch10-02-traits.md)
- [Lifetimes, and Why RT Hides Them](ch10-03-lifetimes.md)
