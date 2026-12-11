//! What RT knows about the structs, enums and functions of a package, module by
//! module, and how a name used in one file resolves to its definition: items of
//! the same file first, then `use` imports, then glob imports, then (only when
//! unambiguous) anywhere in the package. Two modules may define the same name.

use std::collections::{HashMap, HashSet};

use crate::analyze::is_primitive;
use crate::ast::*;

/// Fields of a struct (or enum struct-variant, keyed `Enum::Variant`).
#[derive(Debug, Clone)]
pub struct StructInfo {
    pub fields: Vec<(String, Type, Option<Expr>)>,
    /// Defaults that are not plain literals are computed next to the type
    /// (`Type::rt_default_field()`), so they mean the same from any module or crate.
    pub own_defaults: bool,
}

/// A module: the crate it belongs to (named by its root file) and its path.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Loc {
    pub krate: String,
    pub path: Vec<String>,
}

#[derive(Debug, Clone)]
enum Import {
    Item { local: String, target: Vec<String> },
    Glob(Vec<String>),
}

#[derive(Debug, Default)]
pub struct ModSyms {
    structs: HashMap<String, StructInfo>,
    tuples: HashMap<String, Vec<Type>>,
    enums: HashMap<String, Vec<String>>,
    fns: HashMap<String, Vec<(Vec<Param>, RetType)>>,
    consts: HashMap<String, Type>,
    types: HashSet<String>,
    units: HashSet<String>,
    /// Type → its methods declared `own self` (they consume their receiver).
    own_methods: HashMap<String, HashSet<String>>,
    imports: Vec<Import>,
}

/// Package layout facts needed to resolve `use` paths.
pub struct Layout {
    /// Root file of the crate that owns `src/` modules (`src/lib.rt` or `src/main.rt`).
    pub tree: String,
    pub has_lib: bool,
    pub lib_name: String,
    pub top_mods: HashSet<String>,
}

pub struct Symbols {
    modules: HashMap<Loc, ModSyms>,
    layout: Layout,
    derives: HashMap<(Loc, String), Vec<&'static str>>,
    /// RT libraries this package depends on, by the name code uses for them.
    dep_names: HashSet<String>,
}

/// An RT library a package depends on: the name code uses for it, and its
/// modules (module path, parsed file).
pub struct DepCrate {
    pub name: String,
    pub files: Vec<(Vec<String>, File)>,
}

fn dep_krate(name: &str) -> String {
    format!("dep:{name}")
}

fn is_dep(loc: &Loc) -> bool {
    loc.krate.starts_with("dep:")
}

/// Modules where a name may be found without an import: those of the same crate
/// (another program of the package, or a library it uses, needs a `use`).
fn same_family(from: &Loc, loc: &Loc) -> bool {
    loc.krate == from.krate
}

/// One RT struct/enum for the derive computation: where, name, generics, field types, opted out.
type Shape = (Loc, String, Vec<String>, Vec<Type>, bool);

const WRAPPERS: [&str; 13] = [
    "list", "map", "set", "Vec", "HashMap", "HashSet", "BTreeMap", "BTreeSet", "VecDeque",
    "Option", "Box", "Rc", "Arc",
];
const NOT_CLONE: [&str; 12] = [
    "Mutex",
    "RwLock",
    "AtomicBool",
    "AtomicI64",
    "AtomicU64",
    "AtomicUsize",
    "Receiver",
    "JoinHandle",
    "File",
    "TcpListener",
    "TcpStream",
    "OnceLock",
];
const STD_DERIVES: [&str; 3] = ["Debug", "Clone", "PartialEq"];

pub fn is_cap(s: &str) -> bool {
    s.starts_with(|c: char| c.is_uppercase())
}

