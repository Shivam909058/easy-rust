//! Turns an RT project (`rt.toml` + `.rt` files) into a plain cargo project in
//! the hidden `.rt/` directory. The mirror keeps relative paths, so a workspace
//! of RT services becomes the same workspace of Rust crates.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::ast::ItemKind;
use crate::codegen::{self, FileCtx};
use crate::parser;
use crate::symbols::{DepCrate, Layout, Loc, Symbols};

pub const MANIFEST: &str = "rt.toml";
pub const LOCKFILE: &str = "rt.lock";
pub const OUT_DIR: &str = ".rt";
/// Appended to a root manifest so cargo never adopts it into a parent workspace.
pub const WORKSPACE_MARKER: &str =
    "\n# added by rt: this project is its own cargo workspace\n[workspace]\n";

pub struct Project {
    pub root: PathBuf,
    pub packages: Vec<Package>,
    /// Every manifest directory (relative to root), packages and virtual workspace roots.
    pub manifests: Vec<PathBuf>,
}

pub struct Package {
    /// Relative to the project root ("" for a single-package project).
    pub dir: PathBuf,
    pub name: String,
    pub deps: HashSet<String>,
}

/// Generated file (relative to `.rt/`) → (RT file relative to root, .rs line → .rt line).
pub type SourceMap = HashMap<String, (String, Vec<u32>)>;

pub fn out_dir(root: &Path) -> PathBuf {
    root.join(OUT_DIR)
}

/// The project root: the outermost `rt.toml` with `[workspace]` above `start`,
/// otherwise the nearest `rt.toml`.
pub fn find_root(start: &Path) -> Result<PathBuf> {
    let mut nearest = None;
    let mut workspace = None;
    for dir in start.ancestors() {
        let m = dir.join(MANIFEST);
        if !m.is_file() {
            continue;
        }
        nearest.get_or_insert_with(|| dir.to_path_buf());
        let text = fs::read_to_string(&m).with_context(|| format!("reading {}", m.display()))?;
        if text.lines().any(|l| l.trim() == "[workspace]") {
            workspace = Some(dir.to_path_buf());
        }
    }
    workspace.or(nearest).with_context(|| {
        format!(
            "no {MANIFEST} found in {} or any parent; create a project with `rt new <name>`",
            start.display()
        )
    })
}

#[derive(Default)]
struct DepEntry {
    /// The key as written (`tower-http`).
    key: String,
    /// `package = "..."` when renamed.
    package: Option<String>,
    path: Option<String>,
    /// `workspace = true`
    inherited: bool,
}

#[derive(Default)]
struct ManifestInfo {
    name: Option<String>,
    /// Dependency names as code uses them (`-` → `_`).
    deps: HashSet<String>,
    entries: Vec<DepEntry>,
    /// `[workspace.dependencies]`
    ws_entries: Vec<DepEntry>,
}

fn unquote(s: &str) -> String {
    s.trim().trim_matches(|c| c == '"' || c == '\'').to_string()
}

fn set_dep_key(e: &mut DepEntry, k: &str, v: &str) {
    match k {
        "path" => e.path = Some(unquote(v)),
        "package" => e.package = Some(unquote(v)),
        "workspace" => e.inherited = v.trim() == "true",
        _ => {}
    }
}

/// Just enough TOML to find the package name and its dependencies.
fn read_manifest(text: &str) -> ManifestInfo {
    let mut info = ManifestInfo::default();
    let mut section = String::new();
    // inside `[dependencies.foo]`: (a workspace table?, index of its entry)
    let mut table: Option<(bool, usize)> = None;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            section = l.trim_matches(|c| c == '[' || c == ']').trim().to_string();
            table = section.rsplit_once("dependencies.").map(|(head, dep)| {
                let ws = head.starts_with("workspace");
                let list = if ws {
                    &mut info.ws_entries
                } else {
                    &mut info.entries
                };
                list.push(DepEntry {
                    key: unquote(dep),
                    ..DepEntry::default()
                });
                (ws, list.len() - 1)
            });
            continue;
        }
        let Some((k, v)) = l.split_once('=') else {
            continue;
        };
        let k = unquote(k);
        if let Some((ws, i)) = table {
            let e = if ws {
                &mut info.ws_entries[i]
            } else {
                &mut info.entries[i]
            };
            set_dep_key(e, &k, v);
        } else if section == "package" && k == "name" {
            info.name = Some(unquote(v));
        } else if section.ends_with("dependencies") {
            let mut e = DepEntry {
                key: k,
                ..DepEntry::default()
            };
            if let Some(inner) = v
                .trim()
                .strip_prefix('{')
                .and_then(|v| v.trim_end().strip_suffix('}'))
            {
                for kv in inner.split(',') {
                    if let Some((k2, v2)) = kv.split_once('=') {
                        set_dep_key(&mut e, &unquote(k2), v2);
                    }
                }
            }
            if section.starts_with("workspace") {
                info.ws_entries.push(e);
            } else {
                info.entries.push(e);
            }
        }
    }
    info.deps = info
        .entries
        .iter()
        .map(|e| e.key.replace('-', "_"))
        .collect();
    info
}

