# Reading a File

Now the program needs the contents of the file. `std.fs.read_to_string` takes a
path and returns the whole file as a `str`.

Reading can fail: the file may not exist, or you may not be allowed to open it.
So the function returns a result, and you handle it with `?` as in
[recoverable errors](ch09-02-recoverable-errors.md). A function that uses `?`
must itself be able to fail. For `main` that means `-> !`: "may fail, returns
nothing".

Because every ```` ```rt ```` block in this book runs on its own, the first
example writes `poem.txt` to a temporary folder before reading it. In your
project you would just have the file next to `rt.toml`.

```rt
use std.fs

fn main() -> ! {
    let path = std.env.temp_dir().join("minigrep_poem.txt")
    fs.write(ref path, "I am nobody\nWho are you\nHow public, like a frog\n")?

    let contents = fs.read_to_string(ref path)?
    print("With text:\n{contents}")
}
```

```output
With text:
I am nobody
Who are you
How public, like a frog

```

The blank line at the end is there because the file ends with a newline and
`print` adds another.

Two small things RT does for you in that program:

- `fs.write(ref path, ...)` and `fs.read_to_string(ref path)` want a borrowed
  path. Writing `ref` says "lend it, I still need it". You can pass a `str` or a
  path value.
- `main` ends with a `print` and has no `Ok(())`. RT adds it, because `-> !` means
  "returns nothing, or an error".

## Putting it together with the arguments

Here is `src/main.rt` for the project, with the arguments from the previous
section and the file read:

```rt,no_run
use std.fs

fn main() -> ! {
    let args: list[str] = std.env.args().collect()
    let query = args[1].clone()
    let file_path = args[2].clone()

    print("Searching for {query}")
    print("In file {file_path}")

    let contents = fs.read_to_string(ref file_path)?
    print("With text:\n{contents}")
}
```

```sh
rt run -- frog poem.txt
```

```text
Searching for frog
In file poem.txt
With text:
I am nobody
Who are you
How public, like a frog
To tell your name the livelong day
To an admiring bog

```

It works, but it has problems. `main` does several jobs: it reads arguments,
reads a file and prints. It does not search anything yet. If the file is missing
you get a raw operating system message. And if an argument is missing the
program crashes.

It is easier to fix these while the program is small, so the next section
reshapes it before we add the search.