impl Symbols {
    pub fn collect(files: &[(Loc, &File)], layout: Layout, deps: &[DepCrate]) -> Symbols {
        let mut modules: HashMap<Loc, ModSyms> = HashMap::new();
        let mut shapes = Vec::new();
        let mut all = files.to_vec();
        for d in deps {
            for (path, file) in &d.files {
                let loc = Loc {
                    krate: dep_krate(&d.name),
                    path: path.clone(),
                };
                all.push((loc, file));
            }
        }
        for (loc, file) in &all {
            // folder modules without their own file still exist (`src/models/` → `models`)
            for depth in 0..loc.path.len() {
                let parent = Loc {
                    krate: loc.krate.clone(),
                    path: loc.path[..depth].to_vec(),
                };
                modules.entry(parent).or_default();
            }
            collect_items(&mut modules, loc, &file.items, &mut shapes);
        }
        let mut syms = Symbols {
            modules,
            layout,
            derives: HashMap::new(),
            dep_names: deps.iter().map(|d| d.name.clone()).collect(),
        };
        syms.compute_derives(&shapes);
        syms
    }

    /// Is `name` a module directly inside `from` (a file module or an inline `mod`)?
    pub fn is_child_module(&self, from: &Loc, name: &str) -> bool {
        let mut path = from.path.clone();
        path.push(name.to_string());
        self.modules.contains_key(&Loc {
            krate: from.krate.clone(),
            path,
        })
    }

    /// The module a path of module names points to, as seen from `from`.
    pub fn resolve_module(&self, from: &Loc, segs: &[String]) -> Option<Loc> {
        let Some(first) = segs.first() else {
            return Some(from.clone());
        };
        let l = &self.layout;
        let child = |name: &str| {
            let mut p = from.path.clone();
            p.push(name.to_string());
            self.modules.contains_key(&Loc {
                krate: from.krate.clone(),
                path: p,
            })
        };
        let (krate, mut path, rest): (String, Vec<String>, &[String]) = match first.as_str() {
            "crate" => (from.krate.clone(), Vec::new(), &segs[1..]),
            "self" => (from.krate.clone(), from.path.clone(), &segs[1..]),
            "super" => {
                let mut p = from.path.clone();
                p.pop();
                (from.krate.clone(), p, &segs[1..])
            }
            s if !is_dep(from) && l.has_lib && s == l.lib_name => {
                (l.tree.clone(), Vec::new(), &segs[1..])
            }
            s if !is_dep(from) && l.top_mods.contains(s) && (from.krate == l.tree || l.has_lib) => {
                (l.tree.clone(), Vec::new(), segs)
            }
            s if child(s) => (from.krate.clone(), from.path.clone(), segs),
            // a top-level module of the same RT library
            s if is_dep(from)
                && self.modules.contains_key(&Loc {
                    krate: from.krate.clone(),
                    path: vec![s.to_string()],
                }) =>
            {
                (from.krate.clone(), Vec::new(), segs)
            }
            s if self.dep_names.contains(s) => (dep_krate(s), Vec::new(), &segs[1..]),
            _ => return None,
        };
        path.extend(rest.iter().cloned());
        let loc = Loc { krate, path };
        self.modules.contains_key(&loc).then_some(loc)
    }

    /// Where `name` is defined as seen from `from` (module + its real name),
    /// among modules for which `has` is true.
    fn find(
        &self,
        from: &Loc,
        name: &str,
        has: &dyn Fn(&ModSyms, &str) -> bool,
    ) -> Option<(Loc, String)> {
        let here = self.modules.get(from)?;
        if has(here, name) {
            return Some((from.clone(), name.to_string()));
        }
        for imp in &here.imports {
            if let Import::Item { local, target } = imp
                && local == name
            {
                let (module, item) = target.split_at(target.len() - 1);
                let loc = self.resolve_module(from, module)?;
                return has(self.modules.get(&loc)?, &item[0]).then(|| (loc, item[0].clone()));
            }
        }
        let mut external_glob = false;
        for imp in &here.imports {
            if let Import::Glob(p) = imp {
                match self.resolve_module(from, p) {
                    Some(loc) if self.modules.get(&loc).is_some_and(|m| has(m, name)) => {
                        return Some((loc, name.to_string()));
                    }
                    Some(_) => {}
                    None => external_glob = true,
                }
            }
        }
        if external_glob {
            return None;
        }
        let mut hits = self
            .modules
            .iter()
            .filter(|(loc, m)| same_family(from, loc) && has(m, name));
        match (hits.next(), hits.next()) {
            (Some((loc, _)), None) => Some((loc.clone(), name.to_string())),
            _ => None,
        }
    }