/// A package's dependencies: those given by `path` (name, directory), and the
/// others (name, package name), following `workspace = true`.
type Deps = (Vec<(String, PathBuf)>, Vec<(String, String)>);

fn dependencies(pkg_dir: &Path) -> Result<Deps> {
    let m = pkg_dir.join(MANIFEST);
    let info =
        read_manifest(&fs::read_to_string(&m).with_context(|| format!("reading {}", m.display()))?);
    let ws = match find_root(pkg_dir) {
        Ok(root) if info.entries.iter().any(|e| e.inherited) => {
            let text = fs::read_to_string(root.join(MANIFEST)).unwrap_or_default();
            Some((read_manifest(&text), root))
        }
        _ => None,
    };
    let (mut paths, mut others) = (Vec::new(), Vec::new());
    for e in &info.entries {
        let (src, base) = match &ws {
            Some((w, root)) if e.inherited => match w.ws_entries.iter().find(|x| x.key == e.key) {
                Some(x) => (x, root.as_path()),
                None => continue,
            },
            _ => (e, pkg_dir),
        };
        let name = e.key.replace('-', "_");
        match &src.path {
            Some(p) => paths.push((name, base.join(p))),
            None => others.push((name, src.package.clone().unwrap_or_else(|| src.key.clone()))),
        }
    }
    Ok((paths, others))
}

/// The RT libraries a package uses (by path, or published with `rt-src/`), and
/// the RT libraries those use by path, parsed for their names.
fn dep_crates(direct: Vec<(String, PathBuf)>) -> Result<Vec<DepCrate>> {
    let mut todo: VecDeque<(String, PathBuf)> = direct.into();
    let mut seen = HashSet::new();
    let mut out: Vec<DepCrate> = Vec::new();
    while let Some((name, dir)) = todo.pop_front() {
        if !seen.insert(canonical(&dir)) || out.iter().any(|d| d.name == name) {
            continue;
        }
        let mut ids = 0;
        let mut files = Vec::new();
        for f in source_files(&dir)? {
            let rel = slash(&f);
            let module = match module_path(&rel) {
                _ if rel == "src/lib.rt" => Vec::new(),
                Some(m) if rel.ends_with(".rt") => m,
                _ => continue,
            };
            // a file that doesn't parse is reported when its own package is built
            let Ok(src) = fs::read_to_string(dir.join(&f)) else {
                continue;
            };
            if let Ok(ast) = parser::parse_file(&src, &mut ids) {
                files.push((module, ast));
            }
        }
        let (paths, _) = dependencies(&dir)?;
        todo.extend(
            paths
                .into_iter()
                .filter(|(_, d)| d.join(MANIFEST).is_file()),
        );
        out.push(DepCrate { name, files });
    }
    Ok(out)
}

fn cargo_home() -> Option<PathBuf> {
    env::var_os("CARGO_HOME").map(PathBuf::from).or_else(|| {
        env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .map(|h| PathBuf::from(h).join(".cargo"))
    })
}

/// Published RT libraries ship their RT files in `rt-src/`. Finds them among
/// `wanted` (name in code, package) in cargo's download cache, at the versions in
/// `lock`. `true`: some crate is not downloaded yet.
fn registry_rt_libs(
    lock: &Path,
    wanted: &[(String, String)],
    home: Option<&Path>,
) -> (Vec<(String, PathBuf)>, bool) {
    if wanted.is_empty() {
        return (Vec::new(), false);
    }
    // (name, version, source) of every locked package
    let mut locked: Vec<[String; 3]> = Vec::new();
    for line in fs::read_to_string(lock).unwrap_or_default().lines() {
        if line.trim() == "[[package]]" {
            locked.push(Default::default());
        } else if let (Some(p), Some((k, v))) = (locked.last_mut(), line.split_once(" = ")) {
            let i = match k.trim() {
                "name" => 0,
                "version" => 1,
                "source" => 2,
                _ => continue,
            };
            p[i] = unquote(v);
        }
    }
    let caches: Vec<PathBuf> = home
        .map(|h| h.join("registry").join("src"))
        .and_then(|d| fs::read_dir(d).ok())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    let (mut found, mut missing) = (Vec::new(), false);
    for (name, package) in wanted {
        let entries: Vec<&[String; 3]> = locked.iter().filter(|p| &p[0] == package).collect();
        missing |= entries.is_empty();
        for p in entries {
            if !(p[2].starts_with("registry+") || p[2].starts_with("sparse+")) {
                continue;
            }
            match caches
                .iter()
                .map(|c| c.join(format!("{}-{}", p[0], p[1])))
                .find(|d| d.is_dir())
            {
                None => missing = true,
                Some(d) if d.join("rt-src").join(MANIFEST).is_file() => {
                    found.push((name.clone(), d.join("rt-src")));
                }
                Some(_) => {}
            }
        }
    }
    (found, missing)
}

