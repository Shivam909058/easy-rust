# Functional Language Features: Iterators and Closures

RT's design borrows from many languages, including functional ones. Two ideas
from that tradition appear in almost every real RT program:

- *Closures*: functions you write inline, that can use variables from the code
  around them, and that you can store in variables or pass to other functions.
- *Iterators*: a way to process a sequence of items one at a time, with
  steps such as "keep the ones that match" and "transform each one" chained
  together.

Both are Rust features, and RT keeps them almost unchanged. They are worth
learning well, because they are how you will do much of your everyday work with
lists, maps and text. In this chapter you will:

- see how to define a closure, and how it captures the variables around it
  ([closures](ch13-01-closures.md));
- see what an iterator is, how to use the ones the standard library gives you,
  and how to write your own ([iterators](ch13-02-iterators.md));
- use both to simplify `minigrep` from the last chapter
  ([improving the I/O project](ch13-03-improving-io-project.md));
- compare loops with iterator chains for speed
  ([performance](ch13-04-performance.md)).

Chapter 12's `minigrep` is the thread through the chapter. Its `search` function
and its argument handling both get shorter, and you will see why that costs
nothing at run time.
