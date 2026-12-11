# Final Project: A Multithreaded Web Server

This chapter builds a small web server with nothing but the standard library. It
puts together ownership, traits, closures, `Box<dyn Fn>`, channels, `Arc` and
`Mutex`, and `Drop`.

For a real service you would use a web framework such as axum, as in
[Building a Production Service](production.md). The point here is to see what
such a framework does for you.

The plan:

1. [Listen for TCP connections, read an HTTP request and answer it](ch21-01-single-threaded.md),
   one request at a time.
2. [Serve several requests at once with a thread pool](ch21-02-multithreaded.md)
   that you write yourself.
3. [Shut the pool down cleanly](ch21-03-graceful-shutdown.md).

Create the project:

```sh
rt new hello-server
cd hello-server
```

The server programs listen until you stop them, so the book builds them but does
not run them. The parts that can run on their own do run.
