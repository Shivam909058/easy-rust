//! `rt doctor`: checks the toolchain and the current project, and prints how to
//! fix each problem it finds. Safe to run any time; it only reads files and
//! regenerates the hidden `.rt/` folder (as `rt check` would).

use std::env;
use std::fs;
use std::io::IsTerminal;
use std::path::Path;
use std::process::{Command, ExitCode};

use crate::project::{self, MANIFEST, Transpiled};

/// Oldest rustc that builds RT's generated code (edition 2024).
const MIN_RUST: (u32, u32) = (1, 85);

struct Report {
    color: bool,
    problems: usize,
    warnings: usize,
}

impl Report {
    fn line(&mut self, status: &str, msg: &str, fix: Option<&str>) {
        let (label, code) = match status {
            "ok" => ("ok   ", "32"),
            "warn" => ("warn ", "33"),
            _ => ("FAIL ", "31"),
        };
        match status {
            "ok" => {}
            "warn" => self.warnings += 1,
            _ => self.problems += 1,
        }
        let label = if self.color {
            format!("\x1b[1;{code}m{label}\x1b[0m")
        } else {
            label.to_string()
        };
        println!("  {label} {msg}");
        if let Some(f) = fix {
            println!("        fix: {f}");
        }
    }

    fn section(&self, title: &str) {
        if self.color {
            println!("\x1b[1m{title}\x1b[0m");
        } else {
            println!("{title}");
        }
    }
}

