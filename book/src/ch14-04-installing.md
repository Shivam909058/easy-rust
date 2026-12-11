# Installing Programs

`rt build --release` gives you a single binary. Copy it anywhere and run it; the
machine does not need `rt` or Rust installed, as long as it has the same
operating system and processor type.

```sh
rt build --release
cp .rt/target/release/hello ~/bin/
```

## Installing with cargo

cargo can put the binary on your `PATH` for you, in `~/.cargo/bin`. The
generated Rust project is in `.rt/`, so point cargo at it after a build:

```sh
rt build --release
cargo install --path .rt
```

In a workspace, name the member: `cargo install --path .rt/adder`.

Remove it again with `cargo uninstall <name>`.

## Installing published programs

A program published to crates.io, written in RT or Rust, installs by name. RT
packages are published as ordinary Rust, so `rt` is not needed:

```sh
cargo install ripgrep
```

If your shell cannot find an installed program, check that `~/.cargo/bin` is on
your `PATH`.

## Summary

- `--release` and `[profile.release]` in `rt.toml` control optimization.
- `rt add` and `rt remove` manage dependencies; `rt.lock` pins versions.
- `rt publish` shares a library with both RT and Rust users.
- Workspaces build several packages together.
- `cargo install` puts a program on your `PATH`.
