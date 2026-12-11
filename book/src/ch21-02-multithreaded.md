# A Thread Pool

Starting a new thread for every connection works until someone opens ten
thousand connections. A *thread pool* starts a fixed number of threads once and
hands them jobs as they arrive. If all are busy, jobs wait in a queue.

## What the pool looks like from outside

```rt,ignore
let pool = ThreadPool.new(4)
for stream in listener.incoming() {
    let stream = stream?
    pool.execute(move || { handle_connection(stream) })
}
```

`execute` takes a closure, like `std.thread.spawn`. The closure runs on another
thread, so it must be `Send` (safe to hand to a thread), `'static` (not
borrowing from the caller) and callable once, `FnOnce`.

## Jobs and workers

A job is a boxed closure. An alias names the type:

```rt,ignore
type Job = Box<dyn FnOnce() + Send + 'static>
```

Jobs travel to the workers over a [channel](ch16-02-message-passing.md). Rust's
standard channel has one receiver, and all workers need it, so it is wrapped in
`Arc` (shared ownership) and `Mutex` (one at a time).

Here is the whole pool, running jobs that need no network:

```rt
use std.sync.{Arc, Mutex}
use std.sync.mpsc
use std.sync.atomic.{AtomicUsize, Ordering}
use std.thread

type Job = Box<dyn FnOnce() + Send + 'static>

struct ThreadPool {
    workers: list[thread.JoinHandle<()>]
    sender: mpsc.Sender<Job>

    fn new(size: usize) -> ThreadPool {
        assert(size > 0)
        let (sender, receiver) = mpsc.channel::<Job>()
        let receiver = Arc.new(Mutex.new(receiver))
        var workers = []
        for _ in 0..size {
            let receiver = Arc.clone(&receiver)
            workers.push(thread.spawn(move || { work(receiver) }))
        }
        ThreadPool(workers: workers, sender: sender)
    }

    fn execute(self, job: impl FnOnce() + Send + 'static) {
        self.sender.send(Box.new(job)).unwrap()
    }

    fn shutdown(own self) {
        let ThreadPool(workers, sender) = self
        drop(sender)
        for worker in workers {
            worker.join().unwrap()
        }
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
    let total = Arc.new(AtomicUsize.new(0))
    let pool = ThreadPool.new(4)
    for n in 1..=100 {
        let total = Arc.clone(&total)
        pool.execute(move || {
            total.fetch_add(n, Ordering.SeqCst);
        })
    }
    pool.shutdown()
    print("sum of 1..=100 is {total.load(Ordering.SeqCst)}")
}
```

```output
sum of 1..=100 is 5050
```

Things to notice:

- `new` creates the channel, then one thread per worker. Each thread gets its
  own `Arc` handle to the same receiver.
- `work` locks the receiver only long enough to take one job. The lock guard is
  a temporary in `let message = ...`, so it is released at the end of that line,
  and other workers can receive while this one runs its job. Writing
  `match receiver.lock().unwrap().recv() { ... }` would keep the lock until the
  end of the `match`, and the pool would run one job at a time.
- `recv` returns an error when the sender is gone and the queue is empty. That
  is the signal to stop. `shutdown` takes the pool apart, drops the sender first, then waits for every
  thread.
- The closure ends its `fetch_add` line with `;`, because a job returns nothing.

## The server with a pool

Add the pool to the server from the previous section. In a real project, move
`ThreadPool`, `Job` and `work` to `src/pool.rt` and write `use pool.ThreadPool`.
Here they are in one file:

```rt,no_run
use std.io.{BufRead, BufReader, Write}
use std.net.{TcpListener, TcpStream}
use std.sync.{Arc, Mutex}
use std.sync.mpsc
use std.thread

type Job = Box<dyn FnOnce() + Send + 'static>

struct ThreadPool {
    sender: mpsc.Sender<Job>

    fn new(size: usize) -> ThreadPool {
        let (sender, receiver) = mpsc.channel::<Job>()
        let receiver = Arc.new(Mutex.new(receiver))
        for _ in 0..size {
            let receiver = Arc.clone(&receiver)
            thread.spawn(move || { work(receiver) })
        }
        ThreadPool(sender: sender)
    }

    fn execute(self, job: impl FnOnce() + Send + 'static) {
        self.sender.send(Box.new(job)).unwrap()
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

fn handle_connection(mut stream: TcpStream) -> ! {
    var request_line: str = ""
    BufReader.new(&mut *stream).read_line(&mut request_line)?
    if request_line.starts_with("GET /sleep ") {
        thread.sleep(std.time.Duration.from_secs(5))
    }
    let body = "<h1>Hello!</h1>"
    stream.write_all("HTTP/1.1 200 OK\r\nContent-Length: {body.len()}\r\n\r\n{body}".as_bytes())?
}

fn main() -> ! {
    let listener = TcpListener.bind("127.0.0.1:7878")?
    let pool = ThreadPool.new(4)
    for stream in listener.incoming() {
        var stream = stream?
        pool.execute(move || {
            if let Err(e) = handle_connection(mut stream) {
                eprint("connection failed: {e}")
            }
        })
    }
}
```

Here `handle_connection` takes `mut stream` and borrows it. A value used inside
a closure but created outside it is copied when handed over, and a `TcpStream`
cannot be copied, so it is lent instead.

Open `/sleep` in one tab and `/` in another. The second page now arrives at
once.

Other designs solve the same problem: one thread per connection, or `async`
with tokio, which can wait on thousands of connections with a few threads. See
[Async and Await](ch17-00-async.md).

## Summary

A thread pool is a channel of boxed closures and a set of threads that receive
from it through `Arc<Mutex<..>>`. Hold the lock only to receive. Dropping the
sender tells the workers to stop.