/// `rustc 1.95.0 (59807616e 2026-04-14)` → (1, 95)
fn rust_version(text: &str) -> Option<(u32, u32)> {
    let v = text.split_whitespace().nth(1)?;
    let mut parts = v.split('.');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

fn tool_version(tool: &str) -> Option<String> {
    let out = Command::new(tool).arg("--version").output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub fn run() -> anyhow::Result<ExitCode> {
    let mut r = Report {
        color: std::io::stdout().is_terminal(),
        problems: 0,
        warnings: 0,
    };

    r.section("Tools");
    r.line("ok", &format!("rt {}", env!("CARGO_PKG_VERSION")), None);
    match tool_version("cargo") {
        Some(v) => r.line("ok", &v, None),
        None => r.line(
            "fail",
            "cargo is not installed or not on PATH",
            Some("install Rust from https://rustup.rs"),
        ),
    }
    match tool_version("rustc")
        .as_deref()
        .map(|v| (v.to_string(), rust_version(v)))
    {
        Some((v, Some(ver))) if ver >= MIN_RUST => r.line("ok", &v, None),
        Some((v, _)) => r.line(
            "fail",
            &format!("{v}: RT needs Rust {}.{} or newer", MIN_RUST.0, MIN_RUST.1),
            Some("rustup update stable"),
        ),
        None => r.line(
            "fail",
            "rustc is not installed or not on PATH",
            Some("install Rust from https://rustup.rs"),
        ),
    }

    let cwd = env::current_dir()?;
    let Ok(root) = project::find_root(&cwd) else {
        r.section("Project");
        r.line(
            "warn",
            "this folder is not inside an RT project (no rt.toml here or above)",
            Some("`rt new <name>` starts a project; `rt init` converts a cargo project"),
        );
        return Ok(finish(&r));
    };
    r.section(&format!("Project at {}", root.display()));
    let proj = match project::load(&root) {
        Ok(p) => p,
        Err(e) => {
            r.line("fail", &format!("could not read the project: {e:#}"), None);
            return Ok(finish(&r));
        }
    };

    let mut sources = String::new();
    for pkg in &proj.packages {
        let dir = root.join(&pkg.dir);
        let manifest = fs::read_to_string(dir.join(MANIFEST)).unwrap_or_default();
        r.line(
            "ok",
            &format!("package `{}` ({})", pkg.name, dir.join(MANIFEST).display()),
            None,
        );
        check_edition(&mut r, &manifest, &pkg.name);
        if dir.join("Cargo.toml").is_file() {
            r.line(
                "warn",
                &format!(
                    "{} has a Cargo.toml next to rt.toml; rt only reads rt.toml",
                    dir.display()
                ),
                Some("move anything you need from Cargo.toml into rt.toml, then delete Cargo.toml"),
            );
        }
        let entry = ["src/main.rt", "src/lib.rt", "src/main.rs", "src/lib.rs"]
            .iter()
            .any(|f| dir.join(f).is_file());
        if !entry && !dir.join("src/bin").is_dir() {
            r.line(
                "warn",
                &format!("`{}` has no src/main.rt or src/lib.rt", pkg.name),
                Some("add src/main.rt with `fn main() { }`"),
            );
        }
        sources.push_str(&read_rt_sources(&dir.join("src")));
        let uses = |needle: &str| sources.contains(needle);
        let needs = [
            (
                uses("async fn main") || uses("async test"),
                "tokio",
                "rt add tokio --features full",
                "async code needs tokio",
            ),
            (
                uses("Serialize") || uses("Deserialize"),
                "serde",
                "rt add serde --features derive",
                "serde derives need serde",
            ),
            (
                uses("serde_json"),
                "serde_json",
                "rt add serde_json",
                "the code uses serde_json",
            ),
        ];
        for (used, dep, fix, why) in needs {
            if used && !pkg.deps.contains(dep) {
                r.line(
                    "fail",
                    &format!("`{}`: {why}, but `{dep}` is not in rt.toml", pkg.name),
                    Some(fix),
                );
            }
        }
        sources.clear();
    }

    match project::transpile(&proj, true) {
        Ok(Transpiled::Ok(map)) => r.line(
            "ok",
            &format!("{} RT file(s) translate to Rust cleanly", map.len()),
            None,
        ),
        Ok(Transpiled::SyntaxErrors(errs)) => {
            let first = &errs[0];
            r.line(
                "fail",
                &format!(
                    "{} problem(s) in RT code; first: {}:{}: {}",
                    errs.len(),
                    first.file,
                    first.line,
                    first.msg
                ),
                Some("`rt check` shows all of them with the source line"),
            );
        }
        Err(e) => {
            let msg = format!("{e:#}");
            let fix = msg.contains("anyhow").then_some("rt add anyhow");
            r.line(
                "fail",
                msg.lines().next().unwrap_or("translation failed"),
                fix,
            );
        }
    }

    let ignored = fs::read_to_string(root.join(".gitignore")).unwrap_or_default();
    if ignored
        .lines()
        .any(|l| matches!(l.trim(), ".rt/" | ".rt" | "/.rt" | "/.rt/"))
    {
        r.line("ok", ".gitignore ignores the generated .rt/ folder", None);
    } else {
        r.line(
            "warn",
            ".gitignore does not ignore .rt/ (generated code would be committed)",
            Some("rt init"),
        );
    }
    if root.join("AGENTS.md").is_file() {
        r.line(
            "ok",
            "AGENTS.md explains this project to AI assistants",
            None,
        );
    } else {
        r.line(
            "warn",
            "no AGENTS.md: AI assistants won't know this is an RT project",
            Some("rt init"),
        );
    }
    Ok(finish(&r))
}

fn check_edition(r: &mut Report, manifest: &str, name: &str) {
    let edition = manifest.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == "edition").then(|| v.trim().trim_matches('"').to_string())
    });
    match edition.as_deref() {
        Some("2021" | "2024") => {}
        Some(e) => r.line(
            "fail",
            &format!("`{name}` uses edition {e}; RT's generated code needs 2021 or newer"),
            Some("set edition = \"2024\" under [package] in rt.toml"),
        ),
        None => r.line(
            "warn",
            &format!("`{name}` has no edition in rt.toml (cargo then assumes 2015)"),
            Some("add edition = \"2024\" under [package] in rt.toml"),
        ),
    }
}

fn read_rt_sources(dir: &Path) -> String {
    let mut out = String::new();
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = entry.path();
        if p.is_dir() {
            out.push_str(&read_rt_sources(&p));
        } else if p.extension().is_some_and(|e| e == "rt") {
            out.push_str(&fs::read_to_string(&p).unwrap_or_default());
        }
    }
    out
}

fn finish(r: &Report) -> ExitCode {
    println!();
    match (r.problems, r.warnings) {
        (0, 0) => println!("Everything looks good. Next: rt run"),
        (0, w) => println!("No problems, {w} warning(s)."),
        (p, w) => println!(
            "{p} problem(s), {w} warning(s). Apply the fixes above, then run rt doctor again."
        ),
    }
    println!("Still stuck? Ask your AI assistant: AGENTS.md in your project explains RT to it.");
    if r.problems > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rustc_versions() {
        assert_eq!(
            rust_version("rustc 1.95.0 (59807616e 2026-04-14)"),
            Some((1, 95))
        );
        assert_eq!(rust_version("rustc 1.84.1"), Some((1, 84)));
        assert!(rust_version("garbage").is_none());
        assert!((1, 84) < MIN_RUST && (1, 95) >= MIN_RUST);
    }
}