fn canonical(p: &Path) -> PathBuf {
    fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

/// Rewrites `path = "..."` values that point outside the project: the generated
/// manifest sits in `.rt/`, so they become absolute (through `fix`).
fn rewrite_outside_paths(
    text: &str,
    dir: &Path,
    root: &Path,
    mut fix: impl FnMut(&str, &Path) -> Result<PathBuf>,
) -> Result<String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("path") {
        let key_start = rest[..i]
            .chars()
            .last()
            .is_none_or(|c| c.is_whitespace() || c == '{' || c == ',');
        let value = rest[i + 4..]
            .trim_start()
            .strip_prefix('=')
            .map(str::trim_start)
            .and_then(|v| v.strip_prefix('"'))
            .and_then(|v| v.find('"').map(|end| (v, end)));
        let Some((v, end)) = value.filter(|_| key_start) else {
            out.push_str(&rest[..i + 4]);
            rest = &rest[i + 4..];
            continue;
        };
        out.push_str(&rest[..rest.len() - v.len()]);
        let written = &v[..end];
        let target = canonical(&dir.join(written));
        if target.starts_with(root) {
            out.push_str(written);
        } else {
            out.push_str(&slash(&fix(written, &target)?));
        }
        rest = &v[end..];
    }
    out.push_str(rest);
    Ok(out)
}

fn skip_dir(name: &str) -> bool {
    name.starts_with('.') || name == "target" || name == "node_modules"
}

pub fn load(root: &Path) -> Result<Project> {
    let mut packages = Vec::new();
    let mut manifests = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let m = dir.join(MANIFEST);
        if m.is_file() {
            let rel = dir
                .strip_prefix(root)
                .unwrap_or(Path::new(""))
                .to_path_buf();
            let text =
                fs::read_to_string(&m).with_context(|| format!("reading {}", m.display()))?;
            let info = read_manifest(&text);
            manifests.push(rel.clone());
            if let Some(name) = info.name {
                packages.push(Package {
                    dir: rel,
                    name,
                    deps: info.deps,
                });
            }
        }
        for entry in fs::read_dir(&dir).with_context(|| format!("listing {}", dir.display()))? {
            let entry = entry?;
            if entry.file_type()?.is_dir() && !skip_dir(&entry.file_name().to_string_lossy()) {
                stack.push(entry.path());
            }
        }
    }
    if manifests.is_empty() {
        bail!("no {MANIFEST} in {}", root.display());
    }
    Ok(Project {
        root: root.to_path_buf(),
        packages,
        manifests,
    })
}

impl Project {
    /// The package whose directory contains `cwd` (the innermost one).
    pub fn package_for(&self, cwd: &Path) -> Option<&Package> {
        let rel = cwd.strip_prefix(&self.root).ok()?;
        self.packages
            .iter()
            .filter(|p| rel.starts_with(&p.dir))
            .max_by_key(|p| p.dir.components().count())
    }

    pub fn is_workspace(&self) -> bool {
        self.manifests.len() > 1 || self.packages.is_empty()
    }
}

/// Where cargo looks for code; `.rt` and `.rs` files are collected only here.
const SOURCE_DIRS: [&str; 4] = ["src", "tests", "examples", "benches"];

/// Source files of a package (relative to the package dir): `.rt` files and
/// plain Rust `.rs` files, which may be mixed freely.
fn source_files(pkg_dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut stack: Vec<PathBuf> = SOURCE_DIRS
        .iter()
        .map(|d| pkg_dir.join(d))
        .filter(|d| d.is_dir())
        .collect();
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).with_context(|| format!("listing {}", dir.display()))? {
            let entry = entry?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if entry.file_type()?.is_dir() {
                if !skip_dir(&name) && !path.join(MANIFEST).is_file() {
                    stack.push(path);
                }
            } else if name.ends_with(".rt") || name.ends_with(".rs") {
                out.push(path.strip_prefix(pkg_dir).unwrap_or(&path).to_path_buf());
            }
        }
    }
    for f in ["build.rt", "build.rs"] {
        if pkg_dir.join(f).is_file() {
            out.push(PathBuf::from(f));
        }
    }
    out.sort();
    Ok(out)
}

