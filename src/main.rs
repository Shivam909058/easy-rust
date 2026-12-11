//! `rt`: write Rust with an easy syntax. RT files are translated to Rust in a
//! hidden `.rt/` cargo project; cargo does the real building.

mod analyze;
mod ast;
mod codegen;
mod diag;
mod doctor;
mod lexer;
mod parser;
mod project;
mod symbols;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use anyhow::{Context, Result, bail};

use project::{MANIFEST, Project, SourceMap, Transpiled};

const HELP: &str = "rt - write Rust the easy way

USAGE:
    rt <command> [options]

COMMANDS:
    new <name> [--lib | --web]     Create a project (--web: JSON API with axum)
    init                           Turn the cargo project in this folder into an RT project
    run [-- args...]               Build and run the program
    build                          Compile (add --release for an optimized build)
    check                          Type-check without producing a binary
    test [filter]                  Run `test \"...\" { }` blocks
    add <crate> [options]          Add a dependency, e.g. rt add serde --features derive
    remove <crate>                 Remove a dependency
    emit <file.rt>                 Print the Rust code generated for a file
    publish [--dry-run]            Publish a library to crates.io (Rust and RT users can use it)
    doctor                         Check the setup and the project, and say how to fix problems
    clean                          Delete the hidden .rt/ build folder

OPTIONS:
    --release                      Optimized build (build, run, test)
    -p, --package <name>           Pick a package in a workspace
    --bin <name>                   Pick which program `rt run` starts
";

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

#[derive(Default)]
struct Opts {
    release: bool,
    package: Option<String>,
    bin: Option<String>,
    flags: Vec<String>,
    positional: Vec<String>,
    passthrough: Vec<String>,
}

fn parse_opts(args: &[String]) -> Opts {
    let mut o = Opts::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--release" | "-r" => o.release = true,
            "-p" | "--package" => o.package = it.next().cloned(),
            "--bin" => o.bin = it.next().cloned(),
            "--" => {
                o.passthrough = it.cloned().collect();
                break;
            }
            // cargo flags that take a value travel with it: --features x, --target t, -j 4
            f @ ("--features" | "-F" | "--target" | "--jobs" | "-j" | "--profile"
            | "--registry" | "--index" | "--token" | "--test" | "--example" | "--bench"
            | "--exclude" | "--color") => {
                o.flags.push(f.to_string());
                o.flags.extend(it.next().cloned());
            }
            f if f.starts_with('-') => o.flags.push(f.to_string()),
            _ => o.positional.push(a.clone()),
        }
    }
    o
}

fn exit(code: i32) -> ExitCode {
    ExitCode::from(u8::try_from(code).unwrap_or(1))
}

