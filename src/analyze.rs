//! Per-function ownership analysis.
//!
//! RT has value semantics: passing or storing a variable gives the receiver its
//! own copy. To keep that cheap, a variable is *moved* on its last use and
//! *cloned* on every earlier one. This pass decides which use is which, so the
//! generated Rust never hits "use of moved value".

use std::collections::{HashMap, HashSet};

use crate::ast::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    /// let/var/owned param: move on last use, clone otherwise.
    Owned,
    /// Binding that may hold a reference (closure params, `for x in xs.iter()`):
    /// always cloned when consumed.
    Unknown,
    /// `ref` param (`&T`): `.to_owned()` when consumed.
    RefParam,
    /// `mut` param (`&mut T`); primitives are read through `*x`.
    MutParam {
        prim: bool,
    },
    SelfRef,
    SelfMut,
    SelfOwn,
}

#[derive(Debug, Clone)]
pub struct Use {
    /// A closure parameter that receives its item by value (`.map(|x| ..)` on an
    /// owning source), so its last use can move it.
    pub owned_item: bool,
    pub last: bool,
    pub mode: Mode,
    pub ty: Option<Type>,
    /// Copied for free (number, bool or char literal), so never needs `.clone()`.
    pub copy: bool,
}

#[derive(Debug, Default)]
pub struct Analysis {
    /// Ident expression id → info. Absent ids are not locals (items, modules, consts).
    pub uses: HashMap<u32, Use>,
    /// `move` closure / `async move` id → captured variables still needed after it,
    /// which must be cloned before the move.
    pub preclone: HashMap<u32, Vec<String>>,
}

const PRIMS: [&str; 19] = [
    "int", "float", "bool", "char", "byte", "i8", "i16", "i32", "i64", "i128", "isize", "u8",
    "u16", "u32", "u64", "u128", "usize", "f32", "f64",
];

/// Methods whose result borrows from the receiver (string slices, iterators, guards...).
const VIEW_METHODS: [&str; 38] = [
    "trim",
    "trim_start",
    "trim_end",
    "as_str",
    "as_slice",
    "as_bytes",
    "as_ref",
    "as_mut",
    "as_deref",
    "lines",
    "split",
    "split_whitespace",
    "chars",
    "bytes",
    "char_indices",
    "iter",
    "iter_mut",
    "get",
    "get_mut",
    "first",
    "last",
    "first_mut",
    "last_mut",
    "keys",
    "values",
    "values_mut",
    "strip_prefix",
    "strip_suffix",
    "split_once",
    "rsplit_once",
    "peekable",
    "windows",
    "chunks",
    "lock",
    "read",
    "write",
    "borrow",
    "borrow_mut",
];

fn is_copy_literal(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Bool(_) => true,
        ExprKind::Verbatim(v) => v.starts_with('\''),
        ExprKind::Unary(UnOp::Neg, x) => matches!(x.kind, ExprKind::Int(_) | ExprKind::Float(_)),
        _ => false,
    }
}

pub fn is_primitive(t: &Type) -> bool {
    matches!(t, Type::Named { path, args } if path.len() == 1 && args.is_empty() && PRIMS.contains(&path[0].as_str()))
}

struct Binding {
    name: String,
    mode: Mode,
    ty: Option<Type>,
    loop_depth: u32,
    closure_depth: u32,
    /// (expr id or 0 for implicit uses, position, loop depth, closure depth)
    uses: Vec<(u32, usize, u32, u32)>,
    copy: bool,
    /// `let t = line.trim()`: `t` borrows from `line`, so `line` must outlive `t`'s uses.
    borrows: Option<usize>,
    owned_item: bool,
}

struct MoveSite {
    id: u32,
    inner_depth: u32,
    loop_depth: u32,
    end: usize,
    captured: HashSet<usize>,
}

#[derive(Default)]
struct Walker {
    bindings: Vec<Binding>,
    scopes: Vec<Vec<usize>>,
    pos: usize,
    loop_depth: u32,
    closure_depth: u32,
    open_moves: Vec<MoveSite>,
    moves: Vec<MoveSite>,
    /// Inside the arguments of a by-value adapter (`.map(...)` on an owning source).
    owned_items: bool,
}

