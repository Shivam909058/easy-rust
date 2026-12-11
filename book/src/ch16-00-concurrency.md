# Fearless Concurrency

*Concurrent* programs have several tasks in progress at once. They are useful and
famously easy to get wrong: two threads change the same data, or wait for each
other forever. Rust's ownership rules turn many of these mistakes into compile
errors, and RT keeps every one of those rules.

This chapter covers [threads](ch16-01-threads.md),
[sending messages between them](ch16-02-message-passing.md),
[sharing state](ch16-03-shared-state.md) and the
[`Send` and `Sync` traits](ch16-04-send-and-sync.md). All of it comes from Rust's
standard library. [Async code](ch17-00-async.md) is the other style of
concurrency.
