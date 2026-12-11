# A Single-Threaded Server

A web server speaks HTTP over TCP. TCP carries bytes between two programs, and
HTTP says what the bytes mean: the browser sends a *request*, the server sends
back a *response*.

## Listening for connections

`std.net.TcpListener` listens on an address. `incoming()` yields one connection
at a time:

```rt,no_run
use std.net.TcpListener

fn main() -> ! {
    let listener = TcpListener.bind("127.0.0.1:7878")?
    for stream in listener.incoming() {
        let stream = stream?
        print("connection from {stream.peer_addr()?}")
    }
}
```

Run it with `rt run` and open `http://127.0.0.1:7878` in a browser. The program
prints a line, and the browser reports an error, because nothing is sent back.
Stop it with Ctrl+C.

## Reading the request

A request is lines of text, ending at the first empty line:

```text
GET /hello HTTP/1.1
Host: 127.0.0.1:7878
```

A `BufReader` reads a stream line by line. The first line is the *request line*:
the method, the path and the HTTP version.

```rt,no_run
use std.io.{BufRead, BufReader}
use std.net.{TcpListener, TcpStream}

fn handle_connection(stream: TcpStream) -> ! {
    let reader = BufReader.new(&stream)
    var request: list[str] = []
    for line in reader.lines() {
        let line = line?
        if line.is_empty() {
            break
        }
        request.push(line)
    }
    print("request: {request:#?}")
}

fn main() -> ! {
    let listener = TcpListener.bind("127.0.0.1:7878")?
    for stream in listener.incoming() {
        handle_connection(stream?)?
    }
}
```

`handle_connection` takes the stream itself. A stream cannot be copied, and
it does not need to be: `stream?` is a fresh value that is handed over once. RT
moves it.

`lines()` yields one line at a time, each of which may fail, hence `line?`. The
`break` matters: without it the loop would wait for the browser to close the
connection.

## Sending a response

A response is a status line, headers, an empty line and a body:

```text
HTTP/1.1 200 OK
Content-Length: 13

Hello, world!
```

Lines end with `\r\n`. `Content-Length` tells the browser how many bytes of body
follow. Building the text is ordinary string work, so it can live in functions
of its own, which you can check without a network:

```rt
fn response(status: str, body: str) -> str {
    "HTTP/1.1 {status}\r\nContent-Length: {body.len()}\r\n\r\n{body}"
}

fn route(request_line: str) -> str {
    match request_line {
        "GET / HTTP/1.1" => response("200 OK", "<h1>Hello!</h1>")
        _ => response("404 NOT FOUND", "<h1>Not found</h1>")
    }
}

fn main() {
    print("{route("GET / HTTP/1.1"):?}")
    print("{route("GET /nope HTTP/1.1"):?}")
}
```

```output
"HTTP/1.1 200 OK\r\nContent-Length: 15\r\n\r\n<h1>Hello!</h1>"
"HTTP/1.1 404 NOT FOUND\r\nContent-Length: 18\r\n\r\n<h1>Not found</h1>"
```

## The whole server

Now connect the two halves. `write_all` sends the bytes; it comes from the
`std.io.Write` trait, which must be imported.

```rt,no_run
use std.io.{BufRead, BufReader, Write}
use std.net.{TcpListener, TcpStream}

fn response(status: str, body: str) -> str {
    "HTTP/1.1 {status}\r\nContent-Length: {body.len()}\r\n\r\n{body}"
}

fn route(request_line: str) -> str {
    match request_line {
        "GET / HTTP/1.1" => response("200 OK", "<h1>Hello!</h1>")
        _ => response("404 NOT FOUND", "<h1>Not found</h1>")
    }
}

fn handle_connection(var stream: TcpStream) -> ! {
    var request_line: str = ""
    BufReader.new(&stream).read_line(&mut request_line)?
    let reply = route(request_line.trim_end().to_string())
    stream.write_all(reply.as_bytes())?
}

fn main() -> ! {
    let listener = TcpListener.bind("127.0.0.1:7878")?
    for stream in listener.incoming() {
        if let Err(e) = handle_connection(stream?) {
            eprint("connection failed: {e}")
        }
    }
}
```

`var stream` is needed because writing changes the stream. A failed connection
is reported and the loop goes on: one bad client must not stop the server.

## The problem

This server handles one connection at a time. Make one route slow and every
other request waits behind it:

```rt,ignore
"GET /sleep HTTP/1.1" => {
    std.thread.sleep(std.time.Duration.from_secs(5))
    response("200 OK", "<h1>Hello!</h1>")
}
```

Open `/sleep` in one tab and `/` in another: the second page appears only after
the first. The [next section](ch21-02-multithreaded.md) fixes that.

## Summary

A `TcpListener` accepts connections, a `BufReader` reads the request, and
`write_all` sends the response. HTTP is text in a fixed shape. One thread means
one request at a time.