fn run(args: Vec<String>) -> Result<ExitCode> {
    let Some((cmd, rest)) = args.split_first() else {
        print!("{HELP}");
        return Ok(ExitCode::SUCCESS);
    };
    match cmd.as_str() {
        "new" => cmd_new(&parse_opts(rest)),
        "init" => cmd_init(),
        "doctor" => doctor::run(),
        "build" | "check" | "run" | "test" => {
            let opts = parse_opts(rest);
            let ws = Workspace::open()?;
            let Some(map) = ws.transpile()? else {
                return Ok(ExitCode::FAILURE);
            };
            match cmd.as_str() {
                "run" => ws.run(&opts, &map),
                "test" => ws.test(&opts, &map),
                _ => ws.build(cmd, &opts, &map),
            }
        }
        "add" | "remove" => cmd_add(cmd, rest),
        "publish" => {
            let ws = Workspace::open()?;
            if ws.transpile()?.is_none() {
                return Ok(ExitCode::FAILURE);
            }
            ws.publish(&parse_opts(rest))
        }
        "emit" => cmd_emit(rest),
        "clean" => {
            let ws = Workspace::open()?;
            let dir = project::out_dir(ws.root());
            if dir.is_dir() {
                fs::remove_dir_all(&dir).with_context(|| format!("removing {}", dir.display()))?;
            }
            println!("removed {}", dir.display());
            Ok(ExitCode::SUCCESS)
        }
        "version" | "--version" | "-V" => {
            println!("rt {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        "help" | "--help" | "-h" => {
            print!("{HELP}");
            Ok(ExitCode::SUCCESS)
        }
        other => bail!("unknown command `{other}` (see `rt help`)"),
    }
}

struct Workspace {
    proj: Project,
    cwd: PathBuf,
}

impl Workspace {
    fn open() -> Result<Self> {
        let cwd = env::current_dir()?;
        let root = project::find_root(&cwd)?;
        Ok(Self {
            proj: project::load(&root)?,
            cwd,
        })
    }

    fn root(&self) -> &Path {
        &self.proj.root
    }

    /// RT → Rust. `None` means syntax errors were printed.
    fn transpile(&self) -> Result<Option<SourceMap>> {
        self.transpile_with(true)
    }

    fn transpile_with(&self, strict: bool) -> Result<Option<SourceMap>> {
        match project::transpile(&self.proj, strict)? {
            Transpiled::Ok(map) => Ok(Some(map)),
            Transpiled::SyntaxErrors(errs) => {
                diag::print_syntax_errors(&errs, self.root());
                eprintln!("error: could not compile: {} syntax error(s)", errs.len());
                Ok(None)
            }
        }
    }

    fn cargo_args(&self, sub: &str, opts: &Opts) -> Vec<String> {
        let manifest = project::out_dir(self.root()).join("Cargo.toml");
        let mut a = vec![
            sub.to_string(),
            "--manifest-path".into(),
            manifest.display().to_string(),
        ];
        if opts.release {
            a.push("--release".into());
        }
        let pkg = opts.package.clone().or_else(|| {
            if self.proj.is_workspace() {
                self.proj.package_for(&self.cwd).map(|p| p.name.clone())
            } else {
                None
            }
        });
        if let Some(p) = pkg {
            a.push("-p".into());
            a.push(p);
        }
        if let Some(b) = &opts.bin {
            a.push("--bin".into());
            a.push(b.clone());
        }
        // anything else rt doesn't know goes to cargo (--features, --keep-going, --target...)
        a.extend(opts.flags.iter().cloned());
        a
    }

    fn build(&self, cmd: &str, opts: &Opts, map: &SourceMap) -> Result<ExitCode> {
        let res = diag::cargo_build(self.root(), &self.cargo_args(cmd, opts), map)?;
        project::sync_lock_back(self.root())?;
        Ok(if res.ok {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        })
    }

    fn run(&self, opts: &Opts, map: &SourceMap) -> Result<ExitCode> {
        let res = diag::cargo_build(self.root(), &self.cargo_args("build", opts), map)?;
        project::sync_lock_back(self.root())?;
        if !res.ok {
            return Ok(ExitCode::FAILURE);
        }
        let mut bins: Vec<_> = res
            .artifacts
            .iter()
            .filter(|a| a.is_bin && a.executable.is_some())
            .collect();
        if let Some(b) = &opts.bin {
            bins.retain(|a| &a.name == b);
        }
        bins.dedup_by(|a, b| a.executable == b.executable);
        let exe = match bins.as_slice() {
            [one] => one.executable.clone().context("binary path")?,
            [] => bail!("nothing to run: add `fn main()` to src/main.rt"),
            many => {
                let names: Vec<_> = many
                    .iter()
                    .map(|a| format!("{} ({})", a.name, short_pkg(&a.package)))
                    .collect();
                bail!(
                    "several programs found: {}\n       pick one with --bin <name> or -p <package>",
                    names.join(", ")
                )
            }
        };
        let mut cmd = Command::new(exe);
        cmd.args(opts.positional.iter().chain(&opts.passthrough));
        Ok(exit(diag::run_mapped(cmd, map, false)?))
    }

    /// `cargo publish` on the generated crate, which carries the RT files in
    /// `rt-src/` so RT projects that depend on it get its struct defaults, enums...
    fn publish(&self, opts: &Opts) -> Result<ExitCode> {
        let pkg = match &opts.package {
            Some(name) => self.proj.packages.iter().find(|p| &p.name == name),
            None => self.proj.package_for(&self.cwd),
        }
        .context("no package to publish here; pick one with -p <name>")?;
        project::stage_rt_sources(&self.proj, pkg)?;
        let manifest = project::out_dir(self.root())
            .join(&pkg.dir)
            .join("Cargo.toml");
        let status = Command::new("cargo")
            .arg("publish")
            .arg("--manifest-path")
            .arg(&manifest)
            .args(&opts.flags)
            .current_dir(self.root())
            .status()
            .context("could not start cargo")?;
        project::sync_lock_back(self.root())?;
        Ok(exit(status.code().unwrap_or(1)))
    }

    fn test(&self, opts: &Opts, map: &SourceMap) -> Result<ExitCode> {
        let mut build = self.cargo_args("test", opts);
        build.push("--no-run".into());
        let res = diag::cargo_build(self.root(), &build, map)?;
        project::sync_lock_back(self.root())?;
        if !res.ok {
            return Ok(ExitCode::FAILURE);
        }
        let mut cmd = Command::new("cargo");
        cmd.args(self.cargo_args("test", opts))
            .arg("-q")
            .args(&opts.positional)
            .current_dir(self.root());
        if !opts.passthrough.is_empty() {
            cmd.arg("--").args(&opts.passthrough);
        }
        Ok(exit(diag::run_mapped(cmd, map, true)?))
    }
}

/// `path+file:///x/.rt/svc#users@0.1.0` → `users`.
fn short_pkg(id: &str) -> &str {
    let tail = id.rsplit(['/', '#']).next().unwrap_or(id);
    tail.split(['@', ' ']).next().unwrap_or(tail)
}

/// `rt add` / `rt remove`: runs cargo on the generated manifest, then copies it back to rt.toml.
fn cmd_add(cmd: &str, rest: &[String]) -> Result<ExitCode> {
    if rest.is_empty() {
        bail!("usage: rt {cmd} <crate> [cargo {cmd} options]");
    }
    let ws = Workspace::open()?;
    // non-strict: `rt add anyhow` must work even though the code needs anyhow
    if ws.transpile_with(false)?.is_none() {
        return Ok(ExitCode::FAILURE);
    }
    // `-p <name>` picks the package; the rest goes to cargo
    let mut args = rest.to_vec();
    let mut named = None;
    if let Some(i) = args.iter().position(|a| a == "-p" || a == "--package") {
        named = args.get(i + 1).cloned();
        args.drain(i..(i + 2).min(args.len()));
    }
    let pkg = match &named {
        Some(n) => ws.proj.packages.iter().find(|p| &p.name == n),
        None => ws.proj.package_for(&ws.cwd),
    }
    .context("run this inside a package folder, or pick one with -p <name>")?;
    let generated = project::out_dir(ws.root())
        .join(&pkg.dir)
        .join("Cargo.toml");
    let status = Command::new("cargo")
        .arg(cmd)
        .args(&args)
        .arg("--manifest-path")
        .arg(&generated)
        .status()?;
    if !status.success() {
        return Ok(ExitCode::FAILURE);
    }
    let mut text = fs::read_to_string(&generated)?.replace(project::WORKSPACE_MARKER, "");
    // paths outside the project were made absolute for cargo: write them back as they were
    for (absolute, written) in project::outside_paths(ws.root(), &pkg.dir)? {
        text = text.replace(&format!("\"{absolute}\""), &format!("\"{written}\""));
    }
    fs::write(ws.root().join(&pkg.dir).join(MANIFEST), text)?;
    project::sync_lock_back(ws.root())?;
    Ok(ExitCode::SUCCESS)
}

/// `rt init`: an existing Rust project becomes an RT project in place. Every
/// `Cargo.toml` becomes `rt.toml`; the `.rs` files keep working unchanged, so
/// files can be converted to `.rt` one at a time.
fn cmd_init() -> Result<ExitCode> {
    let cwd = env::current_dir()?;
    if cwd.join(MANIFEST).exists() {
        let added = add_project_files(&cwd)?;
        if added.is_empty() {
            println!("This RT project already has everything rt init adds.");
        }
        for a in added {
            println!("  added {a}");
        }
        return Ok(ExitCode::SUCCESS);
    }
    if !cwd.join("Cargo.toml").is_file() {
        bail!("no Cargo.toml here. To start from scratch use `rt new <name>`");
    }
    let mut renamed = Vec::new();
    let mut stack = vec![cwd.clone()];
    while let Some(dir) = stack.pop() {
        let manifest = dir.join("Cargo.toml");
        if manifest.is_file() {
            fs::rename(&manifest, dir.join(MANIFEST))
                .with_context(|| format!("renaming {}", manifest.display()))?;
            renamed.push(
                manifest
                    .strip_prefix(&cwd)
                    .unwrap_or(&manifest)
                    .display()
                    .to_string(),
            );
        }
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            if entry.file_type()?.is_dir() && !name.starts_with('.') && name != "target" {
                stack.push(entry.path());
            }
        }
    }
    if cwd.join("Cargo.lock").is_file() {
        fs::rename(cwd.join("Cargo.lock"), cwd.join(project::LOCKFILE))?;
    }
    for a in add_project_files(&cwd)? {
        println!("  added {a}");
    }
    for r in &renamed {
        println!("  {r} -> {}", r.replace("Cargo.toml", MANIFEST));
    }
    println!(
        "\nThis is now an RT project. Your .rs files build as they are:\n\n    rt build\n\nConvert one file at a time: rename x.rs to x.rt and switch it to RT syntax\n(`rt emit x.rt` shows the Rust it becomes). The old target/ folder can be deleted."
    );
    Ok(ExitCode::SUCCESS)
}

