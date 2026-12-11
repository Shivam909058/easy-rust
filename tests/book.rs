//! Every RT example in the book is a real program. This test takes each
//! ```rt block from book/src/**/*.md, builds them all with `rt`, runs them and
//! compares what they print with the ```output block that follows.
//!
//!     cargo test --test book                      # the whole book
//!     BOOK_FILTER=ch04 cargo test --test book     # only files whose path contains "ch04"
//!     BOOK_FILTER=ch04,ch05 ...                   # several
//!
//! Info strings (see book/STYLE.md):
//!   rt                program: builds and exits with 0; stdout must equal the ```output block after it
//!   rt,no_run         must build; not run (servers, network, endless loops)
//!   rt,should_panic   must build, and running it must fail
//!   rt,test           its `test "..." { }` blocks must pass (`fn main` optional)
//!   rt,compile_fail   must NOT build: shows an error on purpose
//!   rt,warnings       may produce compiler warnings (otherwise a warning fails the check)
//!   rt,ignore         not checked (fragments, multi-file layouts)
//! A ```stdin block between the code and its output is fed to the program.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const DEPS: &str = r#"anyhow = "1.0"
thiserror = "2.0"
rand = "0.9"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.54", features = ["full"] }
"#;

struct Example {
    id: String,
    md: String,
    /// line in the .md file of the first code line
    line: usize,
    code: String,
    flags: Vec<String>,
    stdin: Option<String>,
    output: Option<String>,
}

impl Example {
    fn has(&self, flag: &str) -> bool {
        self.flags.iter().any(|f| f == flag)
    }
}

/// (info string, first code line index, code)
fn fenced_blocks(text: &str) -> Vec<(String, usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i].trim_start();
        let ticks = l.chars().take_while(|c| *c == '`').count();
        if ticks < 3 {
            i += 1;
            continue;
        }
        let fence = &l[..ticks];
        let info = l[ticks..].trim().to_string();
        let start = i + 1;
        let mut j = start;
        while j < lines.len() {
            let t = lines[j].trim_start();
            if t.starts_with(fence) && t.trim_start_matches('`').trim().is_empty() {
                break;
            }
            j += 1;
        }
        let indent = lines[i].len() - l.len();
        let code: Vec<&str> = lines[start..j.min(lines.len())]
            .iter()
            .map(|c| {
                if c.len() >= indent && c[..indent].trim().is_empty() {
                    &c[indent..]
                } else {
                    c.trim_start()
                }
            })
            .collect();
        blocks.push((info, start, code.join("\n")));
        i = j + 1;
    }
    blocks
}

fn examples_in(md: &Path, rel: &str) -> Vec<Example> {
    let text = fs::read_to_string(md).expect("read markdown");
    let stem: String = md
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let blocks = fenced_blocks(&text);
    let mut out = Vec::new();
    let mut k = 0;
    while k < blocks.len() {
        let (info, start, code) = &blocks[k];
        let mut parts = info.split(',').map(str::trim);
        if parts.next() != Some("rt") {
            k += 1;
            continue;
        }
        let flags: Vec<String> = parts.filter(|p| !p.is_empty()).map(String::from).collect();
        let mut m = k + 1;
        let mut stdin = None;
        let mut output = None;
        if blocks.get(m).is_some_and(|b| b.0 == "stdin") {
            stdin = Some(blocks[m].2.clone());
            m += 1;
        }
        if blocks.get(m).is_some_and(|b| b.0 == "output") {
            output = Some(blocks[m].2.clone());
            m += 1;
        }
        out.push(Example {
            id: format!("{stem}_{}", out.len() + 1),
            md: rel.to_string(),
            line: start + 1,
            code: code.clone(),
            flags,
            stdin,
            output,
        });
        k = m;
    }
    out
}

fn markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = entry.path();
        if p.is_dir() {
            markdown_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "md") {
            out.push(p);
        }
    }
}

/// `rt`, building into the shared cargo build directory.
fn rt_in(dir: &Path, args: &[&str], target: &Path) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_rt"))
        .args(args)
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target)
        .output()
        .expect("start rt");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// `src/bin/<id>.rt:7` → `book/src/x.md:42` so failures point at the book.
