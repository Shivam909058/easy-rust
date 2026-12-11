//! End-to-end: each example is transpiled by `rt`, compiled by cargo and run.
//! Needs network access the first time (crates.io) and takes a minute cold.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn example(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join(name)
}

/// Runs `rt <args>` in `dir`; returns (success, stdout, stderr).
fn rt(dir: &Path, args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_rt"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("start rt");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into(),
        String::from_utf8_lossy(&out.stderr).into(),
    )
}

fn expected(name: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/expected")
            .join(format!("{name}.txt")),
    )
    .expect("golden file")
}

fn assert_clean_run(name: &str, args: &[&str]) -> String {
    let (ok, stdout, stderr) = rt(&example(name), args);
    assert!(ok, "rt {args:?} failed in {name}:\n{stderr}");
    assert!(
        !stderr.contains("warning"),
        "generated code for {name} has warnings:\n{stderr}"
    );
    stdout
}

#[test]
fn tour_runs_and_tests_pass() {
    assert_eq!(assert_clean_run("tour", &["run"]), expected("tour"));
    assert_clean_run("tour", &["test"]);
}

#[test]
fn features_run() {
    assert_eq!(assert_clean_run("features", &["run"]), expected("features"));
}

#[test]
fn workspace_services_share_a_library() {
    let mut out = assert_clean_run("shop", &["run", "-p", "users"]);
    out.push_str(&assert_clean_run("shop", &["run", "-p", "orders"]));
    assert_eq!(out, expected("shop"));
    assert_clean_run("shop", &["test"]);
}

#[test]
fn web_template_compiles() {
    assert_clean_run("todo-api", &["build"]);
}

/// Compiler errors and panics must point at .rt lines, not generated Rust.
#[test]
fn errors_point_at_rt_source() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("rt-errors");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).expect("mkdir");
    fs::write(
        dir.join("rt.toml"),
        "[package]\nname = \"errs\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n",
    )
    .expect("manifest");

    fs::write(
        dir.join("src/main.rt"),
        "fn main() {\n\n    let n: int = \"ten\"\n}\n",
    )
    .expect("src");
    let (ok, _, stderr) = rt(&dir, &["build"]);
    assert!(!ok);
    assert!(
        stderr.contains("--> src/main.rt:3") && stderr.contains("let n: int = \"ten\""),
        "{stderr}"
    );

    fs::write(
        dir.join("src/main.rt"),
        "fn main() {\n    let xs = [1]\n    print(xs[5])\n}\n",
    )
    .expect("src");
    let (ok, _, stderr) = rt(&dir, &["run"]);
    assert!(!ok);
    assert!(stderr.contains("panicked at src/main.rt:3"), "{stderr}");

    fs::write(
        dir.join("src/main.rt"),
        "fn main() {\n    print(\"unterminated)\n}\n",
    )
    .expect("src");
    let (ok, _, stderr) = rt(&dir, &["build"]);
    assert!(!ok);
    assert!(stderr.contains("src/main.rt:"), "{stderr}");
}

/// The production example: an axum service with config, typed errors, a store,
/// a background worker and HTTP-level integration tests in tests/api.rt.
#[test]
fn production_service_builds_and_its_tests_pass() {
    assert_clean_run("inventory", &["build"]);
    assert_clean_run("inventory", &["test"]);
}

