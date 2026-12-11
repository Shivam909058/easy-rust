# Reading a File

`std.fs.read_to_string` reads a whole file into a `str`. It can fail, so `main`
returns `!` and uses `?`. This program first writes a sample file to the
temporary folder so that it can run anywhere:

```rt
use std.fs

fn main() -> ! {
    let path = std.env.temp_dir().join("rt_book_poem.txt")
    fs.write(ref path, "a frog sits\nthe pond is still\n")?

    let text = fs.read_to_string(ref path)?
    print(text.trim())
}
```

```output
a frog sits
the pond is still
```

This works, but `main` now does several jobs. Next, split them up.