fn slash(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// Writes only when the content changed, so cargo's incremental cache stays warm.
fn write_if_changed(path: &Path, content: &[u8]) -> Result<()> {
    if fs::read(path).ok().as_deref() == Some(content) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    fs::write(path, content).with_context(|| format!("writing {}", path.display()))
}

/// An error found before cargo runs, already located in an RT file.
pub struct SyntaxError {
    pub file: String,
    pub line: u32,
    pub col: u32,
    pub msg: String,
}

pub enum Transpiled {
    Ok(SourceMap),
    SyntaxErrors(Vec<SyntaxError>),
}

fn stem(rel: &str) -> &str {
    rel.strip_suffix(".rt")
        .or_else(|| rel.strip_suffix(".rs"))
        .unwrap_or(rel)
}

/// Crate roots are the files cargo compiles on their own; everything else under
/// `src/` is a module of the library (or of `main` when there is no library).
fn is_crate_root(rel: &str) -> bool {
    let s = stem(rel);
    let one_level = |dir: &str| s.strip_prefix(dir).is_some_and(|rest| !rest.contains('/'));
    matches!(s, "src/main" | "src/lib" | "build")
        || one_level("src/bin/")
        || (s.starts_with("src/bin/") && s.ends_with("/main") && s.matches('/').count() == 3)
        || one_level("tests/")
        || one_level("examples/")
        || one_level("benches/")
}

/// Module path of a non-root file under `src/`: `src/models/user.rt` → `[models, user]`.
fn module_path(rel: &str) -> Option<Vec<String>> {
    let s = stem(rel).strip_prefix("src/")?;
    if is_crate_root(rel) || s.starts_with("bin/") {
        return None;
    }
    let mut segs: Vec<String> = s.split('/').map(str::to_string).collect();
    if segs.len() > 1 && segs.last().is_some_and(|l| l == "mod") {
        segs.pop(); // Rust's `x/mod.rs`
    }
    Some(segs)
}

/// One `transpile`: the project, plus RT packages outside it used by `path`.
struct Run {
    strict: bool,
    top: PathBuf,
    /// The top project's generated lock file: versions of every crate in the build.
    lock: PathBuf,
    /// Projects already transpiled in this run.
    done: HashSet<PathBuf>,
    map: SourceMap,
    errors: Vec<SyntaxError>,
    /// A dependency is not downloaded yet, so its RT names may be missing.
    needs_fetch: bool,
}

/// `strict`: fail when a package needs `anyhow` but doesn't depend on it
/// (`rt add` runs non-strict, so it can add it).
pub fn transpile(proj: &Project, strict: bool) -> Result<Transpiled> {
    let mut fetched = false;
    loop {
        let mut run = Run {
            strict,
            top: proj.root.clone(),
            lock: out_dir(&proj.root).join("Cargo.lock"),
            done: HashSet::from([canonical(&proj.root)]),
            map: SourceMap::new(),
            errors: Vec::new(),
            needs_fetch: false,
        };
        run.project(proj)?;
        if !run.errors.is_empty() {
            return Ok(Transpiled::SyntaxErrors(run.errors));
        }
        if run.needs_fetch && !fetched {
            // first build or a new dependency: download the crates, then read the
            // RT names that published RT libraries carry
            fetched = true;
            let ok = Command::new("cargo")
                .arg("fetch")
                .arg("--manifest-path")
                .arg(out_dir(&proj.root).join("Cargo.toml"))
                .status()
                .is_ok_and(|s| s.success());
            if ok {
                continue;
            }
        }
        return Ok(Transpiled::Ok(run.map));
    }
}

impl Run {
    /// A path dependency outside the project. An RT package there is transpiled
    /// into its own `.rt/`, which is what cargo gets.
    fn external(&mut self, target: &Path) -> Result<PathBuf> {
        if target.join(MANIFEST).is_file() {
            let root = find_root(target)?;
            if self.done.insert(canonical(&root)) {
                self.project(&load(&root)?)?;
            }
        }
        cargo_dir(target)
    }

    fn project(&mut self, proj: &Project) -> Result<()> {
        let strict = self.strict;
        let top = proj.root == self.top;
        let errors_before = self.errors.len();
        let out_root = out_dir(&proj.root);
        let root = canonical(&proj.root);
        let mut written: HashSet<PathBuf> = HashSet::new();
        let mut linked: HashSet<PathBuf> = HashSet::new();

        for rel in &proj.manifests {
            let dir = proj.root.join(rel);
            let text = fs::read_to_string(dir.join(MANIFEST))?;
            let text = rewrite_outside_paths(&text, &dir, &root, |_, t| self.external(t))?;
            let text =
                if rel.as_os_str().is_empty() && !text.lines().any(|l| l.trim() == "[workspace]") {
                    text + WORKSPACE_MARKER
                } else {
                    text
                };
            write_if_changed(&out_root.join(rel).join("Cargo.toml"), text.as_bytes())?;
            link_extras(&proj.root.join(rel), &out_root.join(rel), &mut linked)?;
        }
        let lock = proj.root.join(LOCKFILE);
        if lock.is_file() {
            write_if_changed(&out_root.join("Cargo.lock"), &fs::read(&lock)?)?;
        }

        for pkg in &proj.packages {
            let pkg_dir = proj.root.join(&pkg.dir);
            let files = source_files(&pkg_dir)?;
            let mut ids = 0u32;
            let mut parsed = Vec::new();
            let mut rust_files = Vec::new();
            for f in &files {
                let rel = slash(f);
                let rel_root = slash(&pkg.dir.join(f));
                if rel.ends_with(".rs") {
                    rust_files.push(rel);
                    continue;
                }
                let src = fs::read_to_string(pkg_dir.join(f))
                    .with_context(|| format!("reading {rel_root}"))?;
                match parser::parse_file(&src, &mut ids) {
                    Ok(ast) => parsed.push((rel, ast)),
                    Err(e) => self.errors.push(SyntaxError {
                        file: shown(&proj.root, top, rel_root),
                        line: e.line,
                        col: e.col,
                        msg: e.msg,
                    }),
                }
            }
            if self.errors.len() > errors_before {
                continue;
            }

            // the crate that owns the src/ module tree, and that tree
            let all: Vec<&str> = parsed
                .iter()
                .map(|(r, _)| r.as_str())
                .chain(rust_files.iter().map(String::as_str))
                .collect();
            let pick = |names: &[&str]| {
                names
                    .iter()
                    .find(|n| all.contains(n))
                    .map(|n| n.to_string())
            };
            let lib = pick(&["src/lib.rt", "src/lib.rs"]);
            let tree = lib
                .clone()
                .or_else(|| pick(&["src/main.rt", "src/main.rs"]))
                .unwrap_or_else(|| "src/main.rt".into());
            let mut module_files: BTreeMap<Vec<String>, String> = BTreeMap::new();
            for rel in &all {
                if let Some(m) = module_path(rel)
                    && let Some(prev) = module_files.insert(m.clone(), rel.to_string())
                {
                    bail!(
                        "both {prev} and {rel} define module `{}`: keep one of them",
                        m.join(".")
                    );
                }
            }
            let mut children: BTreeMap<Vec<String>, Vec<String>> = BTreeMap::new();
            for m in module_files.keys() {
                for depth in 0..m.len() {
                    let list = children.entry(m[..depth].to_vec()).or_default();
                    if !list.contains(&m[depth]) {
                        list.push(m[depth].clone());
                    }
                }
            }
            let top_mods: HashSet<String> = module_files.keys().map(|m| m[0].clone()).collect();
            let lib_name = pkg.name.replace('-', "_");
            let loc_of = |rel: &str| match module_path(rel) {
                Some(path) => Loc {
                    krate: tree.clone(),
                    path,
                },
                None if rel == tree => Loc {
                    krate: tree.clone(),
                    path: Vec::new(),
                },
                None => Loc {
                    krate: rel.to_string(),
                    path: Vec::new(),
                },
            };
            let layout = Layout {
                tree: tree.clone(),
                has_lib: lib.is_some(),
                lib_name: lib_name.clone(),
                top_mods: top_mods.clone(),
            };
            let mut located: Vec<(Loc, &crate::ast::File)> =
                parsed.iter().map(|(r, a)| (loc_of(r), a)).collect();
            // `mod common` in tests/api.rt: tests/common.rt (or common/mod.rt) names resolve from it
            for (root, ast) in parsed.iter().filter(|(r, _)| is_crate_root(r)) {
                let dir = root.rsplit_once('/').map_or("", |(d, _)| d);
                for item in &ast.items {
                    let ItemKind::Mod { name, items: None } = &item.kind else {
                        continue;
                    };
                    let paths = [format!("{dir}/{name}.rt"), format!("{dir}/{name}/mod.rt")];
                    if let Some((_, f)) = parsed.iter().find(|(r, _)| paths.contains(r)) {
                        let krate = loc_of(root).krate;
                        located.push((
                            Loc {
                                krate,
                                path: vec![name.clone()],
                            },
                            f,
                        ));
                    }
                }
            }
            let (paths, others) = dependencies(&pkg_dir)?;
            let mut libs: Vec<(String, PathBuf)> = paths
                .into_iter()
                .filter(|(_, d)| d.join(MANIFEST).is_file())
                .collect();
            let (published, missing) =
                registry_rt_libs(&self.lock, &others, cargo_home().as_deref());
            self.needs_fetch |= missing;
            libs.extend(published);
            let syms = Symbols::collect(&located, layout, &dep_crates(libs)?);

            let no_mods = HashSet::new();
            let mut uses_anyhow = false;
            for (rel, ast) in &parsed {
                let loc = loc_of(rel);
                let in_tree = loc.krate == tree;
                let (mods, prefix) = if in_tree {
                    (&top_mods, "crate".to_string())
                } else if lib.is_some() {
                    (&top_mods, lib_name.clone())
                } else {
                    (&no_mods, "crate".to_string())
                };
                // with a Rust crate root there is no shared helper module: each RT file carries its own
                let own_prelude = in_tree && tree.ends_with(".rs") && !loc.path.is_empty();
                let prelude = if own_prelude {
                    format!("crate::{}::__rt", loc.path.join("::"))
                } else {
                    "crate::__rt".to_string()
                };
                let submodules = if in_tree {
                    children.get(&loc.path).cloned().unwrap_or_default()
                } else {
                    Vec::new()
                };
                let ctx = FileCtx {
                    syms: &syms,
                    crate_mods: mods,
                    crate_prefix: prefix,
                    deps: &pkg.deps,
                    is_root: is_crate_root(rel),
                    submodules,
                    loc,
                    prelude,
                    own_prelude,
                };
                let out = codegen::generate(ast, &ctx);
                uses_anyhow |= out.uses_anyhow;
                let rel_root = slash(&pkg.dir.join(rel));
                for (line, msg) in out.errors {
                    self.errors.push(SyntaxError {
                        file: shown(&proj.root, top, rel_root.clone()),
                        line,
                        col: 1,
                        msg,
                    });
                }
                let gen_rel = pkg.dir.join(format!("{}.rs", stem(rel)));
                let dest = out_root.join(&gen_rel);
                write_if_changed(&dest, out.code.as_bytes())?;
                written.insert(dest);
                // cargo names files of a package outside the project by their full path
                let key = if top {
                    slash(&gen_rel)
                } else {
                    slash(&out_root.join(&gen_rel))
                };
                self.map
                    .insert(key, (shown(&proj.root, top, rel_root), out.line_map));
            }
            // Rust files are used as they are (they declare their own `mod`s)
            for rel in &rust_files {
                let dest = out_root.join(&pkg.dir).join(rel);
                write_if_changed(&dest, &fs::read(pkg_dir.join(rel))?)?;
                written.insert(dest);
            }
            // folders without a file of their own (src/models/ but no models.rt)
            for (parent, kids) in &children {
                if parent.is_empty() || module_files.contains_key(parent) {
                    continue;
                }
                let code: String = kids.iter().map(|k| format!("pub mod {k};\n")).collect();
                let dest = out_root
                    .join(&pkg.dir)
                    .join(format!("src/{}.rs", parent.join("/")));
                write_if_changed(&dest, code.as_bytes())?;
                written.insert(dest);
            }
            if strict && uses_anyhow && !pkg.deps.contains("anyhow") {
                bail!(
                    "package `{}` uses RT error types (`-> T!`, `-> !`, tests) which need the anyhow crate.\n       run: rt add anyhow",
                    pkg.name
                );
            }
            copy_assets(&pkg_dir.join("src"), &out_root.join(&pkg.dir).join("src"))?;
        }
        if self.errors.len() == errors_before {
            remove_stale(&out_root, &written, &linked)?;
        }
        Ok(())
    }
}

/// Where cargo finds a path dependency: the generated crate of an RT package.
fn cargo_dir(target: &Path) -> Result<PathBuf> {
    if !target.join(MANIFEST).is_file() {
        return Ok(target.to_path_buf());
    }
    let root = find_root(target)?;
    let sub = target.strip_prefix(&root).unwrap_or(Path::new(""));
    Ok(out_dir(&root).join(sub))
}

/// `(path in the generated manifest, path as written)` for each dependency of
/// the package in `rel` that lives outside the project.
pub fn outside_paths(root: &Path, rel: &Path) -> Result<Vec<(String, String)>> {
    let dir = root.join(rel);
    let text = fs::read_to_string(dir.join(MANIFEST))?;
    let mut pairs = Vec::new();
    rewrite_outside_paths(&text, &dir, &canonical(root), |written, target| {
        let generated = cargo_dir(target)?;
        pairs.push((slash(&generated), written.to_string()));
        Ok(generated)
    })?;
    Ok(pairs)
}

/// How an RT file is named in messages: relative to the project being built,
/// with its full path when it belongs to a package outside it.
fn shown(root: &Path, top: bool, rel: String) -> String {
    if top { rel } else { slash(&root.join(rel)) }
}

/// Copies a package's RT files and rt.toml into its generated crate as `rt-src/`,
/// so `cargo publish` ships them: RT projects that use the crate read its names.
pub fn stage_rt_sources(proj: &Project, pkg: &Package) -> Result<()> {
    let pkg_dir = proj.root.join(&pkg.dir);
    let dest = out_dir(&proj.root).join(&pkg.dir).join("rt-src");
    if dest.is_dir() {
        fs::remove_dir_all(&dest).with_context(|| format!("clearing {}", dest.display()))?;
    }
    write_if_changed(&dest.join(MANIFEST), &fs::read(pkg_dir.join(MANIFEST))?)?;
    for f in source_files(&pkg_dir)? {
        if f.starts_with("src") && f.extension().is_some_and(|e| e == "rt") {
            write_if_changed(&dest.join(&f), &fs::read(pkg_dir.join(&f))?)?;
        }
    }
    Ok(())
}

/// Package-level things that are not source code (migrations/, .sqlx/, proto/,
/// static/, .env, plain cargo crates...) are linked into the build folder, so
/// compile-time paths (`sqlx::migrate!`, `include_str!`, build scripts) resolve.
fn link_extras(dir: &Path, dest: &Path, linked: &mut HashSet<PathBuf>) -> Result<()> {
    const NOT_EXTRAS: [&str; 6] = [
        "src",
        "tests",
        "examples",
        "benches",
        "target",
        "node_modules",
    ];
    for entry in fs::read_dir(dir).with_context(|| format!("listing {}", dir.display()))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        let hidden_ok = name.starts_with(".env") || name == ".sqlx";
        if (name.starts_with('.') && !hidden_ok)
            || NOT_EXTRAS.contains(&name.as_str())
            || matches!(name.as_str(), MANIFEST | LOCKFILE | "build.rt" | "build.rs")
            || name.ends_with(".rt")
        {
            continue;
        }
        if path.is_dir() && path.join(MANIFEST).is_file() {
            continue; // an RT package: mirrored on its own
        }
        if path.is_dir() && contains_package(&path) {
            // a folder of packages (services/, libs/): link what else it holds
            link_extras(&path, &dest.join(&name), linked)?;
            continue;
        }
        link(&path, &dest.join(&name))?;
        linked.insert(dest.join(&name));
    }
    Ok(())
}

