# Installation

`rt` is a translator. It turns your `.rt` files into Rust and then asks `cargo`,
Rust's build tool, to compile the result. So installing RT takes two steps:
install Rust, then install `rt`.

The commands in this book are for a terminal on macOS or Linux. Lines that
start with `$` are what you type; the other lines are what the computer prints.
RT is tested on those two systems. On Windows, the easiest route
is WSL, the Windows Subsystem for Linux: inside it, every step here applies as
written.

## Installing Rust

RT needs Rust 1.88 or newer. The standard way to get Rust is `rustup`, which
installs the compiler, `cargo`, and a way to update both later:

```console
$ curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Accept the default installation. It puts `rustc`, `cargo` and `rustup` in
`~/.cargo/bin` and adds that folder to your `PATH`. Open a new terminal so the
change takes effect, then check:

```console
$ rustc --version
rustc 1.95.0 (59807616e 2026-04-14)
```

Your numbers will differ. What matters is that the version is 1.88 or higher.
If it is lower, run `rustup update`.

Rust also needs a linker, which comes with a C toolchain. On macOS, run
`xcode-select --install`. On Linux, install your distribution's compiler
package, for example `sudo apt install build-essential` on Debian and Ubuntu.
If you skip this step, the first build ends with an error about a missing
linker, and you can come back and do it then.

## Installing rt

Install `rt` from the project's repository:

```console
$ cargo install --git https://github.com/Shivam909058/easy-rust
```

Cargo downloads the source, compiles it, and puts the `rt` command in
`~/.cargo/bin`, next to `cargo` itself.

If you prefer to work from a copy of the source, clone the repository and
install from it:

```console
$ git clone https://github.com/Shivam909058/easy-rust
$ cd easy-rust
$ cargo install --path .
```

You still need Rust installed after that, because `rt` calls `cargo` every time
it builds your program.

### Prebuilt binaries

Or download a prebuilt binary (you still need Rust: `rt` calls `cargo`). Pick
your system: `aarch64-apple-darwin` (Apple silicon), `x86_64-apple-darwin`
(Intel Mac), `x86_64-unknown-linux-gnu` or `aarch64-unknown-linux-gnu`:

```console
$ curl -sSfL https://github.com/Shivam909058/easy-rust/releases/latest/download/rt-aarch64-apple-darwin.tar.gz | tar -xz
$ sudo mv rt /usr/local/bin/
```

All binaries and their checksums are on the [releases page](https://github.com/Shivam909058/easy-rust/releases).

Check that it works:

```console
$ rt version
rt 0.1.0
```

`rt help` lists every command. [Hello, rt!](ch01-03-hello-rt.md) walks through
the ones you will use first.

## Updating and uninstalling

To update RT, run the same `cargo install` command again. Add `--force` to
reinstall even when cargo thinks the installed version is current. To update
Rust itself, run `rustup update`.

To remove RT, run `cargo uninstall rt-lang`. The package is named `rt-lang`;
the command it installs is `rt`. To remove Rust, run `rustup self uninstall`.

## Setting up your editor

RT's syntax is close enough to Rust's that Rust highlighting works well for
`.rt` files. Tell your editor to treat the `.rt` extension as Rust, and you
get colors and indentation. `rust-analyzer` does not read `.rt` files, so for
errors use `rt check`, which the next chapter introduces.
[Appendix D](appendix-04-tools.md) has the exact settings for VS Code, Neovim
and other editors.

## Troubleshooting

- **`rt: command not found`.** The folder `~/.cargo/bin` is not on your
  `PATH`. Open a new terminal, or add `export PATH="$HOME/.cargo/bin:$PATH"` to
  your shell's startup file.
- **An error about a linker, or `cc` not found,** while installing or building.
  The C toolchain from the previous section is missing.
- **An error saying a package requires a newer `rustc`.** Run `rustup update`
  and try again.

Anything else is in [Appendix E](appendix-05-faq.md).