pub fn analyze(self_param: SelfParam, params: &[Param], body: &Block) -> Analysis {
    let mut w = Walker {
        scopes: vec![Vec::new()],
        ..Default::default()
    };
    let self_mode = match self_param {
        SelfParam::None => None,
        SelfParam::Ref => Some(Mode::SelfRef),
        SelfParam::Mut => Some(Mode::SelfMut),
        SelfParam::Own => Some(Mode::SelfOwn),
    };
    if let Some(m) = self_mode {
        w.declare("self", m, None);
    }
    for p in params {
        let prim = is_primitive(&p.ty);
        let mode = match p.mode {
            ParamMode::Owned | ParamMode::Var => Mode::Owned,
            ParamMode::Mut => Mode::MutParam { prim },
            ParamMode::Ref if prim => Mode::Owned,
            ParamMode::Ref => Mode::RefParam,
        };
        w.bind(&p.pat, mode, Some(p.ty.clone()));
    }
    w.block(body);
    w.finish()
}

/// Ownership of the values bound by a pattern that matches on `e`.
fn source_mode(e: &Expr) -> Mode {
    match &e.kind {
        ExprKind::MethodCall { name, .. } => {
            if matches!(
                name.as_str(),
                "clone" | "into_iter" | "drain" | "to_vec" | "to_owned" | "collect"
            ) {
                Mode::Owned
            } else {
                Mode::Unknown
            }
        }
        ExprKind::Unary(UnOp::Ref | UnOp::RefMut | UnOp::RawConst | UnOp::RawMut, _) => {
            Mode::Unknown
        }
        _ => Mode::Owned,
    }
}

/// Adapters that hand each item to the closure by value.
const BY_VALUE_ADAPTERS: [&str; 10] = [
    "map",
    "filter_map",
    "flat_map",
    "for_each",
    "map_while",
    "find_map",
    "any",
    "all",
    "and_then",
    "map_err",
];

/// Does this chain produce references (`v.iter()`, `m.values()`...)?
fn yields_refs(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::MethodCall { recv, name, .. } => {
            matches!(
                name.as_str(),
                "iter"
                    | "iter_mut"
                    | "values"
                    | "values_mut"
                    | "keys"
                    | "windows"
                    | "chunks"
                    | "as_ref"
                    | "as_slice"
                    | "get"
                    | "borrow"
                    | "lock"
                    | "split"
            ) || yields_refs(recv)
        }
        _ => false,
    }
}

impl Walker {
    fn declare(&mut self, name: &str, mode: Mode, ty: Option<Type>) {
        self.bindings.push(Binding {
            name: name.to_string(),
            mode,
            ty,
            loop_depth: self.loop_depth,
            closure_depth: self.closure_depth,
            uses: Vec::new(),
            copy: false,
            borrows: None,
            owned_item: false,
        });
        let idx = self.bindings.len() - 1;
        if let Some(scope) = self.scopes.last_mut() {
            scope.push(idx);
        }
    }

    fn mark_last(&mut self, copy: bool, borrows: Option<usize>) {
        if let Some(b) = self.bindings.last_mut() {
            b.copy = copy;
            b.borrows = borrows;
        }
    }

    /// The local a view expression borrows from: `line.trim()`, `xs.iter()`, `&x`, `m.get(k)?`.
    fn root_view(&self, e: &Expr) -> Option<usize> {
        match &e.kind {
            ExprKind::MethodCall { recv, name, .. } if VIEW_METHODS.contains(&name.as_str()) => {
                self.root_local(recv)
            }
            ExprKind::Try(x) | ExprKind::Await(x) => self.root_view(x),
            ExprKind::Unary(UnOp::Ref | UnOp::RefMut | UnOp::RawConst | UnOp::RawMut, x) => {
                self.root_local(x)
            }
            _ => None,
        }
    }

    fn root_local(&self, e: &Expr) -> Option<usize> {
        match &e.kind {
            ExprKind::Ident(n) => self.resolve(n),
            ExprKind::Field(b, _) | ExprKind::Index(b, _) => self.root_local(b),
            ExprKind::MethodCall { recv, name, .. } if VIEW_METHODS.contains(&name.as_str()) => {
                self.root_local(recv)
            }
            _ => None,
        }
    }

    fn resolve(&self, name: &str) -> Option<usize> {
        self.scopes
            .iter()
            .rev()
            .flat_map(|s| s.iter().rev())
            .copied()
            .find(|&i| self.bindings[i].name == name)
    }