/// Guide for AI assistants, copied into every RT project.
const AGENTS_MD: &str = include_str!("templates/AGENTS.md");
/// Claude Code reads CLAUDE.md; this imports AGENTS.md so both point at one guide.
const CLAUDE_MD: &str = "@AGENTS.md\n";

/// Adds what an RT project should have and doesn't yet: `.rt/` in .gitignore,
/// AGENTS.md and CLAUDE.md. Returns what was added.
fn add_project_files(dir: &Path) -> Result<Vec<&'static str>> {
    let mut added = Vec::new();
    let gitignore = dir.join(".gitignore");
    let ignored = fs::read_to_string(&gitignore).unwrap_or_default();
    if !ignored
        .lines()
        .any(|l| l.trim() == ".rt/" || l.trim() == ".rt")
    {
        let sep = if ignored.is_empty() || ignored.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        fs::write(&gitignore, format!("{ignored}{sep}.rt/\n"))?;
        added.push(".rt/ to .gitignore");
    }
    for (name, text, what) in [
        (
            "AGENTS.md",
            AGENTS_MD,
            "AGENTS.md (guide for AI assistants)",
        ),
        (
            "CLAUDE.md",
            CLAUDE_MD,
            "CLAUDE.md (points Claude Code at AGENTS.md)",
        ),
    ] {
        if !dir.join(name).exists() {
            fs::write(dir.join(name), text).with_context(|| format!("writing {name}"))?;
            added.push(what);
        }
    }
    Ok(added)
}

