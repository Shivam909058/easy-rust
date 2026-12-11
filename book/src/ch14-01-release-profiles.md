# Release Profiles

A *release profile* is a named set of compiler settings. You will use two of
them all the time:

- **dev**, used by `rt build` and `rt run`. It compiles quickly and keeps checks
  that help you find bugs, but the program runs slower.
- **release**, used with `--release`. It takes longer to compile and produces a
  much faster program.

```sh
rt run              # dev: fast to compile
rt build --release  # release: fast to run
```

The release binary is written to `.rt/target/release/<name>`. Measure speed only
with this one; a dev build says very little about how fast your program is.

## Changing a profile

Add a `[profile.*]` section to `rt.toml` to override the defaults. The most
common setting is `opt-level`, from `0` (no optimization) to `3` (the most). The
defaults are:

```toml
[profile.dev]
opt-level = 0

[profile.release]
opt-level = 3
```

You only write the settings you want to change. For example, to make a release
build smaller and a little faster, at the cost of a longer compile:

```toml
[profile.release]
lto = true          # optimize across all crates at once
codegen-units = 1   # compile each crate as one unit
strip = true        # remove debug symbols from the binary
```

One difference between the profiles can surprise you. Integer overflow stops a
dev build with a panic, while a release build wraps around silently:

```rt,should_panic
fn main() {
    var level: u8 = 250
    for _ in 0..10 {
        level += 1
    }
    print(level)
}
```

If you want release builds to check too, add `overflow-checks = true` to
`[profile.release]`. In a [workspace](ch14-03-workspaces.md), profiles go in the
root `rt.toml`. The cargo documentation lists
[every setting](https://doc.rust-lang.org/cargo/reference/profiles.html).