/// Porting: an ordinary cargo project becomes an RT project with `rt init`,
/// builds unchanged, and keeps working after one file is converted to RT.
#[test]
fn rt_init_ports_a_cargo_project() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("rt-init");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).expect("mkdir");
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"legacy\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n",
    )
    .expect("manifest");
    fs::write(
        dir.join("src/main.rs"),
        "mod report;\n\nfn main() {\n    println!(\"{}\", report::line(\"cart\", 2254));\n}\n",
    )
    .expect("main");
    fs::write(
        dir.join("src/report.rs"),
        "pub fn line(label: &str, cents: i64) -> String {\n    format!(\"{label}: ${}.{:02}\", cents / 100, cents % 100)\n}\n",
    )
    .expect("module");

    let (ok, _, stderr) = rt(&dir, &["init"]);
    assert!(ok, "rt init failed: {stderr}");
    assert!(dir.join("rt.toml").is_file() && !dir.join("Cargo.toml").exists());
    assert!(
        dir.join("AGENTS.md").is_file() && dir.join("CLAUDE.md").is_file(),
        "rt init adds the AI assistant guide"
    );

    let (ok, stdout, stderr) = rt(&dir, &["run"]);
    assert!(ok, "unchanged Rust project should build: {stderr}");
    assert_eq!(stdout.trim(), "cart: $22.54");

    fs::remove_file(dir.join("src/report.rs")).expect("remove");
    fs::write(
        dir.join("src/report.rt"),
        "fn line(label: str, cents: int) -> str {\n    \"{label}: ${cents / 100}.{cents % 100:02}\"\n}\n",
    )
    .expect("rt module");
    let (ok, stdout, stderr) = rt(&dir, &["run"]);
    assert!(ok, "mixed Rust + RT project should build: {stderr}");
    assert_eq!(stdout.trim(), "cart: $22.54");
}

/// `rt doctor` passes on a healthy project and fails, with a fix, on a broken one.
#[test]
fn doctor_reports_problems_with_fixes() {
    let (ok, stdout, _) = rt(&example("tour"), &["doctor"]);
    assert!(ok, "doctor should pass on examples/tour:\n{stdout}");

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("rt-doctor");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).expect("mkdir");
    fs::write(
        dir.join("rt.toml"),
        "[package]\nname = \"sick\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n",
    )
    .expect("manifest");
    fs::write(
        dir.join("src/main.rt"),
        "async fn main() {\n    print(\"hi\")\n}\n",
    )
    .expect("src");
    let (ok, stdout, _) = rt(&dir, &["doctor"]);
    assert!(!ok, "doctor should fail when tokio is missing");
    assert!(
        stdout.contains("fix: rt add tokio --features full"),
        "{stdout}"
    );
}

/// An RT library in another folder, used by `path`: built from its RT files, and
/// its structs, defaults, enums and functions work as if they were local.
#[test]
fn rt_library_outside_the_project_is_used_by_path() {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join("rt-packages");
    let _ = fs::remove_dir_all(&base);
    let (lib, app) = (base.join("mylog"), base.join("app"));
    fs::create_dir_all(lib.join("src")).expect("mkdir");
    fs::create_dir_all(app.join("src")).expect("mkdir");
    let manifest = |name: &str, deps: &str| {
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n{deps}"
        )
    };
    fs::write(lib.join("rt.toml"), manifest("mylog", "")).expect("lib manifest");
    fs::write(
        lib.join("src/lib.rt"),
        "enum Level {\n    Info\n    Warn\n}\n\nstruct Logger {\n    name: str\n    level: Level = Info\n    max: int = 3\n\n    fn log(self, msg: str) -> str {\n        \"[{self.name}] {msg}\"\n    }\n}\n\nstruct Pair(int, int)\n",
    )
    .expect("lib source");
    fs::write(
        app.join("rt.toml"),
        manifest("app", "mylog = { path = \"../mylog\" }\n"),
    )
    .expect("app manifest");
    fs::write(
        app.join("src/main.rt"),
        "use mylog.{Logger, Level}\n\nfn main() {\n    let l = Logger(\"app\")\n    print(l.log(\"up\"), l.level, l.max)\n    let w = Logger(name: \"w\", level: Warn)\n    print(w.level, mylog.Pair(1, 2).1)\n}\n",
    )
    .expect("app source");

    let (ok, stdout, stderr) = rt(&app, &["run"]);
    assert!(ok, "app using an RT library should build: {stderr}");
    assert_eq!(stdout.trim(), "[app] up Info 3\nWarn 2");
}
