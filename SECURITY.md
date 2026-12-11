# Security policy

## Reporting a vulnerability

Report it privately through GitHub: open the repository's **Security** tab and
choose **Report a vulnerability**. Please include the RT code or project that
shows the problem and what an attacker could do with it.

You'll get an answer within a week. Please don't disclose the issue publicly
until a fix is released.

## Scope

`rt` generates Rust code and runs `cargo` on your machine. Problems where `rt`
generates code that is unsafe or behaves differently from what the RT program
says, or where `rt` touches files outside the project and its `.rt/` folder,
are security issues. Vulnerabilities in dependencies of your RT programs belong
to those crates; `cargo audit --file rt.lock` helps find them.
