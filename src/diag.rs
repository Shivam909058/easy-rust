//! Runs cargo and translates what it says back into RT terms: compiler
//! diagnostics and panic locations point at `.rt` files and lines.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{BufRead, BufReader, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result};
use serde_json::Value;

use crate::project::{SourceMap, SyntaxError};

pub struct Artifact {
    pub name: String,
    pub package: String,
    pub is_bin: bool,
    pub executable: Option<PathBuf>,
}

pub struct BuildResult {
    pub ok: bool,
    pub artifacts: Vec<Artifact>,
}

struct Style {
    on: bool,
}

impl Style {
    fn paint(&self, code: &str, s: &str) -> String {
        if self.on {
            format!("\x1b[{code}m{s}\x1b[0m")
        } else {
            s.to_string()
        }
    }
}

/// Runs `cargo <args> --message-format=json`, printing mapped diagnostics.
pub fn cargo_build(root: &Path, args: &[String], map: &SourceMap) -> Result<BuildResult> {
    let mut child = Command::new("cargo")
        .args(args)
        .arg("--message-format=json")
        .current_dir(root)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .context("could not start cargo; is Rust installed? (https://rustup.rs)")?;
    let stdout = child.stdout.take().context("cargo stdout")?;
    let style = Style {
        on: std::io::stderr().is_terminal(),
    };
    let mut sources = Sources {
        root: root.to_path_buf(),
        cache: HashMap::new(),
    };
    let mut seen = HashSet::new();
    let mut artifacts = Vec::new();
    let mut ok = true;
    let mut err = std::io::stderr().lock();
    for line in BufReader::new(stdout).lines() {
        let line = line?;
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        match v["reason"].as_str() {
            Some("compiler-message") => {
                if let Some(text) = render(&v["message"], map, &mut sources, &style)
                    && seen.insert(text.clone())
                {
                    writeln!(err, "{text}")?;
                }
            }
            Some("compiler-artifact") => {
                let kinds = v["target"]["kind"].as_array().cloned().unwrap_or_default();
                artifacts.push(Artifact {
                    name: v["target"]["name"].as_str().unwrap_or_default().to_string(),
                    package: v["package_id"].as_str().unwrap_or_default().to_string(),
                    is_bin: kinds.iter().any(|k| k == "bin"),
                    executable: v["executable"].as_str().map(PathBuf::from),
                });
            }
            Some("build-finished") => ok = v["success"].as_bool().unwrap_or(false),
            _ => {}
        }
    }
    let status = child.wait()?;
    Ok(BuildResult {
        ok: ok && status.success(),
        artifacts,
    })
}

struct Sources {
    root: PathBuf,
    cache: HashMap<String, Vec<String>>,
}

impl Sources {
    fn line(&mut self, file: &str, n: u32) -> Option<String> {
        let root = &self.root;
        let lines = self.cache.entry(file.to_string()).or_insert_with(|| {
            fs::read_to_string(root.join(file))
                .map(|s| s.lines().map(str::to_string).collect())
                .unwrap_or_default()
        });
        lines.get(n.checked_sub(1)? as usize).cloned()
    }
}

/// `src/main.rs` line 12 → (`src/main.rt`, 7).
/// Like `map_span_direct`, but an error inside a macro (`format!`) is placed
/// where the macro was called.
fn map_span(span: &Value, map: &SourceMap) -> Option<(String, u32)> {
    map_span_direct(span, map).or_else(|| map_span(&span.get("expansion")?["span"], map))
}

fn map_span_direct(span: &Value, map: &SourceMap) -> Option<(String, u32)> {
    let file = span["file_name"].as_str()?;
    let (rt, lines) = map.get(file)?;
    let line = span["line_start"].as_u64()? as usize;
    lines.get(line.checked_sub(1)?).map(|l| (rt.clone(), *l))
}

fn render(msg: &Value, map: &SourceMap, src: &mut Sources, st: &Style) -> Option<String> {
    let level = msg["level"].as_str()?;
    let text = msg["message"].as_str()?;
    if level == "failure-note"
        || text.starts_with("aborting due to")
        || text.ends_with("warnings emitted")
        || text.ends_with("warning emitted")
    {
        return None;
    }
    let spans = msg["spans"].as_array().cloned().unwrap_or_default();
    let primary = spans
        .iter()
        .find(|s| s["is_primary"].as_bool() == Some(true));
    let Some((file, line)) = primary.and_then(|s| map_span(s, map)) else {
        // Not in RT code (a dependency, or a cargo-level message): show rustc's own text.
        return msg["rendered"].as_str().map(|r| r.trim_end().to_string());
    };
    let color = if level == "error" { "1;31" } else { "1;33" };
    let code = msg["code"]["code"]
        .as_str()
        .map(|c| format!("[{c}]"))
        .unwrap_or_default();
    let mut out = format!(
        "{}: {}\n",
        st.paint(color, &format!("{level}{code}")),
        st.paint("1", text)
    );
    out.push_str(&format!("  {} {file}:{line}\n", st.paint("1;34", "-->")));
    if let Some(src_line) = src.line(&file, line) {
        let n = line.to_string();
        let gutter = " ".repeat(n.len());
        out.push_str(&format!("{} {}\n", gutter, st.paint("1;34", "|")));
        out.push_str(&format!(
            "{} {} {src_line}\n",
            st.paint("1;34", &n),
            st.paint("1;34", "|")
        ));
        if let Some(label) = primary.and_then(|s| s["label"].as_str()) {
            let indent: String = src_line.chars().take_while(|c| c.is_whitespace()).collect();
            out.push_str(&format!(
                "{} {} {indent}{}\n",
                gutter,
                st.paint("1;34", "|"),
                st.paint(color, &format!("^ {label}"))
            ));
        }
    }
    for s in spans
        .iter()
        .filter(|s| s["is_primary"].as_bool() != Some(true))
    {
        if let (Some(label), Some((f, l))) = (s["label"].as_str(), map_span(s, map)) {
            out.push_str(&format!("  = note: {label} ({f}:{l})\n"));
        }
    }
    if let Some(children) = msg["children"].as_array() {
        for c in children {
            let (Some(lvl), Some(m)) = (c["level"].as_str(), c["message"].as_str()) else {
                continue;
            };
            if m.is_empty() {
                continue;
            }
            let at = c["spans"]
                .as_array()
                .and_then(|ss| ss.iter().find_map(|s| map_span(s, map)));
            let loc = at.map(|(f, l)| format!(" ({f}:{l})")).unwrap_or_default();
            out.push_str(&format!("  = {lvl}: {m}{loc}\n"));
        }
    }
    Some(out)
}