fn contains_package(dir: &Path) -> bool {
    fs::read_dir(dir).into_iter().flatten().flatten().any(|e| {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        p.is_dir() && !skip_dir(&name) && (p.join(MANIFEST).is_file() || contains_package(&p))
    })
}

#[cfg(unix)]
fn link(src: &Path, dest: &Path) -> Result<()> {
    match fs::read_link(dest) {
        Ok(existing) if existing == src => return Ok(()),
        Ok(_) => fs::remove_file(dest)?,
        // something real is already there: never replace it
        Err(_) if fs::symlink_metadata(dest).is_ok() => return Ok(()),
        Err(_) => {}
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    std::os::unix::fs::symlink(src, dest).with_context(|| format!("linking {}", dest.display()))
}

#[cfg(not(unix))]
fn link(src: &Path, dest: &Path) -> Result<()> {
    if src.is_dir() {
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            link(&entry.path(), &dest.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        write_if_changed(dest, &fs::read(src)?)
    }
}

/// Non-source files under `src/` (templates, SQL, JSON) are copied next to the
/// generated code so `include_str!` keeps working.
fn copy_assets(src: &Path, dest: &Path) -> Result<()> {
    if !src.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if entry.file_type()?.is_dir() {
            if !skip_dir(&name) {
                copy_assets(&entry.path(), &dest.join(&name))?;
            }
        } else if !name.ends_with(".rt") && !name.ends_with(".rs") {
            write_if_changed(&dest.join(&name), &fs::read(entry.path())?)?;
        }
    }
    Ok(())
}

/// Deletes generated `.rs` files whose source is gone, and links that are no
/// longer wanted. Never follows links (they point into the user's project).
fn remove_stale(dir: &Path, keep: &HashSet<PathBuf>, linked: &HashSet<PathBuf>) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let ft = entry.file_type()?;
        if ft.is_symlink() {
            if !linked.contains(&path) {
                fs::remove_file(&path)
                    .with_context(|| format!("removing stale link {}", path.display()))?;
            }
        } else if ft.is_dir() {
            if name != "target" {
                remove_stale(&path, keep, linked)?;
            }
        } else if name.ends_with(".rs") && !keep.contains(&path) {
            fs::remove_file(&path).with_context(|| format!("removing stale {}", path.display()))?;
        }
    }
    Ok(())
}