fn cmd_emit(rest: &[String]) -> Result<ExitCode> {
    let file = rest.first().context("usage: rt emit <file.rt>")?;
    let wanted = env::current_dir()?
        .join(file)
        .canonicalize()
        .with_context(|| format!("no such file: {file}"))?;
    let ws = Workspace::open()?;
    let Some(map) = ws.transpile()? else {
        return Ok(ExitCode::FAILURE);
    };
    let root = ws.root().canonicalize()?;
    for (generated, (rt, _)) in &map {
        if root.join(rt) == wanted {
            print!(
                "{}",
                fs::read_to_string(project::out_dir(ws.root()).join(generated))?
            );
            return Ok(ExitCode::SUCCESS);
        }
    }
    bail!("{file} is not part of this RT project")
}

fn cmd_new(o: &Opts) -> Result<ExitCode> {
    let name = o
        .positional
        .first()
        .context("usage: rt new <name> [--lib | --web]")?;
    let (lib, web) = (
        o.flags.iter().any(|f| f == "--lib"),
        o.flags.iter().any(|f| f == "--web"),
    );
    let dir = PathBuf::from(name);
    let package = dir
        .file_name()
        .map(|n| n.to_string_lossy().replace('-', "_"))
        .unwrap_or_default();
    if codegen::is_keyword(&package) {
        bail!("`{package}` is a Rust keyword; pick another name");
    }
    if dir.exists() {
        bail!("`{name}` already exists");
    }
    let pkg = dir
        .file_name()
        .context("invalid project name")?
        .to_string_lossy()
        .to_string();
    let mut deps = String::from("anyhow = \"1.0\"\n");
    if web {
        deps.push_str("axum = \"0.8\"\nserde = { version = \"1.0\", features = [\"derive\"] }\nserde_json = \"1.0\"\ntokio = { version = \"1.54\", features = [\"full\"] }\n");
    }
    let (file, body) = match (lib, web) {
        (true, _) => ("lib.rt", LIB_TEMPLATE),
        (_, true) => ("main.rt", WEB_TEMPLATE),
        _ => ("main.rt", MAIN_TEMPLATE),
    };
    fs::create_dir_all(dir.join("src"))?;
    fs::write(
        dir.join(MANIFEST),
        format!(
            "[package]\nname = \"{pkg}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n{deps}"
        ),
    )?;
    fs::write(dir.join("src").join(file), body)?;
    add_project_files(&dir)?;
    let next = if lib { "rt test" } else { "rt run" };
    println!("Created RT project `{pkg}`\n\n    cd {name}\n    {next}\n");
    Ok(ExitCode::SUCCESS)
}