/// Rewrites `src/main.rs:12:5` (panics, test failures) to `src/main.rt:7`.
pub fn rewrite_locations(line: &str, map: &SourceMap) -> String {
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort_by_key(|k| std::cmp::Reverse(k.len()));
    let mut out = line.to_string();
    for generated in keys {
        let (rt, lines) = &map[generated];
        let mut from = 0;
        while let Some(found) = out[from..].find(generated.as_str()) {
            let start = from + found;
            let after = start + generated.len();
            let digits = |s: &str| s.chars().take_while(char::is_ascii_digit).count();
            let rest = &out[after..];
            let n = rest.strip_prefix(':').map_or(0, digits);
            if n == 0 {
                from = after;
                continue;
            }
            let gen_line: usize = rest[1..=n].parse().unwrap_or(0);
            let mut end = after + 1 + n;
            if out[end..].starts_with(':') {
                let c = digits(&out[end + 1..]);
                if c > 0 {
                    end += 1 + c;
                }
            }
            let rt_line = gen_line
                .checked_sub(1)
                .and_then(|i| lines.get(i))
                .copied()
                .unwrap_or(0);
            let replacement = format!("{rt}:{rt_line}");
            out.replace_range(start..end, &replacement);
            from = start + replacement.len();
        }
    }
    out
}

/// Runs a command with stdout/stderr passed through `rewrite_locations`.
pub fn run_mapped(mut cmd: Command, map: &SourceMap, map_stdout: bool) -> Result<i32> {
    cmd.stderr(Stdio::piped());
    if map_stdout {
        cmd.stdout(Stdio::piped());
    }
    let mut child = cmd.spawn().context("starting process")?;
    let pump = |r: Box<dyn std::io::Read + Send>, to_stderr: bool, map: SourceMap| {
        std::thread::spawn(move || {
            for line in BufReader::new(r).lines().map_while(Result::ok) {
                let l = rewrite_locations(&line, &map);
                if to_stderr {
                    eprintln!("{l}")
                } else {
                    println!("{l}")
                }
            }
        })
    };
    let mut threads = Vec::new();
    if let Some(e) = child.stderr.take() {
        threads.push(pump(Box::new(e), true, map.clone()));
    }
    if let Some(o) = child.stdout.take() {
        threads.push(pump(Box::new(o), false, map.clone()));
    }
    let status = child.wait()?;
    for t in threads {
        let _ = t.join();
    }
    Ok(status.code().unwrap_or(1))
}

pub fn print_syntax_errors(errors: &[SyntaxError], root: &Path) {
    let st = Style {
        on: std::io::stderr().is_terminal(),
    };
    let mut src = Sources {
        root: root.to_path_buf(),
        cache: HashMap::new(),
    };
    for e in errors {
        eprintln!("{}: {}", st.paint("1;31", "error"), st.paint("1", &e.msg));
        eprintln!(
            "  {} {}:{}:{}",
            st.paint("1;34", "-->"),
            e.file,
            e.line,
            e.col
        );
        if let Some(l) = src.line(&e.file, e.line) {
            let n = e.line.to_string();
            let caret = " ".repeat(e.col.saturating_sub(1) as usize);
            eprintln!("{} {} {l}", st.paint("1;34", &n), st.paint("1;34", "|"));
            eprintln!(
                "{} {} {caret}{}",
                " ".repeat(n.len()),
                st.paint("1;34", "|"),
                st.paint("1;31", "^")
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_panic_locations() {
        let mut map = SourceMap::new();
        map.insert(
            "src/main.rs".into(),
            ("src/main.rt".into(), vec![1, 1, 4, 9]),
        );
        let out = rewrite_locations("thread 'main' panicked at src/main.rs:4:13:\nboom", &map);
        assert_eq!(out, "thread 'main' panicked at src/main.rt:9:\nboom");
    }

    #[test]
    fn longer_paths_win() {
        let mut map = SourceMap::new();
        map.insert("src/main.rs".into(), ("src/main.rt".into(), vec![1]));
        map.insert(
            "svc/src/main.rs".into(),
            ("svc/src/main.rt".into(), vec![7]),
        );
        assert_eq!(
            rewrite_locations("at svc/src/main.rs:1:1", &map),
            "at svc/src/main.rt:7"
        );
    }
}