    fn bind(&mut self, p: &Pattern, mode: Mode, ty: Option<Type>) {
        match p {
            Pattern::Bind { name, sub, .. } => {
                self.declare(name, mode, ty);
                if let Some(s) = sub {
                    self.bind(s, mode, None);
                }
            }
            Pattern::Tuple(ps) | Pattern::Slice(ps) | Pattern::Or(ps) => {
                // or-patterns bind the same names in every branch: declare once
                let ps = if matches!(p, Pattern::Or(_)) {
                    &ps[..ps.len().min(1)]
                } else {
                    &ps[..]
                };
                for q in ps {
                    self.bind(q, mode, None);
                }
            }
            Pattern::TupleStruct { args, .. } => {
                for a in args {
                    self.bind(&a.pat, mode, None);
                }
            }
            Pattern::Ref { inner, .. } => self.bind(inner, Mode::Unknown, None),
            Pattern::Wild
            | Pattern::Rest
            | Pattern::Lit(_)
            | Pattern::Range { .. }
            | Pattern::Path(_) => {}
        }
    }

    fn use_name(&mut self, id: u32, name: &str) {
        let Some(b) = self.resolve(name) else { return };
        self.pos += 1;
        let entry = (id, self.pos, self.loop_depth, self.closure_depth);
        self.bindings[b].uses.push(entry);
        let decl_depth = self.bindings[b].closure_depth;
        for site in &mut self.open_moves {
            if decl_depth < site.inner_depth {
                site.captured.insert(b);
            }
        }
    }

    /// Macro bodies and `rust { }` blocks are opaque: treat every visible
    /// variable whose name appears in them as used there.
    fn use_words(&mut self, text: &str) {
        let words: HashSet<&str> = text
            .split(|c: char| !(c == '_' || c.is_alphanumeric()))
            .filter(|w| !w.is_empty())
            .collect();
        for w in words {
            self.use_name(0, w);
        }
    }

    fn scoped(&mut self, f: impl FnOnce(&mut Self)) {
        self.scopes.push(Vec::new());
        f(self);
        self.scopes.pop();
    }

    fn block(&mut self, b: &Block) {
        self.scoped(|w| {
            for s in &b.stmts {
                w.stmt(s);
            }
        });
    }

    fn stmt(&mut self, s: &Stmt) {
        match &s.kind {
            StmtKind::Let {
                mutable,
                pat,
                ty,
                init,
                els,
            } => {
                if let Some(e) = init {
                    self.expr(e);
                }
                if let Some(b) = els {
                    self.block(b);
                }
                // `var s = "text"` is an owned, growable str
                let var_text = *mutable
                    && ty.is_none()
                    && init.as_ref().is_some_and(|e| {
                        matches!(&e.kind, ExprKind::Str(p) if p.iter().all(|x| matches!(x, StrPart::Text(_))))
                    });
                let ty = if var_text {
                    Some(Type::named("str"))
                } else {
                    ty.clone()
                        .or_else(|| init.as_ref().and_then(|e| self.hint(e)))
                };
                let simple = matches!(pat, Pattern::Bind { .. });
                let copy = init.as_ref().is_some_and(is_copy_literal);
                let borrows = init.as_ref().and_then(|e| self.root_view(e));
                self.bind(pat, Mode::Owned, if simple { ty } else { None });
                if simple {
                    self.mark_last(copy, borrows);
                }
            }
            StmtKind::Assign { target, value, .. } => {
                self.expr(value);
                self.expr(target);
            }
            StmtKind::Expr { expr, .. } => self.expr(expr),
            StmtKind::Raw(code) => self.use_words(code),
            StmtKind::Item(_) => {}
        }
    }

    /// `..base` in a struct literal is evaluated after the other fields in Rust.
    fn args(&mut self, args: &[Arg]) {
        for a in args.iter().filter(|a| a.mode != ArgMode::Spread) {
            self.expr(&a.value);
        }
        for a in args.iter().filter(|a| a.mode == ArgMode::Spread) {
            self.expr(&a.value);
        }
    }

    fn cond(&mut self, c: &Cond) {
        match c {
            Cond::Expr(e) => self.expr(e),
            Cond::Chain(parts) => parts.iter().for_each(|p| self.cond(p)),
            Cond::Let(p, e) => {
                self.expr(e);
                self.bind(p, source_mode(e), None);
            }
        }
    }

    fn capture_scope(&mut self, id: u32, is_move: bool, f: impl FnOnce(&mut Self)) {
        self.closure_depth += 1;
        if is_move {
            let site = MoveSite {
                id,
                inner_depth: self.closure_depth,
                loop_depth: self.loop_depth,
                end: 0,
                captured: HashSet::new(),
            };
            self.open_moves.push(site);
        }
        self.scoped(f);
        if is_move && let Some(mut site) = self.open_moves.pop() {
            site.end = self.pos;
            self.moves.push(site);
        }
        self.closure_depth -= 1;
    }