const MAIN_TEMPLATE: &str = r#"// Run me with: rt run
fn main() {
    let name = "RT"
    print("Hello from {name}!")
}
"#;

const LIB_TEMPLATE: &str = r#"// Run the tests with: rt test
fn add(a: int, b: int) -> int {
    a + b
}

test "add works" {
    assert_eq(add(2, 3), 5)
}
"#;

const WEB_TEMPLATE: &str = r#"// A small JSON API. Run with `rt run`, then: curl localhost:3000/todos
use axum.{Router, Json}
use axum.routing.get
use axum.extract.{Path, State}
use serde.{Serialize, Deserialize}
use std.sync.{Arc, Mutex}

@derive(Serialize, Deserialize)
struct Todo {
    id: int
    title: str
    done: bool = false
}

@derive(Deserialize)
struct NewTodo {
    title: str
}

struct AppState {
    todos: Mutex<list[Todo]>
}

async fn list_todos(State(state): State<Arc<AppState>>) -> Json<list[Todo]> {
    let todos = state.todos.lock().unwrap()
    Json(todos.clone())
}

async fn get_todo(State(state): State<Arc<AppState>>, Path(id): Path<int>) -> Json<Todo?> {
    let todos = state.todos.lock().unwrap()
    Json(todos.iter().find(|t| t.id == id).cloned())
}

async fn create_todo(State(state): State<Arc<AppState>>, Json(input): Json<NewTodo>) -> Json<Todo> {
    var todos = state.todos.lock().unwrap()
    let todo = Todo(id: todos.len() as int + 1, title: input.title)
    todos.push(todo)
    Json(todo)
}

async fn main() -> ! {
    let state = Arc.new(AppState(todos: Mutex.new([])))
    let app = Router.new()
        .route("/todos", get(list_todos).post(create_todo))
        .route("/todos/{{id}}", get(get_todo))   // {{ }} = a literal brace, axum's path syntax
        .with_state(state)
    let listener = tokio.net.TcpListener.bind("0.0.0.0:3000").await?
    print("listening on http://localhost:3000")
    axum.serve(listener, app).await?
}
"#;
