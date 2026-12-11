# Async and Await

Many programs spend most of their time waiting: for a network reply, a file or a
timer. A thread that waits does nothing, and thousands of threads are expensive.
*Async* code lets one thread work on many such jobs, switching to another
whenever one has to wait.

In this chapter:

- [Futures and `async`](ch17-01-futures-and-async.md)
- [Running things concurrently](ch17-02-concurrency-with-async.md)
- [Working with many futures](ch17-03-many-futures.md)
- [Streams and channels](ch17-04-streams.md)

Rust's language provides `async` and `.await`, but not the *runtime* that runs
async code. The examples use the most popular one, [Tokio](https://tokio.rs):

```sh
rt add tokio --features full
```