    fn expr(&mut self, e: &Expr) {
        use ExprKind::*;
        match &e.kind {
            Ident(n) => self.use_name(e.id, n),
            Int(_) | Float(_) | Bool(_) | Verbatim(_) | Path(..) | Unit | Continue(_) => {}
            Str(parts) => {
                for p in parts {
                    if let StrPart::Interp { expr, .. } = p {
                        self.expr(expr);
                    }
                }
            }
            Tuple(xs) | List(xs) => xs.iter().for_each(|x| self.expr(x)),
            Map(kvs) => {
                for (k, v) in kvs {
                    self.expr(k);
                    self.expr(v);
                }
            }
            ListRepeat(a, b) | Index(a, b) | Binary(_, a, b) => {
                self.expr(a);
                self.expr(b);
            }
            Call { callee, args } => {
                self.expr(callee);
                self.args(args);
            }
            MethodCall {
                recv, name, args, ..
            } => {
                self.expr(recv);
                let outer = self.owned_items;
                self.owned_items = BY_VALUE_ADAPTERS.contains(&name.as_str()) && !yields_refs(recv);
                self.args(args);
                self.owned_items = outer;
            }
            Field(b, _) | Unary(_, b) | Cast(b, _) | Try(b) | Await(b) => self.expr(b),
            Range { lo, hi, .. } => {
                lo.iter().chain(hi.iter()).for_each(|x| self.expr(x));
            }
            Closure {
                is_move,
                params,
                body,
                ..
            } => {
                let owned = std::mem::take(&mut self.owned_items);
                self.capture_scope(e.id, *is_move, |w| {
                    for (p, ty) in params {
                        let before = w.bindings.len();
                        w.bind(p, Mode::Unknown, ty.clone());
                        for b in &mut w.bindings[before..] {
                            b.owned_item = owned;
                        }
                    }
                    w.expr(body);
                });
            }
            Async { is_move, body } => self.capture_scope(e.id, *is_move, |w| w.block(body)),
            Block(b) | Unsafe(b) | Labeled { body: b, .. } => self.block(b),
            If { cond, then, els } => {
                self.scoped(|w| {
                    w.cond(cond);
                    w.block(then);
                });
                if let Some(x) = els {
                    self.expr(x);
                }
            }
            Match { scrut, arms } => {
                self.expr(scrut);
                let mode = source_mode(scrut);
                for arm in arms {
                    self.scoped(|w| {
                        w.bind(&arm.pat, mode, None);
                        if let Some(g) = &arm.guard {
                            w.expr(g);
                        }
                        w.expr(&arm.body);
                    });
                }
            }
            While { cond, body, .. } => {
                self.loop_depth += 1;
                self.scoped(|w| {
                    w.cond(cond);
                    w.block(body);
                });
                self.loop_depth -= 1;
            }
            For {
                pat, iter, body, ..
            } => {
                self.expr(iter);
                let ref_param = matches!(&iter.kind, Ident(n) if self.resolve(n).is_some_and(|b| self.bindings[b].mode == Mode::RefParam));
                let mode = if ref_param {
                    Mode::Unknown
                } else {
                    source_mode(iter)
                };
                let ty = if matches!(iter.kind, Range { .. }) {
                    self.hint(iter)
                } else {
                    None
                };
                self.loop_depth += 1;
                self.scoped(|w| {
                    w.bind(pat, mode, ty);
                    w.block(body);
                });
                self.loop_depth -= 1;
            }
            Loop { body, .. } => {
                self.loop_depth += 1;
                self.block(body);
                self.loop_depth -= 1;
            }
            Break { value, .. } | Return(value) => {
                if let Some(v) = value {
                    self.expr(v);
                }
            }
            Macro { body, .. } | Raw(body) => self.use_words(body),
        }
    }