    /// Looks up an item by the path written in RT (`User`, `models.User`,
    /// `Shape.Circle`, `Type.method`), as seen from `from`.
    fn lookup<'s, T>(
        &'s self,
        from: &Loc,
        segs: &[String],
        get: impl Fn(&'s ModSyms, &str) -> Option<&'s T>,
    ) -> Option<&'s T> {
        let n = segs.len();
        if n == 0 {
            return None;
        }
        if n >= 2 && is_cap(&segs[n - 2]) {
            // `Owner.member`: an enum variant or a type's associated function
            let (loc, owner) = if n == 2 {
                self.find(from, &segs[0], &|m, x| m.types.contains(x))?
            } else {
                (
                    self.resolve_module(from, &segs[..n - 2])?,
                    segs[n - 2].clone(),
                )
            };
            return get(
                self.modules.get(&loc)?,
                &format!("{owner}::{}", segs[n - 1]),
            );
        }
        if n == 1 {
            let (loc, real) = self.find(from, &segs[0], &|m, x| has_item(m, x))?;
            return get(self.modules.get(&loc)?, &real);
        }
        let loc = self.resolve_module(from, &segs[..n - 1])?;
        get(self.modules.get(&loc)?, &segs[n - 1])
    }

    pub fn struct_info(&self, from: &Loc, segs: &[String]) -> Option<&StructInfo> {
        self.lookup(from, segs, |m, k| m.structs.get(k))
    }

    pub fn tuple_types(&self, from: &Loc, segs: &[String]) -> Option<&Vec<Type>> {
        self.lookup(from, segs, |m, k| m.tuples.get(k))
    }

    /// Signature of a function when exactly one is visible under that path.
    pub fn fn_sig(&self, from: &Loc, segs: &[String]) -> Option<&(Vec<Param>, RetType)> {
        match self
            .lookup(from, segs, |m, k| m.fns.get(k))
            .map(Vec::as_slice)
        {
            Some([one]) => Some(one),
            _ => None,
        }
    }

    pub fn const_ty(&self, from: &Loc, name: &str) -> Option<&Type> {
        let (loc, real) = self.find(from, name, &|m, x| m.consts.contains_key(x))?;
        self.modules.get(&loc)?.consts.get(&real)
    }

    /// Is there an RT function with this name anywhere (it would hide a built-in)?
    pub fn is_unit(&self, from: &Loc, segs: &[String]) -> bool {
        self.lookup(from, segs, |m, k| m.units.get(k)).is_some()
    }

    /// Does the RT type `ty` declare a method `name` taking `own self`?
    pub fn takes_own_self(&self, ty: &str, name: &str) -> bool {
        self.modules
            .values()
            .any(|m| m.own_methods.get(ty).is_some_and(|s| s.contains(name)))
    }

    /// Is there a function with this name in the package (it would hide a built-in)?
    pub fn any_fn(&self, name: &str) -> bool {
        self.modules
            .iter()
            .any(|(loc, m)| !is_dep(loc) && m.fns.contains_key(name))
    }

    pub fn is_type(&self, from: &Loc, name: &str) -> bool {
        self.find(from, name, &|m, x| m.types.contains(x)).is_some()
    }

    pub fn derives(&self, at: &Loc, name: &str) -> &[&'static str] {
        self.derives
            .get(&(at.clone(), name.to_string()))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// `Circle` → `Shape::Circle` when exactly one enum visible from this file
    /// has that variant. `Ok(None)`: not an RT variant. `Err`: ambiguous.
    pub fn variant_path(&self, from: &Loc, v: &str) -> Result<Option<String>, String> {
        if matches!(v, "Some" | "None" | "Ok" | "Err") || self.is_type(from, v) {
            return Ok(None);
        }
        let Some(here) = self.modules.get(from) else {
            return Ok(None);
        };
        let has_variant = |loc: &Loc, e: &str| {
            self.modules
                .get(loc)
                .and_then(|m| m.enums.get(e))
                .is_some_and(|vs| vs.iter().any(|x| x == v))
        };
        // (where the enum lives, its name, how this file refers to it)
        let mut seen: Vec<(Loc, String, String)> = Vec::new();
        let mut push = |loc: Loc, e: String, local: String| {
            if !seen.iter().any(|(l, n, _)| *l == loc && *n == e) {
                seen.push((loc, e, local));
            }
        };
        for e in here.enums.keys() {
            if has_variant(from, e) {
                push(from.clone(), e.clone(), e.clone());
            }
        }
        let mut external_glob = false;
        for imp in &here.imports {
            match imp {
                Import::Item { local, target } => {
                    let (module, item) = target.split_at(target.len() - 1);
                    if let Some(loc) = self.resolve_module(from, module)
                        && has_variant(&loc, &item[0])
                    {
                        push(loc, item[0].clone(), local.clone());
                    }
                }
                Import::Glob(p) => match self.resolve_module(from, p) {
                    Some(loc) => {
                        let names: Vec<String> = self.modules[&loc].enums.keys().cloned().collect();
                        for e in names.into_iter().filter(|e| has_variant(&loc, e)) {
                            push(loc.clone(), e.clone(), e);
                        }
                    }
                    None => external_glob = true,
                },
            }
        }
        match seen.len() {
            1 => return Ok(Some(format!("{}::{v}", seen[0].2))),
            0 => {}
            _ => {
                let names: Vec<&str> = seen.iter().map(|s| s.2.as_str()).collect();
                return Err(format!(
                    "`{v}` is a variant of several enums ({}); write which one, e.g. `{}.{v}`",
                    names.join(", "),
                    names[0]
                ));
            }
        }
        if external_glob {
            return Ok(None);
        }
        let all: Vec<(&Loc, &String)> = self
            .modules
            .iter()
            .filter(|(loc, _)| same_family(from, loc))
            .flat_map(|(loc, m)| {
                m.enums
                    .iter()
                    .filter(|(_, vs)| vs.iter().any(|x| x == v))
                    .map(move |(e, _)| (loc, e))
            })
            .collect();
        match all.as_slice() {
            [] => Ok(None),
            [(loc, e)] => Ok(self.path_to(from, loc).map(|p| format!("{p}::{e}::{v}"))),
            _ => {
                let names: Vec<&str> = all.iter().map(|(_, e)| e.as_str()).collect();
                Err(format!(
                    "`{v}` is a variant of several enums ({}); import the one you mean or write e.g. `{}.{v}`",
                    names.join(", "),
                    names[0]
                ))
            }
        }
    }

    /// A Rust path from module `from` to module `to` (same crate, or the library).
    fn path_to(&self, from: &Loc, to: &Loc) -> Option<String> {
        let head = if to.krate == from.krate {
            "crate".to_string()
        } else if self.layout.has_lib && to.krate == self.layout.tree {
            self.layout.lib_name.clone()
        } else {
            return None;
        };
        Some(
            std::iter::once(head)
                .chain(to.path.iter().cloned())
                .collect::<Vec<_>>()
                .join("::"),
        )
    }

    /// Field type of `field` on the RT struct named `ty` (as seen from `from`).
    pub fn field_type(&self, from: &Loc, ty: &str, field: &str) -> Option<Type> {
        let info = self.struct_info(from, &[ty.to_string()])?;
        info.fields
            .iter()
            .find(|(n, ..)| n == field)
            .map(|(_, t, _)| t.clone())
    }

    /// Auto-derive `Debug, Clone, PartialEq` where every field supports them.
    /// Unknown external types are assumed Debug + Clone but not PartialEq.
    fn compute_derives(&mut self, shapes: &[Shape]) {
        let mut ok: HashMap<(Loc, String, usize), bool> = HashMap::new();
        for (loc, name, ..) in shapes {
            for t in 0..3 {
                ok.insert((loc.clone(), name.clone(), t), true);
            }
        }
        loop {
            let mut changed = false;
            for (loc, name, gens, tys, _) in shapes {
                for t in 0..3 {
                    let good = tys.iter().all(|ty| self.derivable(loc, ty, t, gens, &ok));
                    if !good && ok.insert((loc.clone(), name.clone(), t), false) == Some(true) {
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        for (loc, name, _, _, opt_out) in shapes {
            let list = if *opt_out {
                Vec::new()
            } else {
                (0..3)
                    .filter(|&t| ok[&(loc.clone(), name.clone(), t)])
                    .map(|t| STD_DERIVES[t])
                    .collect()
            };
            self.derives.insert((loc.clone(), name.clone()), list);
        }
    }

    /// `t`: 0 = Debug, 1 = Clone, 2 = PartialEq.
    fn derivable(
        &self,
        loc: &Loc,
        ty: &Type,
        t: usize,
        gens: &[String],
        ok: &HashMap<(Loc, String, usize), bool>,
    ) -> bool {
        match ty {
            Type::Attributed(_, inner) => self.derivable(loc, inner, t, gens, ok),
            Type::Named { path, args } => {
                let name = path.last().map(String::as_str).unwrap_or("");
                if path.len() == 1 && (gens.iter().any(|g| g == name) || is_primitive(ty)) {
                    return true;
                }
                if matches!(name, "str" | "String") {
                    return true;
                }
                let rt_type = if path.len() == 1 {
                    self.find(loc, name, &|m, x| m.types.contains(x))
                } else {
                    self.resolve_module(loc, &path[..path.len() - 1])
                        .map(|l| (l, name.to_string()))
                };
                if let Some((l, real)) = rt_type
                    && let Some(v) = ok.get(&(l, real, t))
                {
                    return *v;
                }
                if WRAPPERS.contains(&name) {
                    return (t == 1 && matches!(name, "Rc" | "Arc"))
                        || args.iter().all(|a| self.derivable(loc, a, t, gens, ok));
                }
                // error types (anyhow::Error, io::Error, sqlx::Error...) are rarely Clone
                if NOT_CLONE.contains(&name) || name.ends_with("Error") {
                    return t == 0;
                }
                t != 2
            }
            Type::Optional(i) | Type::Slice(i) | Type::Array(i, _) => {
                self.derivable(loc, i, t, gens, ok)
            }
            Type::Ref { inner, .. } => t == 1 || self.derivable(loc, inner, t, gens, ok),
            Type::Tuple(ts) => ts.iter().all(|x| self.derivable(loc, x, t, gens, ok)),
            Type::Fallible(_) => t == 0,
            Type::Fn { .. } => true,
            _ => false,
        }
    }
}

fn has_item(m: &ModSyms, name: &str) -> bool {
    m.types.contains(name) || m.fns.contains_key(name) || m.consts.contains_key(name)
}

/// Collects a module's items; an inline `mod` becomes a module of its own.
fn collect_items(
    modules: &mut HashMap<Loc, ModSyms>,
    loc: &Loc,
    items: &[Item],
    shapes: &mut Vec<Shape>,
) {
    modules.entry(loc.clone()).or_default();
    for item in items {
        if let ItemKind::Mod {
            name,
            items: Some(items),
        } = &item.kind
        {
            let mut child = loc.clone();
            child.path.push(name.clone());
            collect_items(modules, &child, items, shapes);
        } else if let Some(m) = modules.get_mut(loc) {
            collect_item(m, loc, item, shapes);
        }
    }
}

fn collect_item(m: &mut ModSyms, loc: &Loc, item: &Item, shapes: &mut Vec<Shape>) {
    let opt_out = item.attrs.iter().any(|a| a == "noderive");
    let gens_of = |g: &Generics| g.params.iter().map(|p| p.name.clone()).collect::<Vec<_>>();
    let fields_info = |fs: &[Field], own_defaults: bool| StructInfo {
        fields: fs
            .iter()
            .map(|f| (f.name.clone(), f.ty.clone(), f.default.clone()))
            .collect(),
        own_defaults,
    };
    match &item.kind {
        ItemKind::Use(u) => match &u.tail {
            UseTail::Single(alias) => {
                if let Some(local) = alias.clone().or_else(|| u.path.last().cloned()) {
                    m.imports.push(Import::Item {
                        local,
                        target: u.path.clone(),
                    });
                }
            }
            UseTail::Glob => m.imports.push(Import::Glob(u.path.clone())),
            UseTail::Group(entries) => {
                for (sub, alias) in entries {
                    if sub.first().is_some_and(|s| s == "self") {
                        continue;
                    }
                    let mut target = u.path.clone();
                    target.extend(sub.iter().cloned());
                    if let Some(local) = alias.clone().or_else(|| sub.last().cloned()) {
                        m.imports.push(Import::Item { local, target });
                    }
                }
            }
        },
        ItemKind::Fn(f) => m
            .fns
            .entry(f.name.clone())
            .or_default()
            .push((f.params.clone(), f.ret.clone())),
        ItemKind::Struct(st) => {
            m.types.insert(st.name.clone());
            let tys = match &st.fields {
                Fields::Named(fs) => {
                    let own = st.generics.params.is_empty() && !st.is_union;
                    m.structs.insert(st.name.clone(), fields_info(fs, own));
                    fs.iter().map(|f| f.ty.clone()).collect()
                }
                Fields::Tuple(ts) => {
                    m.tuples.insert(st.name.clone(), ts.clone());
                    ts.clone()
                }
                Fields::Unit => {
                    m.units.insert(st.name.clone());
                    Vec::new()
                }
            };
            shapes.push((
                loc.clone(),
                st.name.clone(),
                gens_of(&st.generics),
                tys,
                opt_out || st.is_union,
            ));
            collect_methods(m, &st.name, &st.methods);
        }
        ItemKind::Enum(en) => {
            m.types.insert(en.name.clone());
            m.enums.insert(
                en.name.clone(),
                en.variants.iter().map(|v| v.name.clone()).collect(),
            );
            let mut tys = Vec::new();
            for v in &en.variants {
                let key = format!("{}::{}", en.name, v.name);
                match &v.fields {
                    Fields::Named(fs) => {
                        m.structs.insert(key, fields_info(fs, false));
                        tys.extend(fs.iter().map(|f| f.ty.clone()));
                    }
                    Fields::Tuple(ts) => {
                        m.tuples.insert(key, ts.clone());
                        tys.extend(ts.iter().cloned());
                    }
                    Fields::Unit => {}
                }
            }
            shapes.push((
                loc.clone(),
                en.name.clone(),
                gens_of(&en.generics),
                tys,
                opt_out,
            ));
            collect_methods(m, &en.name, &en.methods);
        }
        ItemKind::Trait(t) => {
            m.types.insert(t.name.clone());
            collect_methods(m, &t.name, &t.items);
        }
        ItemKind::TypeAlias { name, .. } => {
            m.types.insert(name.clone());
        }
        ItemKind::Const {
            name, ty, value, ..
        } => {
            let t = ty.clone().or(match value.as_ref().map(|v| &v.kind) {
                Some(ExprKind::Int(_)) => Some(Type::named("int")),
                Some(ExprKind::Float(_)) => Some(Type::named("float")),
                _ => None,
            });
            if let Some(t) = t {
                m.consts.insert(name.clone(), t);
            }
        }
        ItemKind::Impl(im) => {
            if let Some(n) = im.ty.simple_name() {
                let n = n.to_string();
                if im.trait_.is_none() {
                    collect_methods(m, &n, &im.items);
                } else {
                    collect_own_methods(m, &n, &im.items);
                }
            }
        }
        ItemKind::Test { .. } | ItemKind::Raw(_) | ItemKind::Mod { .. } => {}
    }
}

fn collect_own_methods(m: &mut ModSyms, ty: &str, items: &[Item]) {
    for it in items {
        if let ItemKind::Fn(f) = &it.kind
            && f.self_param == SelfParam::Own
        {
            m.own_methods
                .entry(ty.to_string())
                .or_default()
                .insert(f.name.clone());
        }
    }
}

fn collect_methods(m: &mut ModSyms, ty: &str, items: &[Item]) {
    collect_own_methods(m, ty, items);
    for it in items {
        if let ItemKind::Fn(f) = &it.kind
            && f.self_param == SelfParam::None
        {
            m.fns
                .entry(format!("{ty}::{}", f.name))
                .or_default()
                .push((f.params.clone(), f.ret.clone()));
        }
    }
}