/// After cargo runs, keep `rt.lock` in sync with the generated `Cargo.lock`.
pub fn sync_lock_back(root: &Path) -> Result<()> {
    let generated = out_dir(root).join("Cargo.lock");
    if generated.is_file() {
        write_if_changed(&root.join(LOCKFILE), &fs::read(&generated)?)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_reading_finds_name_and_deps() {
        let info = read_manifest(
            "[package]\nname = \"users-api\"\n\n[dependencies]\nserde-json = \"1\"\ntokio = { version = \"1\" }\n\n[dependencies.axum]\nversion = \"0.8\"\n",
        );
        assert_eq!(info.name.as_deref(), Some("users-api"));
        assert!(
            info.deps.contains("serde_json")
                && info.deps.contains("tokio")
                && info.deps.contains("axum")
        );
    }

    #[test]
    fn dependencies_by_path_rename_and_workspace() {
        let info = read_manifest(
            "[dependencies]\nlog-kit = { path = \"../log-kit\", version = \"0.2\" }\nfast = { package = \"fast-json\", version = \"1\" }\nshared = { workspace = true }\n\n[workspace.dependencies]\nshared = { path = \"libs/shared\" }\n",
        );
        let e = &info.entries;
        assert_eq!(e[0].path.as_deref(), Some("../log-kit"));
        assert_eq!(e[1].package.as_deref(), Some("fast-json"));
        assert!(e[2].inherited);
        assert_eq!(info.ws_entries[0].path.as_deref(), Some("libs/shared"));
        assert!(info.deps.contains("log_kit") && !info.deps.contains("libs"));
    }

    #[test]
    fn paths_outside_the_project_become_absolute() {
        let root = canonical(Path::new(env!("CARGO_MANIFEST_DIR")));
        let text = "[lib]\npath = \"src/main.rs\"\n[dependencies]\nx = { path = \"..\", version = \"1\" }\n";
        let out =
            rewrite_outside_paths(text, &root, &root, |_, t| Ok(t.join("OUT"))).expect("rewrite");
        assert!(out.contains("path = \"src/main.rs\""), "{out}");
        let parent = slash(&root.parent().expect("parent").join("OUT"));
        assert!(
            out.contains(&format!("x = {{ path = \"{parent}\", version")),
            "{out}"
        );
    }

    #[test]
    fn published_rt_libraries_are_found_in_the_download_cache() {
        let home = env::temp_dir().join(format!("rt-fake-cargo-home-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        let cache = home.join("registry/src/index.example-1");
        fs::create_dir_all(cache.join("mylog-0.2.0/rt-src")).expect("mkdir");
        fs::write(
            cache.join("mylog-0.2.0/rt-src/rt.toml"),
            "[package]\nname = \"mylog\"\n",
        )
        .expect("rt.toml");
        fs::create_dir_all(cache.join("serde-1.0.0")).expect("mkdir");
        let lock = home.join("Cargo.lock");
        let entry = |n: &str, v: &str| {
            format!(
                "[[package]]\nname = \"{n}\"\nversion = \"{v}\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n"
            )
        };
        fs::write(&lock, entry("mylog", "0.2.0") + &entry("serde", "1.0.0")).expect("lock");
        let wanted = |n: &str| (n.replace('-', "_"), n.to_string());
        let (found, missing) =
            registry_rt_libs(&lock, &[wanted("mylog"), wanted("serde")], Some(&home));
        assert!(!missing);
        assert_eq!(
            found,
            vec![("mylog".to_string(), cache.join("mylog-0.2.0/rt-src"))]
        );
        let (_, missing) = registry_rt_libs(&lock, &[wanted("not-downloaded")], Some(&home));
        assert!(
            missing,
            "a dependency missing from the lock file needs a download"
        );
    }

    #[test]
    fn crate_roots() {
        assert!(
            is_crate_root("src/main.rt")
                && is_crate_root("src/bin/tool.rt")
                && is_crate_root("tests/api.rt")
        );
        assert!(!is_crate_root("src/models/user.rt"));
    }
}
