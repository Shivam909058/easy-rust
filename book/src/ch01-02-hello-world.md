# Hello, World!

Now that RT is installed, let's write the traditional first program: one that
prints `Hello, world!` on the screen.

An RT program lives in a *project*, a folder with a manifest file named
`rt.toml` and your code under `src/`. The next section shows the command that
creates a project for you. This time you will make one by hand, so you can see
how little there is to it.

## Creating a project folder

Make a folder for the program, and a `src` folder inside it:

```console
$ mkdir hello_world
$ cd hello_world
$ mkdir src
```

Create a file named `rt.toml` in `hello_world` with these lines:

```toml
[package]
name = "hello_world"
version = "0.1.0"
edition = "2024"
```

This is the manifest. It uses the same format as the `Cargo.toml` of a Rust
project. `name` is the name of the program, `version` is its version, and
`edition` picks the edition of Rust that the generated code uses. Leave it at
`"2024"`.

## Writing and running an RT program

Create `src/main.rt` and type in this program:

```rt
fn main() {
    print("Hello, world!")
}
```

```output
Hello, world!
```

Save the file, go back to the `hello_world` folder in your terminal, and run:

```console
$ rt run
   Compiling hello_world v0.1.0 (/…/hello_world/.rt)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.56s
Hello, world!
```

The last line is the program's output. The two lines above it come from
`cargo`, which `rt` runs for you. Your path and timing will differ.

## Anatomy of an RT program

Let's look at the program piece by piece. The first line, `fn main() {`,
declares a function. `fn` introduces it, `main` is its name, and the empty
parentheses say it takes no parameters. The braces hold the function's body.
`main` is special: it is where every RT program starts. If a program has no
`main`, `rt` has nothing to run.

The body is one line, indented by four spaces. RT does not care how you indent,
but four spaces is the convention, and the book follows it.

That line, `print("Hello, world!")`, does the work. `print` is a built-in
function that writes its arguments to the screen and ends the line.
`"Hello, world!"` is a *string*, text between double quotes, passed to `print`
as an argument. In Rust, the same job is done by a macro, `println!`, with an
exclamation mark. RT's `print` is an ordinary function, and it accepts any
number of values of any type, separated by spaces:

```rt
fn main() {
    let name = "world"
    print("Hello, {name}!")
    print("one", 2, 3.5, true)
}
```

```output
Hello, world!
one 2 3.5 true
```

Inside a string, anything between braces is replaced by its value. That is
*interpolation*, and you will use it constantly. A value can be any expression:
`"{name}"`, `"{2 + 2}"` and `"{name.len()}"` all work.

Notice what is missing: there are no semicolons. In RT a statement ends where
its line ends. You may write `;` to put two statements on one line, but you
rarely need to.

## What happens when you run it

`rt run` does three things. It translates your `.rt` files into Rust, it asks
`cargo` to compile that Rust, and it runs the result. You can see the first
step on its own with `rt emit`:

```console
$ rt emit src/main.rt
```

For `hello_world`, the Rust it prints starts like this:

```rust
fn main() {
    println!("Hello, world!");
}
```

(The full output begins with a one-line comment and ends with a small helper
module named `__rt`, which RT adds to every file. Later chapters explain it
where it matters.)

Nothing is hidden: RT wrote the Rust you would have written, and `println!` is
what `print` became. The generated files live in a hidden folder named `.rt`,
which `rt` created inside your project the first time you ran it:

```text
hello_world/
├── .rt/            generated Rust project and build output
├── rt.lock         exact versions of dependencies
├── rt.toml         your manifest
└── src/
    └── main.rt     your program
```

The whole path from your file to a running program looks like this:

```text
src/main.rt  --rt-->  .rt/src/main.rs  --cargo-->  .rt/target/debug/hello_world
```

The result is a native executable, like any compiled Rust program. It needs
neither `rt` nor Rust to run, so you can copy it to another machine of the same
kind and run it there.

Doing this by hand is fine for a first program, but real projects need more
than a manifest and a source file: a `.gitignore`, dependencies, tests. The
next section shows the command that sets all of that up for you.
