# Message Passing

One way to let threads cooperate is to have them send each other values instead
of sharing memory. A *channel* has a sending end and a receiving end.

## A first channel

`mpsc` means *multiple producer, single consumer*:

```rt
use std.sync.mpsc
use std.thread

fn main() {
    let (tx, rx) = mpsc.channel()

    thread.spawn(move || {
        let message = "hello".to_string()
        tx.send(message).unwrap()
    })

    print("got: {rx.recv().unwrap()}")
}
```

```output
got: hello
```

`send` fails if the receiver is gone, and `recv` fails when every sender is gone
and nothing is left to read. That is why both return a `Result`. `recv` waits for
the next value; `try_recv` returns at once if there is none.

## Sent values are given away

In Rust, a value you send belongs to the receiver, and using it afterwards is a
compile error. In RT you can keep using it: RT sends a copy when you use the
value again, and moves it when you don't. Either way the two threads never share
it.

```rt
use std.sync.mpsc

fn main() {
    let (tx, rx) = mpsc.channel()
    let name = "report".to_string()
    tx.send(name).unwrap()
    print(name)
    print(rx.recv().unwrap())
}
```

```output
report
report
```

## Many values

The receiver can be used in a `for` loop. The loop ends when all senders are
dropped.

```rt
use std.sync.mpsc
use std.thread
use std.time.Duration

fn main() {
    let (tx, rx) = mpsc.channel()
    thread.spawn(move || {
        for step in ["load", "parse", "save"] {
            tx.send(step).unwrap()
            thread.sleep(Duration.from_millis(10))
        }
    })
    for step in rx {
        print("done: {step}")
    }
}
```

```output
done: load
done: parse
done: save
```

## Several producers

Clone the sender to give each thread its own:

```rt
use std.sync.mpsc
use std.thread

fn main() {
    let (tx, rx) = mpsc.channel()
    for id in 1..=3 {
        let tx = tx.clone()
        thread.spawn(move || tx.send(id * 10).unwrap())
    }
    drop(tx)

    var results: list[int] = rx.iter().collect()
    results.sort()
    print(results)
}
```

```output
[10, 20, 30]
```

The order in which values arrive varies, so we sort them. `drop(tx)` closes the
original sender; without it the receiver would wait forever for more.
