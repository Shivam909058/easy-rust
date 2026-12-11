# More About rt and crates.io

So far you have used `rt new`, `rt run`, `rt build` and `rt test`. This chapter
covers what comes after: tuning how your program is compiled, using other
people's libraries, sharing your own, splitting a project into several
packages, and installing programs.

Underneath, `rt` generates a Rust project in the hidden `.rt/` folder and lets
cargo, Rust's build tool, do the building. So what cargo can do is available to
you, and `rt.toml` is written like cargo's `Cargo.toml`.

- [Release Profiles](ch14-01-release-profiles.md)
- [Using and Sharing Crates](ch14-02-crates.md)
- [Workspaces](ch14-03-workspaces.md)
- [Installing Programs](ch14-04-installing.md)
