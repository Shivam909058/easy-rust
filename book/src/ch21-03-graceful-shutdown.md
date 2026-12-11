# Graceful Shutdown

When the server stops, requests in progress should finish. In the previous
section, the program ends while workers may still be busy. This section makes
the pool clean up after itself.

## Cleaning up with Drop

The [`Drop`](ch15-02-deref-and-drop.md) trait runs code when a value goes away.
Implement it for the pool, and the cleanup happens wherever the pool's life
ends, including on an early `?` return.

`drop` only gets `mut self`, so it cannot move the sender or the join handles
out of the pool directly. Keep the sender in an `Option` (`T?`) and `take()` it,
and empty the list of handles with `std.mem.take`:

```rt
use std.sync.{Arc, Mutex}
use std.sync.mpsc
use std.thread

type Job = Box<dyn FnOnce() + Send + 'static>

struct ThreadPool {
    workers: list[thread.JoinHandle<()>]
    sender: mpsc.Sender<Job>?

    fn new(size: usize) -> ThreadPool {
        let (sender, receiver) = mpsc.channel::<Job>()
        let receiver = Arc.new(Mutex.new(receiver))
        var workers = []
        for _ in 0..size {
            let receiver = Arc.clone(&receiver)
            workers.push(thread.spawn(move || { work(receiver) }))
        }
        ThreadPool(workers: workers, sender: Some(sender))
    }

    fn execute(self, job: impl FnOnce() + Send + 'static) {
        self.sender.as_ref().unwrap().send(Box.new(job)).unwrap()
    }
}

impl Drop for ThreadPool {
    fn drop(mut self) {
        drop(self.sender.take())
        for worker in std.mem.take(&mut self.workers) {
            worker.join().unwrap()
        }
        print("all workers stopped")
    }
}

fn work(receiver: Arc<Mutex<mpsc.Receiver<Job>>>) {
    loop {
        let message = receiver.lock().unwrap().recv()
        match message {
            Ok(job) => job()
            Err(_) => break
        }
    }
}

fn main() {
    let pool = ThreadPool.new(1)
    for n in 1..=3 {
        pool.execute(move || { print("job {n}") })
    }
    print("shutting down")
    drop(pool)
    print("done")
}
```

The order of the first lines depends on how the threads are scheduled, so no
output is checked word for word here. With one worker you will typically see
`shutting down` followed by the three jobs, then `all workers stopped` and
`done`. All three jobs run before the pool is gone, because a closed channel
still delivers what is queued.

The order inside `drop` matters. Dropping the sender first closes the channel.
Joining first would wait forever for workers that are waiting for more jobs.

## Stopping the server

`incoming()` never ends on its own. To see the shutdown, serve a fixed number of
requests with `take`:

```rt,no_run
use std.io.Write
use std.net.TcpListener
use std.thread

struct Pool {
    handles: list[thread.JoinHandle<()>]
}

impl Drop for Pool {
    fn drop(mut self) {
        for handle in std.mem.take(&mut self.handles) {
            handle.join().unwrap()
        }
        print("shut down cleanly")
    }
}

fn main() -> ! {
    let listener = TcpListener.bind("127.0.0.1:7878")?
    var pool = Pool(handles: [])
    for stream in listener.incoming().take(2) {
        var stream = stream?
        pool.handles.push(thread.spawn(move || {
            let reply = "HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nbye"
            if let Err(e) = stream.write_all(reply.as_bytes()) {
                eprint("write failed: {e}")
            }
        }))
    }
}
```

This one starts a thread per request to stay short; with the `ThreadPool` above,
replace the loop body with `pool.execute(..)`. After two requests the loop ends,
`main` returns, the pool is dropped and waits for its threads.

Real servers stop on a signal such as Ctrl+C. The standard library has no signal
handling; async servers use `tokio.signal`, as shown in
[Building a Production Service](production.md).

## Summary

`Drop` makes cleanup automatic. Close the channel before joining the threads,
and queued jobs still run. You have now built what a web framework does under
the hood: accept, read, route, respond, and share the work between threads.