    /// Declared type of an expression, when it is obvious without inference.
    fn hint(&self, e: &Expr) -> Option<Type> {
        match &e.kind {
            ExprKind::Ident(n) => self.resolve(n).and_then(|b| self.bindings[b].ty.clone()),
            ExprKind::Cast(_, t) => Some(t.clone()),
            ExprKind::Range { lo, hi, .. } => lo
                .as_ref()
                .and_then(|x| self.hint(x))
                .or_else(|| hi.as_ref().and_then(|x| self.hint(x))),
            ExprKind::Binary(
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem,
                a,
                b,
            ) => self.hint(a).or_else(|| self.hint(b)),
            ExprKind::MethodCall { name, args, .. } if name == "len" && args.is_empty() => {
                Some(Type::named("usize"))
            }
            ExprKind::Str(parts) if parts.iter().all(|p| matches!(p, StrPart::Text(_))) => {
                Some(Type::Ref {
                    mutable: false,
                    lifetime: None,
                    inner: Box::new(Type::named("str")),
                })
            }
            ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Bool(_) => None,
            ExprKind::Map(_) => Some(Type::named("map")),
            ExprKind::List(_) | ExprKind::ListRepeat(..) => Some(Type::named("list")),
            ExprKind::Str(parts) if parts.iter().any(|p| matches!(p, StrPart::Interp { .. })) => {
                Some(Type::named("str"))
            }
            ExprKind::Call { callee, args }
                if args.iter().any(|a| a.name.is_some())
                    || matches!(&callee.kind, ExprKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase())) =>
            {
                match &callee.kind {
                    ExprKind::Ident(n) if n.starts_with(|c: char| c.is_uppercase()) => {
                        Some(Type::named(n))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn finish(self) -> Analysis {
        let mut out = Analysis::default();
        // a value a view borrows from stays alive while the view is used
        let mut last_pos: Vec<Option<usize>> = self
            .bindings
            .iter()
            .map(|b| b.uses.iter().map(|u| u.1).max())
            .collect();
        loop {
            let mut changed = false;
            for (i, b) in self.bindings.iter().enumerate() {
                if let (Some(root), Some(p)) = (b.borrows, last_pos[i])
                    && last_pos[root].is_none_or(|r| r < p)
                {
                    last_pos[root] = Some(p);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        for (bi, b) in self.bindings.iter().enumerate() {
            let max = last_pos[bi];
            for &(id, pos, ld, cd) in &b.uses {
                if id == 0 {
                    continue;
                }
                let last = Some(pos) == max && ld == b.loop_depth && cd == b.closure_depth;
                out.uses.insert(
                    id,
                    Use {
                        owned_item: b.owned_item,
                        last,
                        mode: b.mode,
                        ty: b.ty.clone(),
                        copy: b.copy,
                    },
                );
            }
        }
        for site in &self.moves {
            let mut names: Vec<String> = site
                .captured
                .iter()
                .map(|&i| &self.bindings[i])
                .filter(|b| matches!(b.mode, Mode::Owned | Mode::Unknown))
                // Copy values (ints, text literals) are copied into the closure anyway
                .filter(|b| {
                    !b.ty.as_ref().is_some_and(|t| {
                        is_primitive(t) || matches!(t, Type::Ref { mutable: false, .. })
                    })
                })
                .filter(|b| !b.copy)
                .filter(|b| site.loop_depth > b.loop_depth || b.uses.iter().any(|u| u.1 > site.end))
                .map(|b| b.name.clone())
                .collect();
            names.sort();
            names.dedup();
            if !names.is_empty() {
                out.preclone.insert(site.id, names);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_file;

    fn analyze_src(src: &str) -> (Analysis, File) {
        let mut ids = 0;
        let file = parse_file(src, &mut ids).unwrap_or_else(|e| panic!("{}: {}", e.line, e.msg));
        let ItemKind::Fn(f) = &file.items[0].kind else {
            panic!("expected fn")
        };
        let body = f.body.as_ref().expect("body");
        (analyze(f.self_param, &f.params, body), file.clone())
    }

    fn last_flags(a: &Analysis) -> Vec<bool> {
        let mut v: Vec<_> = a.uses.iter().map(|(id, u)| (*id, u.last)).collect();
        v.sort();
        v.into_iter().map(|(_, l)| l).collect()
    }

    #[test]
    fn last_use_moves_earlier_uses_clone() {
        let (a, _) = analyze_src("fn f(s: str) {\n  take(s)\n  take(s)\n}\n");
        assert_eq!(last_flags(&a), vec![false, true]);
    }

    #[test]
    fn uses_inside_loops_never_move_outer_vars() {
        let (a, _) = analyze_src("fn f(s: str) {\n  for i in 0..3 {\n    take(s)\n  }\n}\n");
        assert_eq!(last_flags(&a), vec![false]);
    }

    #[test]
    fn shadowing_tracks_separate_bindings() {
        let (a, _) = analyze_src("fn f(s: str) {\n  take(s)\n  let s = 1\n  take(s)\n}\n");
        assert_eq!(last_flags(&a), vec![true, true]);
    }

    #[test]
    fn move_closure_preclones_vars_used_later() {
        let (a, _) = analyze_src("fn f(s: str) {\n  let g = move || take(s)\n  take(s)\n}\n");
        assert_eq!(a.preclone.values().next(), Some(&vec!["s".to_string()]));
    }
}
