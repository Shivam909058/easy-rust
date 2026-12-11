# An I/O Project: Building a Command Line Program

This chapter is a chance to use what you have learned so far. You will build
`minigrep`, a small version of the classic tool `grep`. It takes a piece of text
and a file name, reads the file and prints every line that contains the text.

Along the way the project brings together much of the earlier chapters:
[strings](ch08-02-strings.md), [lists](ch08-01-lists.md),
[structs](ch05-00-structs.md), [errors](ch09-00-error-handling.md),
[modules](ch07-00-modules.md) and [tests](ch11-00-testing.md). It also
introduces three new things that every command line tool needs: reading
arguments, reading environment variables and writing to the error stream.

The finished tool works like this:

```sh
rt run -- frog poem.txt
```

Everything after `--` goes to your program, not to `rt`. In a released build you
would run `minigrep frog poem.txt` instead.

We build it in steps, the way you would in real life:

1. [Accepting command line arguments](ch12-01-arguments.md): read the query and
   the file name.
2. [Reading a file](ch12-02-reading-a-file.md): load the file into a string.
3. [Refactoring for modularity and errors](ch12-03-refactoring.md): group the
   settings in a struct, report bad input without panicking, and move the logic
   into a library.
4. [Adding functionality with tests](ch12-04-adding-functionality-with-tests.md):
   write the `search` function test first.
5. [Working with environment variables](ch12-05-environment-variables.md): add
   an `IGNORE_CASE` switch.
6. [Writing errors to stderr](ch12-06-stderr.md): keep results and error
   messages apart.

Create the project now:

```sh
rt new minigrep
cd minigrep
```

and put a small file named `poem.txt` next to `rt.toml`. Any text will do; this
one is used throughout the chapter:

```text
I am nobody
Who are you
How public, like a frog
To tell your name the livelong day
To an admiring bog
```