fn to_book_lines(text: &str, examples: &[&Example]) -> String {
    let mut out = text.to_string();
    for ex in examples {
        let tag = format!("src/bin/{}.rt:", ex.id);
        while let Some(pos) = out.find(&tag) {
            let rest = &out[pos + tag.len()..];
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            let n: usize = digits.parse().unwrap_or(1);
            let mut end = pos + tag.len() + digits.len();
            if out[end..].starts_with(':') {
                end += 1 + out[end + 1..]
                    .chars()
                    .take_while(char::is_ascii_digit)
                    .count();
            }
            out.replace_range(pos..end, &format!("{}:{}", ex.md, ex.line + n.max(1) - 1));
        }
    }
    out
}

/// Runs a built example with a time limit; returns (exit ok, stdout, stderr).
fn run_example(exe: &Path, stdin: Option<&str>) -> Result<(bool, String, String), String> {
    let mut child = Command::new(exe)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("could not start: {e}"))?;
    if let (Some(input), Some(mut pipe)) = (stdin, child.stdin.take()) {
        let _ = pipe.write_all(input.as_bytes());
        let _ = pipe.write_all(b"\n");
    }
    let mut out_pipe = child.stdout.take().expect("stdout");
    let mut err_pipe = child.stderr.take().expect("stderr");
    let out_t = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = out_pipe.read_to_string(&mut s);
        s
    });
    let err_t = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = err_pipe.read_to_string(&mut s);
        s
    });
    let started = Instant::now();
    let status = loop {
        if let Some(st) = child.try_wait().map_err(|e| e.to_string())? {
            break st;
        }
        if started.elapsed() > Duration::from_secs(30) {
            let _ = child.kill();
            return Err("still running after 30s (mark servers and loops as rt,no_run)".into());
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let stdout = out_t.join().unwrap_or_default();
    let stderr = err_t.join().unwrap_or_default();
    Ok((status.success(), stdout, stderr))
}

fn normalize(s: &str) -> String {
    s.lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim_end()
        .to_string()
}

fn write_package(dir: &Path, name: &str) {
    fs::create_dir_all(dir).expect("mkdir");
    fs::write(
        dir.join("rt.toml"),
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n{DEPS}"),
    )
    .expect("manifest");
}

fn check_summary(book: &Path, failures: &mut Vec<String>) {
    let summary = fs::read_to_string(book.join("SUMMARY.md")).unwrap_or_default();
    for (i, line) in summary.lines().enumerate() {
        if let Some(start) = line.find("](") {
            let target: String = line[start + 2..]
                .chars()
                .take_while(|c| *c != ')')
                .collect();
            if !target.is_empty() && !book.join(&target).is_file() {
                failures.push(format!(
                    "book/src/SUMMARY.md:{}: links to missing file {target}",
                    i + 1
                ));
            }
        }
    }
}

#[test]
fn book_examples_build_and_print_what_the_book_says() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let book = root.join("book/src");
    let filter = std::env::var("BOOK_FILTER").unwrap_or_default();
    let filters: Vec<&str> = filter
        .split(',')
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .collect();
    let mut failures = Vec::new();
    if filters.is_empty() {
        check_summary(&book, &mut failures);
    }

    let mut files = Vec::new();
    markdown_files(&book, &mut files);
    files.sort();
    let mut examples = Vec::new();
    for f in &files {
        let rel = f
            .strip_prefix(root)
            .unwrap_or(f)
            .to_string_lossy()
            .replace('\\', "/");
        if filters.is_empty() || filters.iter().any(|x| rel.contains(x)) {
            examples.extend(examples_in(f, &rel));
        }
    }
    let key: String = if filters.is_empty() {
        "all".into()
    } else {
        filters.join("_")
    };
    let key: String = key
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let base = root.join("target/booktest").join(&key);
    let work = base.join("pkg");
    // every filter shares one build cache: dependencies compile once, and disk use stays flat
    let bins = root.join("target/booktest/shared-target");

    // --- programs, no_run, should_panic and test examples share one package
    let shared: Vec<&Example> = examples
        .iter()
        .filter(|e| !e.has("ignore") && !e.has("compile_fail"))
        .collect();
    let _ = fs::remove_dir_all(work.join("src"));
    fs::create_dir_all(work.join("src/bin")).expect("mkdir");
    // a name per filter: packages sharing a build cache must not share a name
    write_package(&work, &format!("book-{}", key.replace('_', "-")));
    for ex in &shared {
        let mut code = ex.code.clone();
        if ex.has("test") && !code.contains("fn main") {
            code.push_str("\n\nfn main() {}\n");
        }
        fs::write(work.join(format!("src/bin/{}.rt", ex.id)), code + "\n").expect("write example");
        let _ = fs::remove_file(bins.join("debug").join(&ex.id));
    }
    if !shared.is_empty() {
        let (_, stderr) = rt_in(&work, &["build", "--keep-going"], &bins);
        let blocks: Vec<&str> = stderr.split("\n\n").collect();
        for ex in &shared {
            let tag = format!("src/bin/{}.rt", ex.id);
            let exe = bins.join("debug").join(&ex.id);
            if !exe.is_file() {
                let msgs: Vec<&str> = blocks
                    .iter()
                    .copied()
                    .filter(|b| b.contains(&tag))
                    .collect();
                failures.push(format!(
                    "{}:{}: does not compile\n{}",
                    ex.md,
                    ex.line,
                    to_book_lines(&msgs.join("\n\n"), &shared)
                ));
                continue;
            }
            if !ex.has("warnings") {
                let warns: Vec<&str> = blocks
                    .iter()
                    .copied()
                    .filter(|b| b.lines().any(|l| l.starts_with("warning")) && b.contains(&tag))
                    .collect();
                if !warns.is_empty() {
                    failures.push(format!(
                        "{}:{}: compiler warnings (fix them, or mark the block rt,warnings)\n{}",
                        ex.md,
                        ex.line,
                        to_book_lines(&warns.join("\n\n"), &shared)
                    ));
                }
            }
            if ex.has("no_run") || ex.has("test") {
                continue;
            }
            match run_example(&exe, ex.stdin.as_deref()) {
                Err(e) => failures.push(format!("{}:{}: {e}", ex.md, ex.line)),
                Ok((ok, stdout, stderr)) => {
                    if ex.has("should_panic") {
                        if ok {
                            failures.push(format!(
                                "{}:{}: marked should_panic but exited successfully",
                                ex.md, ex.line
                            ));
                        }
                    } else if !ok {
                        failures.push(format!(
                            "{}:{}: program failed\n{}",
                            ex.md,
                            ex.line,
                            to_book_lines(&stderr, &shared)
                        ));
                    }
                    if let Some(expected) = &ex.output
                        && normalize(&stdout) != normalize(expected)
                    {
                        failures.push(format!(
                            "{}:{}: output differs from the ```output block\n--- expected\n{}\n--- actual\n{}",
                            ex.md,
                            ex.line,
                            normalize(expected),
                            normalize(&stdout)
                        ));
                    }
                }
            }
        }
        let tests: Vec<&&Example> = shared.iter().filter(|e| e.has("test")).collect();
        if !tests.is_empty() {
            let manifest = work.join(".rt/Cargo.toml");
            let mut cmd = Command::new("cargo");
            cmd.arg("test")
                .arg("--manifest-path")
                .arg(&manifest)
                .arg("-q")
                .env("CARGO_TARGET_DIR", &bins);
            for t in &tests {
                cmd.arg("--bin").arg(&t.id);
            }
            let out = cmd.output().expect("run cargo test");
            if !out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout).to_string()
                    + &String::from_utf8_lossy(&out.stderr);
                failures.push(format!(
                    "test blocks failed\n{}",
                    to_book_lines(&text, &shared)
                ));
            }
        }
    }

    // --- compile_fail examples: each must fail to build on its own
    for ex in examples.iter().filter(|e| e.has("compile_fail")) {
        let dir = base.join("cf").join(&ex.id);
        let _ = fs::remove_dir_all(dir.join("src"));
        fs::create_dir_all(dir.join("src")).expect("mkdir");
        // a unique package name: they share one build cache, and cargo keys it by name
        write_package(&dir, &format!("cf-{}", ex.id.replace('_', "-")));
        fs::write(dir.join("src/main.rt"), ex.code.clone() + "\n").expect("write");
        // one shared build cache, so dependencies compile once for all of them
        let out = Command::new(env!("CARGO_BIN_EXE_rt"))
            .arg("check")
            .current_dir(&dir)
            .env("CARGO_TARGET_DIR", &bins)
            .output()
            .expect("start rt");
        let ok = out.status.success();
        if ok {
            failures.push(format!(
                "{}:{}: marked compile_fail but it compiles",
                ex.md, ex.line
            ));
        }
    }

    println!(
        "checked {} examples in {} markdown files",
        examples.len(),
        files.len()
    );
    assert!(
        failures.is_empty(),
        "\n{} problem(s):\n\n{}\n",
        failures.len(),
        failures.join("\n\n")
    );
}
