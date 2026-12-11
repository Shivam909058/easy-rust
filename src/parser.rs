//! Recursive-descent parser: tokens → `ast::File`.
//!
//! Newlines end statements, except inside `( )`, `[ ]` and map literals, after a
//! binary operator, or before a line that starts with `.`, `&&`, `||`, `and`, `or`.

use crate::ast::*;
use crate::lexer::{Piece, Tok, Token, lex};

#[derive(Debug)]
pub struct ParseError {
    pub line: u32,
    pub col: u32,
    pub msg: String,
}

type PResult<T> = Result<T, ParseError>;

/// Parses a whole file. `ids` hands out expression ids and is shared across the
/// files of a package so ids stay unique.
pub fn parse_file(src: &str, ids: &mut u32) -> PResult<File> {
    let toks = lex(src).map_err(|e| ParseError {
        line: e.line,
        col: e.col,
        msg: e.msg,
    })?;
    let mut p = Parser {
        toks,
        pos: 0,
        nl: vec![false],
        ids,
        no_brace: false,
    };
    p.file()
}

pub struct Parser<'a> {
    toks: Vec<Token>,
    pos: usize,
    /// Stack of "newlines are insignificant here" flags.
    nl: Vec<bool>,
    ids: &'a mut u32,
    /// Inside `if`/`while`/`for`/`match` heads a `{` starts the body, never a map literal.
    no_brace: bool,
}

const ITEM_KWS: [&str; 12] = [
    "fn", "struct", "enum", "trait", "impl", "use", "const", "static", "type", "private", "pub",
    "mod",
];

impl<'a> Parser<'a> {
    // ---------- token plumbing ----------

    fn idx(&self) -> usize {
        let mut i = self.pos;
        if *self.nl.last().unwrap_or(&false) {
            while self.toks[i].tok == Tok::Newline {
                i += 1;
            }
        }
        i
    }

    fn peek(&self) -> &Tok {
        &self.toks[self.idx()].tok
    }

    /// The `n`-th significant token after the current one (newlines skipped).
    fn peek_ahead(&self, n: usize) -> &Tok {
        let mut i = self.idx();
        for _ in 0..n {
            if self.toks[i].tok == Tok::Eof {
                break;
            }
            i += 1;
            while self.toks[i].tok == Tok::Newline {
                i += 1;
            }
        }
        &self.toks[i].tok
    }

    /// The first token after any newlines (ignores the newline mode).
    fn peek_past_nl(&self) -> &Tok {
        let mut i = self.pos;
        while self.toks[i].tok == Tok::Newline {
            i += 1;
        }
        &self.toks[i].tok
    }

    fn line(&self) -> u32 {
        self.toks[self.idx()].line
    }

    fn bump(&mut self) -> Token {
        let i = self.idx();
        if self.toks[i].tok != Tok::Eof {
            self.pos = i + 1;
        }
        self.toks[i].clone()
    }

    fn skip_nl(&mut self) {
        while self.toks[self.pos].tok == Tok::Newline {
            self.pos += 1;
        }
    }

    fn at(&self, p: &str) -> bool {
        matches!(self.peek(), Tok::P(q) if *q == p)
    }

    fn at_kw(&self, k: &str) -> bool {
        matches!(self.peek(), Tok::Ident(s) if s == k)
    }

    fn eat(&mut self, p: &str) -> bool {
        let hit = self.at(p);
        if hit {
            self.bump();
        }
        hit
    }

    fn eat_kw(&mut self, k: &str) -> bool {
        let hit = self.at_kw(k);
        if hit {
            self.bump();
        }
        hit
    }

    fn err<T>(&self, msg: impl Into<String>) -> PResult<T> {
        let t = &self.toks[self.idx()];
        Err(ParseError {
            line: t.line,
            col: t.col,
            msg: msg.into(),
        })
    }

    fn describe(&self) -> String {
        match self.peek() {
            Tok::Ident(s) => format!("`{s}`"),
            Tok::P(p) => format!("`{p}`"),
            Tok::Newline => "end of line".into(),
            Tok::Eof => "end of file".into(),
            Tok::Int(s) | Tok::Float(s) => format!("number `{s}`"),
            Tok::Str(_) | Tok::Verbatim(_) => "a literal".into(),
            Tok::Macro { name, .. } => format!("macro `{name}!`"),
            Tok::RawRust(_) => "a `rust { }` block".into(),
            Tok::Attr(a) => format!("attribute `@{a}`"),
            Tok::Lifetime(l) => format!("`{l}`"),
        }
    }

    fn expect(&mut self, p: &str) -> PResult<()> {
        if self.eat(p) {
            Ok(())
        } else {
            self.err(format!("expected `{p}`, found {}", self.describe()))
        }
    }

    fn expect_kw(&mut self, k: &str) -> PResult<()> {
        if self.eat_kw(k) {
            Ok(())
        } else {
            self.err(format!("expected `{k}`, found {}", self.describe()))
        }
    }

    fn ident(&mut self) -> PResult<String> {
        match self.peek().clone() {
            Tok::Ident(s) => {
                self.bump();
                Ok(s)
            }
            _ => self.err(format!("expected a name, found {}", self.describe())),
        }
    }

    /// Runs `f` with newlines (in)significant; `{` may start a map literal again.
    fn nested<T>(&mut self, skip_nl: bool, f: impl FnOnce(&mut Self) -> PResult<T>) -> PResult<T> {
        self.nl.push(skip_nl);
        let saved = std::mem::replace(&mut self.no_brace, false);
        let r = f(self);
        self.no_brace = saved;
        self.nl.pop();
        r
    }

    /// Consumes one `>`; splits `>>`, `>=`, `>>=` so nested generics close properly.
    fn expect_gt(&mut self) -> PResult<()> {
        let i = self.idx();
        let rest = match self.toks[i].tok {
            Tok::P(">") => None,
            Tok::P(">>") => Some(">"),
            Tok::P(">=") => Some("="),
            Tok::P(">>=") => Some(">="),
            _ => return self.err(format!("expected `>`, found {}", self.describe())),
        };
        match rest {
            None => self.pos = i + 1,
            Some(r) => {
                self.pos = i;
                self.toks[i].tok = Tok::P(r);
            }
        }
        Ok(())
    }

    fn at_gt(&self) -> bool {
        matches!(self.peek(), Tok::P(">" | ">>" | ">=" | ">>="))
    }

    fn new_expr(&mut self, line: u32, kind: ExprKind) -> Expr {
        *self.ids += 1;
        Expr {
            id: *self.ids,
            line,
            kind,
        }
    }

    /// Statement terminator: `;`, newline, or a following `}` / end of file.
    fn end_stmt(&mut self) -> PResult<bool> {
        if self.toks[self.pos].tok == Tok::P(";") {
            self.pos += 1;
            return Ok(true);
        }
        match self.toks[self.pos].tok {
            Tok::Newline => {
                self.pos += 1;
                Ok(false)
            }
            Tok::P("}") | Tok::Eof => Ok(false),
            _ => self.err(format!("expected end of line, found {}", self.describe())),
        }
    }

    /// Separator between struct fields / enum variants: `,`, `;` or newline.
    fn end_member(&mut self) -> PResult<()> {
        if self.eat(",") || self.end_stmt().is_ok() {
            return Ok(());
        }
        self.err(format!(
            "expected `,` or end of line, found {}",
            self.describe()
        ))
    }

    // ---------- items ----------

    fn file(&mut self) -> PResult<File> {
        let mut items = Vec::new();
        self.skip_nl();
        let mut inner_attrs = Vec::new();
        while let Tok::Attr(a) = self.peek().clone() {
            let Some(inner) = a.strip_prefix('!') else {
                break;
            };
            inner_attrs.push(inner.to_string());
            self.bump();
            self.skip_nl();
        }
        while self.peek() != &Tok::Eof {
            if matches!(self.peek(), Tok::Attr(_)) && !self.attrs_precede_item() {
                self.attrs(); // a trailing doc comment with nothing after it
                continue;
            }
            items.push(self.item()?);
            self.end_stmt()?;
            self.skip_nl();
        }
        Ok(File { inner_attrs, items })
    }

    /// After the attributes at the cursor, does an item (fn, struct, ...) follow?
    fn attrs_precede_item(&self) -> bool {
        let mut n = 0;
        while matches!(self.peek_ahead(n), Tok::Attr(_)) {
            n += 1;
        }
        match self.peek_ahead(n) {
            Tok::Ident(k) => {
                ITEM_KWS.contains(&k.as_str())
                    || k == "async"
                    || k == "test"
                    || self.special_item_at(n)
            }
            Tok::RawRust(_) => true,
            _ => false,
        }
    }

    /// `union U`, `unsafe fn/impl/trait`, `extern "C" fn`: items that start with a
    /// word that also has other uses.
    fn special_item_at(&self, n: usize) -> bool {
        let next = self.peek_ahead(n + 1);
        match self.peek_ahead(n) {
            Tok::Ident(k) if k == "union" => matches!(next, Tok::Ident(_)),
            Tok::Ident(k) if k == "unsafe" => {
                matches!(next, Tok::Ident(s) if matches!(s.as_str(), "fn" | "impl" | "trait" | "extern" | "async"))
            }
            Tok::Ident(k) if k == "extern" => matches!(next, Tok::Str(_)),
            _ => false,
        }
    }

    fn attrs(&mut self) -> Vec<String> {
        let mut attrs = Vec::new();
        while let Tok::Attr(a) = self.peek().clone() {
            self.bump();
            self.skip_nl();
            attrs.push(a);
        }
        attrs
    }

    fn item(&mut self) -> PResult<Item> {
        let attrs = self.attrs();
        let line = self.line();
        let private = self.eat_kw("private");
        let (is_pub, vis) = self.visibility()?;
        let quals = self.quals()?;
        let kind = match self.peek().clone() {
            Tok::RawRust(s) => {
                self.bump();
                ItemKind::Raw(s)
            }
            Tok::Ident(k) => match k.as_str() {
                "use" => ItemKind::Use(self.use_decl(is_pub)?),
                "fn" => ItemKind::Fn(self.fn_decl()?),
                "async" if matches!(self.peek_ahead(1), Tok::Ident(s) if s == "test") => {
                    self.bump();
                    self.test_decl(true)?
                }
                "async" => ItemKind::Fn(self.fn_decl()?),
                "test" => self.test_decl(false)?,
                "struct" => ItemKind::Struct(self.struct_decl(false)?),
                "union" => ItemKind::Struct(self.struct_decl(true)?),
                "mod" => {
                    self.bump();
                    let name = self.ident()?;
                    let items = if self.at("{") {
                        Some(self.item_block()?)
                    } else {
                        None
                    };
                    ItemKind::Mod { name, items }
                }
                "enum" => ItemKind::Enum(self.enum_decl()?),
                "trait" => ItemKind::Trait(self.trait_decl()?),
                "impl" => ItemKind::Impl(self.impl_decl()?),
                "const" | "static" => self.const_decl()?,
                "type" => {
                    self.bump();
                    let name = self.ident()?;
                    let generics = self.generics()?;
                    let bounds = if self.eat(":") {
                        self.bounds()?
                    } else {
                        Vec::new()
                    };
                    let ty = if self.eat("=") {
                        Some(self.ty()?)
                    } else {
                        None
                    };
                    ItemKind::TypeAlias {
                        name,
                        generics,
                        bounds,
                        ty,
                    }
                }
                _ => {
                    return self.err(format!(
                        "expected `fn`, `struct`, `enum`, `use`, ... but found `{k}`"
                    ));
                }
            },
            _ => {
                return self.err(format!(
                    "expected an item (fn, struct, ...), found {}",
                    self.describe()
                ));
            }
        };
        Ok(Item {
            line,
            attrs,
            private,
            vis,
            quals,
            kind,
        })
    }

    /// `pub`, or `pub(crate)` / `pub(super)` / `pub(in path)`.
    fn visibility(&mut self) -> PResult<(bool, Option<String>)> {
        if !self.eat_kw("pub") {
            return Ok((false, None));
        }
        if !self.at("(") {
            return Ok((true, None));
        }
        self.bump();
        let mut inner = Vec::new();
        while !self.eat(")") {
            if self.peek() == &Tok::Eof {
                return self.err("missing `)` after `pub(`");
            }
            inner.push(tok_text(&self.bump().tok).replace('.', "::"));
        }
        Ok((
            true,
            Some(format!("pub({})", inner.join(" ").replace(" :: ", "::"))),
        ))
    }

    /// `const`, `async`, `unsafe` and `extern "ABI"` before `fn`, `impl` or `trait`.
    fn quals(&mut self) -> PResult<Quals> {
        let mut q = Quals::default();
        loop {
            let next = self.peek_ahead(1).clone();
            let next_is =
                |words: &[&str]| matches!(&next, Tok::Ident(s) if words.contains(&s.as_str()));
            if self.at_kw("const") && next_is(&["fn", "unsafe", "async", "extern"]) {
                self.bump();
                q.is_const = true;
            } else if self.at_kw("async") && next_is(&["unsafe", "extern"]) {
                self.bump();
                q.is_async = true;
            } else if self.at_kw("unsafe") && next_is(&["fn", "impl", "trait", "async", "extern"]) {
                self.bump();
                q.is_unsafe = true;
            } else if self.at_kw("extern") && matches!(next, Tok::Str(_)) {
                self.bump();
                if let Tok::Str(pieces) = self.bump().tok {
                    q.abi = pieces.iter().find_map(|p| match p {
                        Piece::Text(t) => Some(t.clone()),
                        Piece::Interp { .. } => None,
                    });
                }
            } else {
                return Ok(q);
            }
        }
    }

    fn test_decl(&mut self, is_async: bool) -> PResult<ItemKind> {
        self.expect_kw("test")?;
        let name = match self.peek().clone() {
            Tok::Str(pieces) => match pieces.as_slice() {
                [Piece::Text(t)] => t.clone(),
                _ => return self.err("test name must be a plain string"),
            },
            _ => return self.err("expected a test name string: test \"adds numbers\" { ... }"),
        };
        self.bump();
        Ok(ItemKind::Test {
            name,
            is_async,
            body: self.block()?,
        })
    }

    fn const_decl(&mut self) -> PResult<ItemKind> {
        let is_static = self.ident()? == "static";
        let mutable = is_static && self.eat_kw("mut");
        let name = self.ident()?;
        let ty = if self.eat(":") {
            Some(self.ty()?)
        } else {
            None
        };
        // a trait may declare a constant without a value
        let value = if self.eat("=") {
            self.skip_nl();
            Some(self.expr()?)
        } else {
            None
        };
        Ok(ItemKind::Const {
            name,
            ty,
            value,
            is_static,
            mutable,
        })
    }

    fn path_seg(&mut self) -> PResult<String> {
        self.ident()
    }

    fn use_decl(&mut self, is_pub: bool) -> PResult<UseDecl> {
        self.expect_kw("use")?;
        let mut path = vec![self.path_seg()?];
        while self.at(".") || self.at("::") {
            self.bump();
            if self.eat("*") {
                return Ok(UseDecl {
                    is_pub,
                    path,
                    tail: UseTail::Glob,
                });
            }
            if self.at("{") {
                self.bump();
                let group = self.nested(true, |p| {
                    let mut entries = Vec::new();
                    while !p.eat("}") {
                        let mut sub = vec![p.path_seg()?];
                        while p.eat(".") || p.eat("::") {
                            sub.push(p.path_seg()?);
                        }
                        let alias = if p.eat_kw("as") {
                            Some(p.ident()?)
                        } else {
                            None
                        };
                        entries.push((sub, alias));
                        if !p.eat(",") {
                            p.expect("}")?;
                            break;
                        }
                    }
                    Ok(entries)
                })?;
                return Ok(UseDecl {
                    is_pub,
                    path,
                    tail: UseTail::Group(group),
                });
            }
            path.push(self.path_seg()?);
        }
        let alias = if self.eat_kw("as") {
            Some(self.ident()?)
        } else {
            None
        };
        Ok(UseDecl {
            is_pub,
            path,
            tail: UseTail::Single(alias),
        })
    }

    fn fn_decl(&mut self) -> PResult<FnDecl> {
        let is_async = self.eat_kw("async");
        self.expect_kw("fn")?;
        let name = self.ident()?;
        let generics = self.generics()?;
        self.expect("(")?;
        let (self_param, self_type, params) = self.nested(true, |p| p.params())?;
        let ret = if self.eat("->") {
            if self.eat("!") {
                RetType::UnitResult
            } else {
                RetType::Type(self.ty()?)
            }
        } else {
            RetType::Unit
        };
        let where_clause = self.where_clause()?;
        let body = if self.at("{") {
            Some(self.block()?)
        } else {
            None
        };
        Ok(FnDecl {
            name,
            is_async,
            generics,
            self_param,
            self_type,
            params,
            ret,
            where_clause,
            body,
        })
    }

    fn params(&mut self) -> PResult<(SelfParam, Option<Type>, Vec<Param>)> {
        let mut self_param = SelfParam::None;
        let mut self_type = None;
        let mut params = Vec::new();
        let next_is_self = |p: &Self| matches!(p.peek_ahead(1), Tok::Ident(s) if s == "self");
        while !self.eat(")") {
            if self.eat_kw("self") {
                self_param = SelfParam::Ref;
                if self.eat(":") {
                    self_param = SelfParam::Own;
                    self_type = Some(self.ty()?);
                }
            } else if self.at_kw("mut") && next_is_self(self) {
                self.bump();
                self.bump();
                self_param = SelfParam::Mut;
            } else if self.at_kw("own") && next_is_self(self) {
                self.bump();
                self.bump();
                self_param = SelfParam::Own;
            } else if self.at("&") {
                // Rust spelling: `&self` / `&mut self`
                self.bump();
                self_param = if self.eat_kw("mut") {
                    SelfParam::Mut
                } else {
                    SelfParam::Ref
                };
                self.expect_kw("self")?;
            } else {
                let mode = if self.eat_kw("mut") {
                    ParamMode::Mut
                } else if self.eat_kw("ref") {
                    ParamMode::Ref
                } else if self.eat_kw("var") {
                    ParamMode::Var
                } else {
                    ParamMode::Owned
                };
                let pat = self.pattern_no_alt()?;
                self.expect(":")?;
                let ty = self.ty()?;
                params.push(Param { mode, pat, ty });
            }
            if !self.eat(",") {
                self.expect(")")?;
                break;
            }
        }
        Ok((self_param, self_type, params))
    }

    fn generics(&mut self) -> PResult<Generics> {
        if !self.at("<") {
            return Ok(Generics::default());
        }
        self.bump();
        let params = self.nested(true, |p| {
            let mut params = Vec::new();
            while !p.at_gt() {
                let gp = if let Tok::Lifetime(l) = p.peek().clone() {
                    p.bump();
                    let bounds = if p.eat(":") { p.bounds()? } else { Vec::new() };
                    GenericParam {
                        name: l,
                        bounds,
                        const_ty: None,
                        default: None,
                    }
                } else if p.eat_kw("const") {
                    let name = p.ident()?;
                    p.expect(":")?;
                    GenericParam {
                        name,
                        bounds: Vec::new(),
                        const_ty: Some(p.ty()?),
                        default: None,
                    }
                } else {
                    let name = p.ident()?;
                    let bounds = if p.eat(":") { p.bounds()? } else { Vec::new() };
                    let default = if p.eat("=") { Some(p.ty()?) } else { None };
                    GenericParam {
                        name,
                        bounds,
                        const_ty: None,
                        default,
                    }
                };
                params.push(gp);
                if !p.eat(",") {
                    break;
                }
            }
            p.expect_gt()?;
            Ok(params)
        })?;
        Ok(Generics { params })
    }

    fn bounds(&mut self) -> PResult<Vec<Bound>> {
        let mut out = Vec::new();
        loop {
            if let Tok::Lifetime(l) = self.peek().clone() {
                self.bump();
                out.push(Bound::Lifetime(l));
            } else if self.eat("?") {
                out.push(Bound::Maybe(self.ty()?));
            } else {
                out.push(Bound::Trait(self.ty()?));
            }
            if !self.eat("+") {
                return Ok(out);
            }
        }
    }

    fn where_clause(&mut self) -> PResult<Vec<(Type, Vec<Bound>)>> {
        if !self.eat_kw("where") {
            return Ok(Vec::new());
        }
        self.nested(true, |p| {
            let mut preds = Vec::new();
            while !p.at("{") && p.peek() != &Tok::Eof {
                let ty = p.ty()?;
                p.expect(":")?;
                preds.push((ty, p.bounds()?));
                if !p.eat(",") {
                    break;
                }
            }
            Ok(preds)
        })
    }

    /// Struct/enum member list body between `{` and `}`; calls `field` for
    /// non-method members.
    fn members(
        &mut self,
        mut field: impl FnMut(&mut Self, Vec<String>, bool, Option<String>, u32) -> PResult<()>,
    ) -> PResult<Vec<Item>> {
        self.expect("{")?;
        self.nested(false, |p| {
            let mut methods = Vec::new();
            p.skip_nl();
            while !p.eat("}") {
                if p.peek() == &Tok::Eof {
                    return p.err("missing `}`");
                }
                let attrs = p.attrs();
                if p.at("}") {
                    continue; // a doc comment after the last member
                }
                let line = p.line();
                let private = p.eat_kw("private");
                let (_, vis) = p.visibility()?;
                let quals = p.quals()?;
                if p.at_kw("fn") || p.at_kw("async") {
                    let f = p.fn_decl()?;
                    methods.push(Item {
                        line,
                        attrs,
                        private,
                        vis,
                        quals,
                        kind: ItemKind::Fn(f),
                    });
                    p.end_stmt()?;
                } else {
                    field(p, attrs, private, vis, line)?;
                    p.end_member()?;
                }
                p.skip_nl();
            }
            Ok(methods)
        })
    }

    fn struct_decl(&mut self, is_union: bool) -> PResult<StructDecl> {
        self.expect_kw(if is_union { "union" } else { "struct" })?;
        let name = self.ident()?;
        let generics = self.generics()?;
        let bare = |name, generics, fields| StructDecl {
            name,
            generics,
            fields,
            methods: Vec::new(),
            is_union,
            where_clause: Vec::new(),
        };
        if self.at("(") {
            self.bump();
            let tys = self.nested(true, |p| p.comma_list(")", |p| p.ty()))?;
            return Ok(bare(name, generics, Fields::Tuple(tys)));
        }
        let where_clause = self.where_clause()?;
        if !self.at("{") {
            return Ok(bare(name, generics, Fields::Unit));
        }
        let mut fields = Vec::new();
        let methods = self.members(|p, attrs, private, vis, line| {
            let name = p.ident()?;
            p.expect(":")?;
            let ty = p.ty()?;
            let default = if p.eat("=") { Some(p.expr()?) } else { None };
            fields.push(Field {
                line,
                attrs,
                private,
                vis,
                name,
                ty,
                default,
            });
            Ok(())
        })?;
        Ok(StructDecl {
            name,
            generics,
            fields: Fields::Named(fields),
            methods,
            is_union,
            where_clause,
        })
    }

    fn enum_decl(&mut self) -> PResult<EnumDecl> {
        self.expect_kw("enum")?;
        let name = self.ident()?;
        let generics = self.generics()?;
        let where_clause = self.where_clause()?;
        let mut variants = Vec::new();
        let methods = self.members(|p, attrs, _, _, line| {
            let name = p.ident()?;
            let fields = if p.at("(") {
                p.variant_fields()?
            } else {
                Fields::Unit
            };
            let discriminant = if p.eat("=") { Some(p.expr()?) } else { None };
            variants.push(Variant {
                line,
                attrs,
                name,
                fields,
                discriminant,
            });
            Ok(())
        })?;
        Ok(EnumDecl {
            name,
            generics,
            variants,
            methods,
            where_clause,
        })
    }

    /// `(int, str)` → tuple fields, `(x: int, y: int)` → named fields.
    fn variant_fields(&mut self) -> PResult<Fields> {
        self.expect("(")?;
        self.nested(true, |p| {
            let named = matches!(p.peek(), Tok::Ident(_)) && p.peek_ahead(1) == &Tok::P(":");
            if !named {
                return Ok(Fields::Tuple(p.comma_list(")", |p| {
                    let attrs = p.attrs();
                    let ty = p.ty()?;
                    Ok(if attrs.is_empty() {
                        ty
                    } else {
                        Type::Attributed(attrs, Box::new(ty))
                    })
                })?));
            }
            let fields = p.comma_list(")", |p| {
                let attrs = p.attrs();
                let line = p.line();
                let name = p.ident()?;
                p.expect(":")?;
                let ty = p.ty()?;
                let default = if p.eat("=") { Some(p.expr()?) } else { None };
                Ok(Field {
                    line,
                    attrs,
                    private: false,
                    vis: None,
                    name,
                    ty,
                    default,
                })
            })?;
            Ok(Fields::Named(fields))
        })
    }

    fn trait_decl(&mut self) -> PResult<TraitDecl> {
        self.expect_kw("trait")?;
        let name = self.ident()?;
        let generics = self.generics()?;
        let supertraits = if self.eat(":") {
            self.bounds()?
        } else {
            Vec::new()
        };
        let items = self.item_block()?;
        Ok(TraitDecl {
            name,
            generics,
            supertraits,
            items,
        })
    }

    fn impl_decl(&mut self) -> PResult<ImplDecl> {
        self.expect_kw("impl")?;
        let generics = self.generics()?;
        let first = self.ty()?;
        let (trait_, ty) = if self.eat_kw("for") {
            (Some(first), self.ty()?)
        } else {
            (None, first)
        };
        let where_clause = self.where_clause()?;
        let items = self.item_block()?;
        Ok(ImplDecl {
            generics,
            trait_,
            ty,
            where_clause,
            items,
        })
    }

    fn item_block(&mut self) -> PResult<Vec<Item>> {
        self.expect("{")?;
        self.nested(false, |p| {
            let mut items = Vec::new();
            p.skip_nl();
            while !p.eat("}") {
                if p.peek() == &Tok::Eof {
                    return p.err("missing `}`");
                }
                items.push(p.item()?);
                p.end_stmt()?;
                p.skip_nl();
            }
            Ok(items)
        })
    }

    /// Parses `elem, elem, ...` up to and including `close` (trailing comma ok).
    fn comma_list<T>(
        &mut self,
        close: &str,
        mut elem: impl FnMut(&mut Self) -> PResult<T>,
    ) -> PResult<Vec<T>> {
        let mut out = Vec::new();
        while !self.eat(close) {
            out.push(elem(self)?);
            if !self.eat(",") {
                self.expect(close)?;
                break;
            }
        }
        Ok(out)
    }

    // ---------- types ----------

    pub fn ty(&mut self) -> PResult<Type> {
        let mut t = self.ty_base()?;
        loop {
            if self.at("?") {
                self.bump();
                t = Type::Optional(Box::new(t));
            } else if self.at("!") {
                self.bump();
                t = Type::Fallible(Box::new(t));
            } else {
                return Ok(t);
            }
        }
    }

    fn ty_base(&mut self) -> PResult<Type> {
        match self.peek().clone() {
            Tok::P("(") => {
                self.bump();
                self.nested(true, |p| {
                    let mut tys = Vec::new();
                    let mut trailing = false;
                    while !p.eat(")") {
                        tys.push(p.ty()?);
                        trailing = p.eat(",");
                        if !trailing {
                            p.expect(")")?;
                            break;
                        }
                    }
                    Ok(if tys.len() == 1 && !trailing {
                        tys.remove(0)
                    } else {
                        Type::Tuple(tys)
                    })
                })
            }
            Tok::P("[") => {
                self.bump();
                self.nested(true, |p| {
                    let inner = Box::new(p.ty()?);
                    if p.eat(";") {
                        let mut len = String::new();
                        while !p.at("]") && p.peek() != &Tok::Eof {
                            len.push_str(&tok_text(&p.bump().tok));
                        }
                        p.expect("]")?;
                        return Ok(Type::Array(inner, len));
                    }
                    p.expect("]")?;
                    Ok(Type::Slice(inner))
                })
            }
            Tok::P("&") | Tok::P("&&") => {
                let double = self.bump().tok == Tok::P("&&");
                let lifetime = match self.peek().clone() {
                    Tok::Lifetime(l) => {
                        self.bump();
                        Some(l)
                    }
                    _ => None,
                };
                let mutable = self.eat_kw("mut");
                let inner = Box::new(self.ty_base()?);
                let r = Type::Ref {
                    mutable,
                    lifetime,
                    inner,
                };
                Ok(if double {
                    Type::Ref {
                        mutable: false,
                        lifetime: None,
                        inner: Box::new(r),
                    }
                } else {
                    r
                })
            }
            Tok::P("!") => {
                self.bump();
                Ok(Type::Never)
            }
            Tok::P("*") => {
                self.bump();
                let mutable = self.eat_kw("mut");
                if !mutable {
                    self.expect_kw("const")?;
                }
                Ok(Type::RawPtr {
                    mutable,
                    inner: Box::new(self.ty_base()?),
                })
            }
            Tok::Ident(k) if k == "_" => {
                self.bump();
                Ok(Type::Infer)
            }
            Tok::Ident(k) if k == "fn" => {
                self.bump();
                self.expect("(")?;
                let params = self.nested(true, |p| p.comma_list(")", |p| p.ty()))?;
                let ret = if self.eat("->") {
                    Some(Box::new(self.ty()?))
                } else {
                    None
                };
                Ok(Type::Fn { params, ret })
            }
            Tok::Ident(k) if k == "impl" || k == "dyn" => {
                self.bump();
                let b = self.bounds()?;
                Ok(if k == "impl" {
                    Type::Impl(b)
                } else {
                    Type::Dyn(b)
                })
            }
            Tok::Ident(_) => {
                let mut path = vec![self.ident()?];
                while (self.at("::") || self.at(".")) && matches!(self.peek_ahead(1), Tok::Ident(_))
                {
                    self.bump();
                    path.push(self.ident()?);
                }
                let last = path.last().map(String::as_str).unwrap_or("");
                if matches!(last, "Fn" | "FnMut" | "FnOnce") && self.at("(") {
                    let name = path.join("::");
                    self.bump();
                    let params = self.nested(true, |p| p.comma_list(")", |p| p.ty()))?;
                    let ret = if self.eat("->") {
                        Some(Box::new(self.ty()?))
                    } else {
                        None
                    };
                    return Ok(Type::FnTrait { name, params, ret });
                }
                let args = if self.at("<") {
                    self.bump();
                    self.nested(true, |p| p.generic_args(true))?
                } else if self.at("[") {
                    self.bump();
                    self.nested(true, |p| p.generic_args(false))?
                } else {
                    Vec::new()
                };
                Ok(Type::Named { path, args })
            }
            _ => self.err(format!("expected a type, found {}", self.describe())),
        }
    }

    /// Generic arguments after `<` (angle) or `[`, including the closer.
    pub fn generic_args(&mut self, angle: bool) -> PResult<Vec<Type>> {
        let mut args = Vec::new();
        loop {
            if (angle && self.at_gt()) || (!angle && self.at("]")) {
                break;
            }
            if let Tok::Lifetime(l) = self.peek().clone() {
                self.bump();
                args.push(Type::Named {
                    path: vec![l],
                    args: Vec::new(),
                });
            } else if matches!(self.peek(), Tok::Ident(_)) && self.peek_ahead(1) == &Tok::P("=") {
                // associated type binding: `Iterator<Item = int>`
                let name = self.ident()?;
                self.bump();
                let ty = self.ty()?;
                args.push(Type::Named {
                    path: vec![format!("{name} =")],
                    args: vec![ty],
                });
            } else {
                args.push(self.ty()?);
            }
            if !self.eat(",") {
                break;
            }
        }
        if angle {
            self.expect_gt()?
        } else {
            self.expect("]")?
        }
        Ok(args)
    }

    // ---------- patterns ----------

    fn pattern(&mut self) -> PResult<Pattern> {
        self.eat("|");
        let first = self.pattern_no_alt()?;
        if !self.at("|") {
            return Ok(first);
        }
        let mut alts = vec![first];
        while self.eat("|") {
            alts.push(self.pattern_no_alt()?);
        }
        Ok(Pattern::Or(alts))
    }

    fn pattern_no_alt(&mut self) -> PResult<Pattern> {
        let line = self.line();
        match self.peek().clone() {
            Tok::Ident(s) if s == "_" => {
                self.bump();
                Ok(Pattern::Wild)
            }
            Tok::P("..") => {
                self.bump();
                Ok(Pattern::Rest)
            }
            Tok::P("(") => {
                self.bump();
                self.nested(true, |p| {
                    let mut pats = Vec::new();
                    let mut trailing = false;
                    while !p.eat(")") {
                        pats.push(p.pattern()?);
                        trailing = p.eat(",");
                        if !trailing {
                            p.expect(")")?;
                            break;
                        }
                    }
                    Ok(if pats.len() == 1 && !trailing {
                        pats.remove(0)
                    } else {
                        Pattern::Tuple(pats)
                    })
                })
            }
            Tok::P("[") => {
                self.bump();
                let pats = self.nested(true, |p| p.comma_list("]", |p| p.pattern()))?;
                Ok(Pattern::Slice(pats))
            }
            Tok::P("&") => {
                self.bump();
                let mutable = self.eat_kw("mut");
                Ok(Pattern::Ref {
                    mutable,
                    inner: Box::new(self.pattern_no_alt()?),
                })
            }
            Tok::P("-") | Tok::Int(_) | Tok::Float(_) | Tok::Str(_) | Tok::Verbatim(_) => {
                let lo = self.lit_pattern_expr(line)?;
                self.range_pattern(Some(lo))
            }
            Tok::Ident(s) if s == "true" || s == "false" => {
                self.bump();
                let e = self.new_expr(line, ExprKind::Bool(s == "true"));
                Ok(Pattern::Lit(Box::new(e)))
            }
            Tok::Ident(s) if s == "ref" || s == "mut" => {
                let by_ref = self.eat_kw("ref");
                let mutable = self.eat_kw("mut");
                let name = self.ident()?;
                let sub = if self.eat("@") {
                    Some(Box::new(self.pattern_no_alt()?))
                } else {
                    None
                };
                Ok(Pattern::Bind {
                    name,
                    mutable,
                    by_ref,
                    sub,
                })
            }
            Tok::Ident(_) => {
                let mut path = vec![self.ident()?];
                while (self.at(".") || self.at("::")) && matches!(self.peek_ahead(1), Tok::Ident(_))
                {
                    self.bump();
                    path.push(self.ident()?);
                }
                if self.at("(") {
                    self.bump();
                    let args = self.nested(true, |p| {
                        p.comma_list(")", |p| {
                            let named = matches!(p.peek(), Tok::Ident(_))
                                && p.peek_ahead(1) == &Tok::P(":");
                            let name = if named {
                                let n = p.ident()?;
                                p.bump();
                                Some(n)
                            } else {
                                None
                            };
                            Ok(PatArg {
                                name,
                                pat: p.pattern()?,
                            })
                        })
                    })?;
                    return Ok(Pattern::TupleStruct { path, args });
                }
                let lower =
                    path.len() == 1 && path[0].starts_with(|c: char| c.is_lowercase() || c == '_');
                if lower {
                    let name = path.remove(0);
                    let sub = if self.eat("@") {
                        Some(Box::new(self.pattern_no_alt()?))
                    } else {
                        None
                    };
                    return Ok(Pattern::Bind {
                        name,
                        mutable: false,
                        by_ref: false,
                        sub,
                    });
                }
                Ok(Pattern::Path(path))
            }
            _ => self.err(format!("expected a pattern, found {}", self.describe())),
        }
    }

    fn lit_pattern_expr(&mut self, line: u32) -> PResult<Expr> {
        let neg = self.eat("-");
        let kind = match self.bump().tok {
            Tok::Int(s) => ExprKind::Int(if neg { format!("-{s}") } else { s }),
            Tok::Float(s) => ExprKind::Float(if neg { format!("-{s}") } else { s }),
            Tok::Str(pieces) if !neg => match pieces.as_slice() {
                [Piece::Text(t)] => ExprKind::Str(vec![StrPart::Text(t.clone())]),
                _ => return self.err("patterns can't contain {interpolation}"),
            },
            Tok::Verbatim(v) if !neg => ExprKind::Verbatim(v),
            _ => return self.err("expected a literal pattern"),
        };
        Ok(self.new_expr(line, kind))
    }

    fn range_pattern(&mut self, lo: Option<Expr>) -> PResult<Pattern> {
        let inclusive = self.at("..=");
        if !inclusive && !self.at("..") {
            return Ok(Pattern::Lit(Box::new(lo.expect("literal pattern"))));
        }
        self.bump();
        let line = self.line();
        let hi = if matches!(
            self.peek(),
            Tok::P("-") | Tok::Int(_) | Tok::Float(_) | Tok::Verbatim(_)
        ) {
            Some(Box::new(self.lit_pattern_expr(line)?))
        } else {
            None
        };
        Ok(Pattern::Range {
            lo: lo.map(Box::new),
            hi,
            inclusive,
        })
    }
}

/// Source-ish text of a token, used where Rust syntax is passed through.
pub fn tok_text(t: &Tok) -> String {
    match t {
        Tok::Ident(s) | Tok::Lifetime(s) | Tok::Int(s) | Tok::Float(s) | Tok::Verbatim(s) => {
            s.clone()
        }
        Tok::P(p) => (*p).to_string(),
        Tok::Macro { name, body } => format!("{name}!{body}"),
        Tok::Str(pieces) => {
            let mut s = String::from("\"");
            for p in pieces {
                if let Piece::Text(t) = p {
                    s.push_str(t);
                }
            }
            s.push('"');
            s
        }
        Tok::RawRust(s) => s.clone(),
        Tok::Attr(a) => format!("#[{a}]"),
        Tok::Newline => "\n".into(),
        Tok::Eof => String::new(),
    }
}

/// Binding powers for infix operators (higher binds tighter).
fn infix(t: &Tok) -> Option<(u8, Option<BinOp>)> {
    use BinOp::*;
    let (bp, op) = match t {
        Tok::P("..") | Tok::P("..=") => (1, None),
        Tok::P("||") => (3, Some(Or)),
        Tok::Ident(s) if s == "or" => (3, Some(Or)),
        Tok::P("&&") => (5, Some(And)),
        Tok::Ident(s) if s == "and" => (5, Some(And)),
        Tok::P("==") => (7, Some(Eq)),
        Tok::P("!=") => (7, Some(Ne)),
        Tok::P("<") => (7, Some(Lt)),
        Tok::P("<=") => (7, Some(Le)),
        Tok::P(">") => (7, Some(Gt)),
        Tok::P(">=") => (7, Some(Ge)),
        Tok::P("|") => (9, Some(BitOr)),
        Tok::P("^") => (11, Some(BitXor)),
        Tok::P("&") => (13, Some(BitAnd)),
        Tok::P("<<") => (15, Some(Shl)),
        Tok::P(">>") => (15, Some(Shr)),
        Tok::P("+") => (17, Some(Add)),
        Tok::P("-") => (17, Some(Sub)),
        Tok::P("*") => (19, Some(Mul)),
        Tok::P("/") => (19, Some(Div)),
        Tok::P("%") => (19, Some(Rem)),
        Tok::Ident(s) if s == "as" => (21, None),
        _ => return None,
    };
    Some((bp, op))
}

fn assign_op(t: &Tok) -> Option<Option<BinOp>> {
    use BinOp::*;
    Some(match t {
        Tok::P("=") => None,
        Tok::P("+=") => Some(Add),
        Tok::P("-=") => Some(Sub),
        Tok::P("*=") => Some(Mul),
        Tok::P("/=") => Some(Div),
        Tok::P("%=") => Some(Rem),
        Tok::P("^=") => Some(BitXor),
        Tok::P("&=") => Some(BitAnd),
        Tok::P("|=") => Some(BitOr),
        Tok::P("<<=") => Some(Shl),
        Tok::P(">>=") => Some(Shr),
        _ => return None,
    })
}

/// A line starting with one of these continues the previous expression.
fn continues_line(t: &Tok) -> bool {
    matches!(t, Tok::P("&&") | Tok::P("||") | Tok::P("+"))
        || matches!(t, Tok::Ident(s) if s == "and" || s == "or")
}

const NOT_EXPR_START: [&str; 9] = [
    "else", "in", "as", "and", "or", "fn", "struct", "enum", "impl",
];

impl<'a> Parser<'a> {
    // ---------- statements ----------

    pub fn block(&mut self) -> PResult<Block> {
        let line = self.line();
        self.expect("{")?;
        self.nested(false, |p| {
            let mut stmts = Vec::new();
            p.skip_nl();
            while !p.at("}") {
                if p.peek() == &Tok::Eof {
                    return p.err(format!("missing `}}` for the block opened on line {line}"));
                }
                stmts.push(p.stmt()?);
                p.skip_nl();
            }
            p.bump();
            Ok(Block { stmts })
        })
    }

    fn stmt(&mut self) -> PResult<Stmt> {
        // attributes on a statement are kept; doc comments there are dropped
        let stmt_attrs: Vec<String> =
            if matches!(self.peek(), Tok::Attr(_)) && !self.attrs_precede_item() {
                self.attrs()
                    .into_iter()
                    .filter(|a| !a.starts_with("doc"))
                    .collect()
            } else {
                Vec::new()
            };
        let line = self.line();
        let is_item = match self.peek() {
            Tok::Attr(_) => true,
            Tok::Ident(k) if ITEM_KWS.contains(&k.as_str()) => true,
            Tok::Ident(k) if k == "async" => {
                matches!(self.peek_ahead(1), Tok::Ident(s) if s == "fn")
            }
            _ => self.special_item_at(0),
        };
        let mut kind = if is_item {
            StmtKind::Item(Box::new(self.item()?))
        } else {
            match self.peek().clone() {
                Tok::RawRust(s) => {
                    self.bump();
                    StmtKind::Raw(s)
                }
                // a block on its own line is an inner scope, not a map literal
                Tok::P("{") => {
                    let block_line = self.line();
                    let b = self.block()?;
                    StmtKind::Expr {
                        expr: self.new_expr(block_line, ExprKind::Block(b)),
                        semi: false,
                    }
                }
                Tok::Ident(k) if k == "let" || k == "var" => {
                    self.bump();
                    let mutable = k == "var" || self.eat_kw("mut");
                    let pat = self.pattern()?;
                    let ty = if self.eat(":") {
                        Some(self.ty()?)
                    } else {
                        None
                    };
                    let init = if self.eat("=") {
                        self.skip_nl();
                        Some(self.expr()?)
                    } else {
                        None
                    };
                    let els = if self.eat_kw("else") {
                        Some(self.block()?)
                    } else {
                        None
                    };
                    StmtKind::Let {
                        mutable,
                        pat,
                        ty,
                        init,
                        els,
                    }
                }
                _ => {
                    let expr = self.expr()?;
                    match assign_op(self.peek()) {
                        Some(op) => {
                            self.bump();
                            self.skip_nl();
                            StmtKind::Assign {
                                op,
                                target: expr,
                                value: self.expr()?,
                            }
                        }
                        None => StmtKind::Expr { expr, semi: false },
                    }
                }
            }
        };
        let semi = self.end_stmt()?;
        if let StmtKind::Expr { semi: s, .. } = &mut kind {
            *s = semi;
        }
        Ok(Stmt {
            line,
            attrs: stmt_attrs,
            kind,
        })
    }

    // ---------- expressions ----------

    pub fn expr(&mut self) -> PResult<Expr> {
        self.expr_bp(0)
    }

    fn expr_no_brace(&mut self) -> PResult<Expr> {
        let saved = std::mem::replace(&mut self.no_brace, true);
        let r = self.expr();
        self.no_brace = saved;
        r
    }

    fn can_start_expr(&self) -> bool {
        match self.peek() {
            Tok::P(p) => {
                matches!(
                    *p,
                    "(" | "[" | "-" | "!" | "*" | "&" | "&&" | "|" | "||" | ".."
                ) || (*p == "{" && !self.no_brace)
            }
            Tok::Ident(s) => !NOT_EXPR_START.contains(&s.as_str()),
            Tok::Newline | Tok::Eof | Tok::Attr(_) => false,
            _ => true,
        }
    }

    fn expr_bp(&mut self, min: u8) -> PResult<Expr> {
        let mut lhs = self.prefix()?;
        loop {
            if self.toks[self.pos].tok == Tok::Newline && continues_line(self.peek_past_nl()) {
                self.skip_nl();
            }
            let Some((bp, op)) = infix(self.peek()) else {
                break;
            };
            if bp < min {
                break;
            }
            let line = lhs.line;
            let t = self.bump().tok;
            match (t, op) {
                (Tok::Ident(s), None) if s == "as" => {
                    let ty = self.ty()?;
                    lhs = self.new_expr(line, ExprKind::Cast(Box::new(lhs), ty));
                }
                (Tok::P(r), None) => {
                    let inclusive = r == "..=";
                    let hi = if self.can_start_expr() {
                        Some(Box::new(self.expr_bp(bp + 1)?))
                    } else {
                        None
                    };
                    lhs = self.new_expr(
                        line,
                        ExprKind::Range {
                            lo: Some(Box::new(lhs)),
                            hi,
                            inclusive,
                        },
                    );
                }
                (_, Some(op)) => {
                    self.skip_nl();
                    let rhs = self.expr_bp(bp + 1)?;
                    lhs = self.new_expr(line, ExprKind::Binary(op, Box::new(lhs), Box::new(rhs)));
                }
                _ => unreachable!("infix table is consistent"),
            }
        }
        Ok(lhs)
    }

    fn prefix(&mut self) -> PResult<Expr> {
        let line = self.line();
        let un = |p: &mut Self, op: UnOp| -> PResult<Expr> {
            let e = p.prefix()?;
            Ok(p.new_expr(line, ExprKind::Unary(op, Box::new(e))))
        };
        match self.peek().clone() {
            Tok::P("-") => {
                self.bump();
                un(self, UnOp::Neg)
            }
            Tok::P("!") => {
                self.bump();
                un(self, UnOp::Not)
            }
            Tok::Ident(s) if s == "not" => {
                self.bump();
                un(self, UnOp::Not)
            }
            Tok::P("*") => {
                self.bump();
                un(self, UnOp::Deref)
            }
            Tok::P("&") => {
                self.bump();
                let raw = self.at_kw("raw")
                    && matches!(self.peek_ahead(1), Tok::Ident(s) if s == "const" || s == "mut");
                if raw {
                    self.bump();
                    let op = if self.eat_kw("mut") {
                        UnOp::RawMut
                    } else {
                        self.bump();
                        UnOp::RawConst
                    };
                    return un(self, op);
                }
                let op = if self.eat_kw("mut") {
                    UnOp::RefMut
                } else {
                    UnOp::Ref
                };
                un(self, op)
            }
            Tok::P("&&") => {
                self.bump();
                let inner = un(self, UnOp::Ref)?;
                Ok(self.new_expr(line, ExprKind::Unary(UnOp::Ref, Box::new(inner))))
            }
            Tok::P("..") | Tok::P("..=") => {
                let inclusive = self.bump().tok == Tok::P("..=");
                let hi = if self.can_start_expr() {
                    Some(Box::new(self.expr_bp(2)?))
                } else {
                    None
                };
                Ok(self.new_expr(
                    line,
                    ExprKind::Range {
                        lo: None,
                        hi,
                        inclusive,
                    },
                ))
            }
            _ => {
                let e = self.primary()?;
                self.postfix(e)
            }
        }
    }

    fn postfix(&mut self, mut e: Expr) -> PResult<Expr> {
        loop {
            if self.toks[self.pos].tok == Tok::Newline && self.peek_past_nl() == &Tok::P(".") {
                self.skip_nl();
            }
            let line = e.line;
            match self.peek().clone() {
                Tok::P(".") => {
                    self.bump();
                    match self.bump().tok {
                        Tok::Ident(n) if n == "await" => {
                            e = self.new_expr(line, ExprKind::Await(Box::new(e)))
                        }
                        Tok::Ident(name) => {
                            let turbofish = if self.at("::") && self.peek_ahead(1) == &Tok::P("<") {
                                self.bump();
                                self.bump();
                                self.nested(true, |p| p.generic_args(true))?
                            } else {
                                Vec::new()
                            };
                            if self.at("(") {
                                let args = self.args()?;
                                e = self.new_expr(
                                    line,
                                    ExprKind::MethodCall {
                                        recv: Box::new(e),
                                        name,
                                        turbofish,
                                        args,
                                    },
                                );
                            } else {
                                e = self.new_expr(line, ExprKind::Field(Box::new(e), name));
                            }
                        }
                        Tok::Int(n) => e = self.new_expr(line, ExprKind::Field(Box::new(e), n)),
                        Tok::Macro { name, body } => {
                            let Some(prefix) = path_text(&e) else {
                                return self.err("macro must follow a path");
                            };
                            e = self.new_expr(
                                line,
                                ExprKind::Macro {
                                    path: format!("{prefix}::{name}"),
                                    body,
                                },
                            );
                        }
                        _ => return self.err("expected a field or method name after `.`"),
                    }
                }
                Tok::P("::") => {
                    self.bump();
                    let mut segs = match &e.kind {
                        ExprKind::Ident(n) => vec![n.clone()],
                        ExprKind::Path(s, targs) if targs.is_empty() => s.clone(),
                        _ => return self.err("`::` must follow a name"),
                    };
                    match self.bump().tok {
                        Tok::P("<") => {
                            let targs = self.nested(true, |p| p.generic_args(true))?;
                            e = self.new_expr(line, ExprKind::Path(segs, targs));
                        }
                        Tok::Ident(n) => {
                            segs.push(n);
                            e = self.new_expr(line, ExprKind::Path(segs, Vec::new()));
                        }
                        Tok::Macro { name, body } => {
                            e = self.new_expr(
                                line,
                                ExprKind::Macro {
                                    path: format!("{}::{name}", segs.join("::")),
                                    body,
                                },
                            );
                        }
                        _ => return self.err("expected a name after `::`"),
                    }
                }
                Tok::P("(") => {
                    let args = self.args()?;
                    e = self.new_expr(
                        line,
                        ExprKind::Call {
                            callee: Box::new(e),
                            args,
                        },
                    );
                }
                Tok::P("[") => {
                    self.bump();
                    let idx = self.nested(true, |p| {
                        let i = p.expr()?;
                        p.expect("]")?;
                        Ok(i)
                    })?;
                    e = self.new_expr(line, ExprKind::Index(Box::new(e), Box::new(idx)));
                }
                Tok::P("?") => {
                    self.bump();
                    e = self.new_expr(line, ExprKind::Try(Box::new(e)));
                }
                _ => return Ok(e),
            }
        }
    }

    /// `<Dog as Animal>.name` → the Rust path `<Dog as Animal>::name`.
    fn qualified_path(&mut self) -> PResult<ExprKind> {
        self.expect("<")?;
        let mut parts = Vec::new();
        let mut depth = 0i32;
        loop {
            match self.peek() {
                Tok::P("<") => depth += 1,
                Tok::P(">") if depth == 0 => {
                    self.bump();
                    break;
                }
                Tok::P(">") => depth -= 1,
                Tok::P(">>") => depth -= 2,
                Tok::Eof | Tok::Newline => return self.err("missing `>` in a qualified path"),
                _ => {}
            }
            let text = tok_text(&self.bump().tok);
            parts.push(match text.as_str() {
                "int" => "i64".into(),
                "float" => "f64".into(),
                "str" => "String".into(),
                "byte" => "u8".into(),
                "." => "::".into(),
                _ => text,
            });
        }
        let head = format!("<{}>", parts.join(" ").replace(" :: ", "::"));
        if !(self.eat(".") || self.eat("::")) {
            return self.err("expected `.name` after `<Type as Trait>`");
        }
        let name = self.ident()?;
        Ok(ExprKind::Path(vec![head, name], Vec::new()))
    }

    fn args(&mut self) -> PResult<Vec<Arg>> {
        self.expect("(")?;
        self.nested(true, |p| {
            p.comma_list(")", |p| {
                if p.at("..") && matches!(p.peek_ahead(1), Tok::P(")" | ",")) {
                    let line = p.line();
                    p.bump();
                    let full = ExprKind::Range {
                        lo: None,
                        hi: None,
                        inclusive: false,
                    };
                    return Ok(Arg {
                        name: None,
                        mode: ArgMode::Plain,
                        value: p.new_expr(line, full),
                    });
                }
                if p.eat("..") {
                    return Ok(Arg {
                        name: None,
                        mode: ArgMode::Spread,
                        value: p.expr()?,
                    });
                }
                let named = matches!(p.peek(), Tok::Ident(_)) && p.peek_ahead(1) == &Tok::P(":");
                let name = if named {
                    let n = p.ident()?;
                    p.bump();
                    Some(n)
                } else {
                    None
                };
                let mode = if p.at_kw("ref") && !matches!(p.peek_ahead(1), Tok::P("," | ")")) {
                    p.bump();
                    ArgMode::Ref
                } else if p.at_kw("mut") {
                    p.bump();
                    ArgMode::Mut
                } else {
                    ArgMode::Plain
                };
                Ok(Arg {
                    name,
                    mode,
                    value: p.expr()?,
                })
            })
        })
    }

    fn primary(&mut self) -> PResult<Expr> {
        let line = self.line();
        let kind = match self.peek().clone() {
            Tok::P("<") => self.qualified_path()?,
            Tok::Int(s) => {
                self.bump();
                ExprKind::Int(s)
            }
            Tok::Float(s) => {
                self.bump();
                ExprKind::Float(s)
            }
            Tok::Verbatim(s) => {
                self.bump();
                ExprKind::Verbatim(s)
            }
            Tok::Str(pieces) => {
                self.bump();
                ExprKind::Str(self.str_parts(pieces)?)
            }
            Tok::Macro { name, body } => {
                self.bump();
                ExprKind::Macro { path: name, body }
            }
            Tok::RawRust(code) => {
                self.bump();
                ExprKind::Raw(code)
            }
            Tok::Lifetime(label) if self.peek_ahead(1) == &Tok::P(":") => {
                self.bump();
                self.bump();
                return match self.peek() {
                    Tok::Ident(k) if k == "while" => self.while_expr(Some(label)),
                    Tok::Ident(k) if k == "for" => self.for_expr(Some(label)),
                    Tok::Ident(k) if k == "loop" => self.loop_expr(Some(label)),
                    Tok::P("{") => {
                        let body = self.block()?;
                        Ok(self.new_expr(line, ExprKind::Labeled { label, body }))
                    }
                    _ => self.err("a label must be followed by `loop`, `while`, `for` or a block"),
                };
            }
            Tok::P("|") | Tok::P("||") => return self.closure(false, false),
            Tok::P("(") => {
                self.bump();
                return self.nested(true, |p| {
                    if p.eat(")") {
                        return Ok(p.new_expr(line, ExprKind::Unit));
                    }
                    let first = p.expr()?;
                    if p.eat(")") {
                        return Ok(first);
                    }
                    p.expect(",")?;
                    let mut items = vec![first];
                    items.extend(p.comma_list(")", |p| p.expr())?);
                    Ok(p.new_expr(line, ExprKind::Tuple(items)))
                });
            }
            Tok::P("[") => {
                self.bump();
                return self.nested(true, |p| {
                    if p.eat("]") {
                        return Ok(p.new_expr(line, ExprKind::List(Vec::new())));
                    }
                    let first = p.expr()?;
                    if p.eat(";") {
                        let n = p.expr()?;
                        p.expect("]")?;
                        return Ok(
                            p.new_expr(line, ExprKind::ListRepeat(Box::new(first), Box::new(n)))
                        );
                    }
                    let mut items = vec![first];
                    if p.eat(",") {
                        items.extend(p.comma_list("]", |p| p.expr())?);
                    } else {
                        p.expect("]")?;
                    }
                    Ok(p.new_expr(line, ExprKind::List(items)))
                });
            }
            Tok::P("{") if !self.no_brace => {
                // `{k: v}` is a map literal; anything else is a block whose last line is its value
                if !self.map_ahead() {
                    let b = self.block()?;
                    return Ok(self.new_expr(line, ExprKind::Block(b)));
                }
                self.bump();
                return self.nested(true, |p| {
                    let entries = p.comma_list("}", |p| {
                        let k = p.expr()?;
                        p.expect(":")?;
                        Ok((k, p.expr()?))
                    })?;
                    Ok(p.new_expr(line, ExprKind::Map(entries)))
                });
            }
            Tok::Ident(k) => match k.as_str() {
                "true" | "false" => {
                    self.bump();
                    ExprKind::Bool(k == "true")
                }
                "if" => return self.if_expr(),
                "match" => return self.match_expr(),
                "while" => return self.while_expr(None),
                "for" => return self.for_expr(None),
                "loop" => return self.loop_expr(None),
                "move" => {
                    self.bump();
                    if self.at_kw("async") {
                        return self.async_block(true);
                    }
                    return self.closure(true, false);
                }
                "async" if matches!(self.peek_ahead(1), Tok::P("|") | Tok::P("||")) => {
                    self.bump();
                    return self.closure(false, true);
                }
                "async"
                    if matches!(self.peek_ahead(1), Tok::Ident(s) if s == "move")
                        && matches!(self.peek_ahead(2), Tok::P("|") | Tok::P("||")) =>
                {
                    self.bump();
                    self.bump();
                    return self.closure(true, true);
                }
                "async" => return self.async_block(false),
                "unsafe" if matches!(self.peek_ahead(1), Tok::P("{")) => {
                    self.bump();
                    let b = self.block()?;
                    return Ok(self.new_expr(line, ExprKind::Unsafe(b)));
                }
                "return" => {
                    self.bump();
                    ExprKind::Return(if self.can_start_expr() {
                        Some(Box::new(self.expr()?))
                    } else {
                        None
                    })
                }
                "break" => {
                    self.bump();
                    let label = match self.peek().clone() {
                        Tok::Lifetime(l) => {
                            self.bump();
                            Some(l)
                        }
                        _ => None,
                    };
                    let value = if self.can_start_expr() {
                        Some(Box::new(self.expr()?))
                    } else {
                        None
                    };
                    ExprKind::Break { label, value }
                }
                "continue" => {
                    self.bump();
                    match self.peek().clone() {
                        Tok::Lifetime(l) => {
                            self.bump();
                            ExprKind::Continue(Some(l))
                        }
                        _ => ExprKind::Continue(None),
                    }
                }
                _ => {
                    self.bump();
                    ExprKind::Ident(k)
                }
            },
            _ => return self.err(format!("expected an expression, found {}", self.describe())),
        };
        Ok(self.new_expr(line, kind))
    }

    fn str_parts(&mut self, pieces: Vec<Piece>) -> PResult<Vec<StrPart>> {
        let mut parts = Vec::new();
        for piece in pieces {
            match piece {
                Piece::Text(t) => parts.push(StrPart::Text(t)),
                Piece::Interp { src, spec, line } => {
                    let mut toks = lex(&src).map_err(|e| ParseError {
                        line,
                        col: e.col,
                        msg: e.msg,
                    })?;
                    toks.retain(|t| t.tok != Tok::Newline);
                    for t in &mut toks {
                        t.line = line;
                    }
                    let mut sub = Parser {
                        toks,
                        pos: 0,
                        nl: vec![true],
                        ids: &mut *self.ids,
                        no_brace: false,
                    };
                    let expr = sub.expr()?;
                    if sub.peek() != &Tok::Eof {
                        return sub.err(format!("unexpected {} inside {{…}}", sub.describe()));
                    }
                    parts.push(StrPart::Interp {
                        expr: Box::new(expr),
                        spec,
                    });
                }
            }
        }
        Ok(parts)
    }

    /// At a `{` in expression position: is it a map literal (`{}`, `{k: v}`)?
    fn map_ahead(&self) -> bool {
        let mut i = self.idx() + 1;
        while self.toks[i].tok == Tok::Newline {
            i += 1;
        }
        match &self.toks[i].tok {
            Tok::P("}") => return true,
            Tok::RawRust(_) => return false,
            Tok::Ident(k)
                if matches!(
                    k.as_str(),
                    "let"
                        | "var"
                        | "return"
                        | "break"
                        | "continue"
                        | "for"
                        | "while"
                        | "loop"
                        | "if"
                        | "match"
                        | "fn"
                        | "use"
                        | "const"
                ) =>
            {
                return false;
            }
            _ => {}
        }
        let mut depth = 0i32;
        loop {
            match &self.toks[i].tok {
                Tok::Eof => return false,
                Tok::P("(" | "[" | "{") => depth += 1,
                Tok::P(")" | "]") => depth -= 1,
                Tok::P("}") if depth == 0 => return false,
                Tok::P("}") => depth -= 1,
                Tok::P(":") if depth == 0 => return true,
                Tok::Newline | Tok::P(";") if depth == 0 => return false,
                _ => {}
            }
            i += 1;
        }
    }

    fn closure(&mut self, is_move: bool, is_async: bool) -> PResult<Expr> {
        let line = self.line();
        let params = if self.eat("||") {
            Vec::new()
        } else {
            self.expect("|")?;
            self.nested(true, |p| {
                p.comma_list("|", |p| {
                    let pat = p.pattern_no_alt()?;
                    let ty = if p.eat(":") { Some(p.ty()?) } else { None };
                    Ok((pat, ty))
                })
            })?
        };
        let ret = if self.eat("->") {
            Some(self.ty()?)
        } else {
            None
        };
        let body = if self.at("{") {
            let b = self.block()?;
            self.new_expr(line, ExprKind::Block(b))
        } else {
            self.expr()?
        };
        Ok(self.new_expr(
            line,
            ExprKind::Closure {
                is_async,
                is_move,
                params,
                ret,
                body: Box::new(body),
            },
        ))
    }

    fn async_block(&mut self, is_move: bool) -> PResult<Expr> {
        let line = self.line();
        self.expect_kw("async")?;
        let is_move = is_move || self.eat_kw("move");
        let body = self.block()?;
        Ok(self.new_expr(line, ExprKind::Async { is_move, body }))
    }

    /// An `if`/`while` condition: an expression, `let pat = value`, or a chain of
    /// them joined with `&&` / `and` (`let Some(x) = a && x > 3`).
    fn cond(&mut self) -> PResult<Cond> {
        if !self.cond_has_let() {
            return Ok(Cond::Expr(self.expr_no_brace()?));
        }
        let mut parts = Vec::new();
        loop {
            if self.eat_kw("let") {
                let pat = self.pattern()?;
                self.expect("=")?;
                parts.push(Cond::Let(pat, self.chain_operand()?));
            } else {
                parts.push(Cond::Expr(self.chain_operand()?));
            }
            if !(self.eat("&&") || self.eat_kw("and")) {
                break;
            }
        }
        Ok(if parts.len() == 1 {
            parts.remove(0)
        } else {
            Cond::Chain(parts)
        })
    }

    /// Is there a `let` in the condition, before the `{` of the body?
    fn cond_has_let(&self) -> bool {
        let mut depth = 0i32;
        let mut i = self.idx();
        loop {
            match &self.toks[i].tok {
                Tok::Eof => return false,
                Tok::P("(" | "[") => depth += 1,
                Tok::P(")" | "]") => depth -= 1,
                Tok::P("{") if depth <= 0 => return false,
                Tok::Ident(k) if k == "let" && depth == 0 => return true,
                _ => {}
            }
            i += 1;
        }
    }

    /// One part of a condition chain: stops before `&&`, `and`, `||` and `or`.
    fn chain_operand(&mut self) -> PResult<Expr> {
        let saved = std::mem::replace(&mut self.no_brace, true);
        let r = self.expr_bp(6);
        self.no_brace = saved;
        r
    }

    fn if_expr(&mut self) -> PResult<Expr> {
        let line = self.line();
        self.expect_kw("if")?;
        let cond = Box::new(self.cond()?);
        let then = self.block()?;
        let mut els = None;
        if matches!(self.peek_past_nl(), Tok::Ident(k) if k == "else") {
            self.skip_nl();
            self.bump();
            els = Some(Box::new(if self.at_kw("if") {
                self.if_expr()?
            } else {
                let l = self.line();
                let b = self.block()?;
                self.new_expr(l, ExprKind::Block(b))
            }));
        }
        Ok(self.new_expr(line, ExprKind::If { cond, then, els }))
    }

    fn match_expr(&mut self) -> PResult<Expr> {
        let line = self.line();
        self.expect_kw("match")?;
        let scrut = Box::new(self.expr_no_brace()?);
        self.expect("{")?;
        let arms = self.nested(false, |p| {
            let mut arms = Vec::new();
            p.skip_nl();
            while !p.eat("}") {
                if p.peek() == &Tok::Eof {
                    return p.err(format!("missing `}}` for the match on line {line}"));
                }
                let arm_line = p.line();
                let pat = p.pattern()?;
                let guard = if p.eat_kw("if") {
                    Some(p.expr()?)
                } else {
                    None
                };
                p.expect("=>")?;
                p.skip_nl();
                let body = if p.at("{") {
                    let l = p.line();
                    let b = p.block()?;
                    p.new_expr(l, ExprKind::Block(b))
                } else {
                    let l = p.line();
                    let e = p.expr()?;
                    match assign_op(p.peek()) {
                        Some(op) => {
                            p.bump();
                            p.skip_nl();
                            let kind = StmtKind::Assign {
                                op,
                                target: e,
                                value: p.expr()?,
                            };
                            let stmt = Stmt {
                                line: l,
                                attrs: Vec::new(),
                                kind,
                            };
                            p.new_expr(l, ExprKind::Block(Block { stmts: vec![stmt] }))
                        }
                        None => e,
                    }
                };
                arms.push(Arm {
                    line: arm_line,
                    pat,
                    guard,
                    body,
                });
                p.eat(",");
                p.skip_nl();
            }
            Ok(arms)
        })?;
        Ok(self.new_expr(line, ExprKind::Match { scrut, arms }))
    }

    fn while_expr(&mut self, label: Option<String>) -> PResult<Expr> {
        let line = self.line();
        self.expect_kw("while")?;
        let cond = Box::new(self.cond()?);
        let body = self.block()?;
        Ok(self.new_expr(line, ExprKind::While { label, cond, body }))
    }

    fn for_expr(&mut self, label: Option<String>) -> PResult<Expr> {
        let line = self.line();
        self.expect_kw("for")?;
        let pat = self.pattern()?;
        self.expect_kw("in")?;
        let iter = Box::new(self.expr_no_brace()?);
        let body = self.block()?;
        Ok(self.new_expr(
            line,
            ExprKind::For {
                label,
                pat,
                iter,
                body,
            },
        ))
    }

    fn loop_expr(&mut self, label: Option<String>) -> PResult<Expr> {
        let line = self.line();
        self.expect_kw("loop")?;
        let body = self.block()?;
        Ok(self.new_expr(line, ExprKind::Loop { label, body }))
    }
}

/// `a.b.c` / `a::b` as a `::` path string, for macro calls like `serde_json.json!(..)`.
fn path_text(e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::Ident(n) => Some(n.clone()),
        ExprKind::Path(segs, t) if t.is_empty() => Some(segs.join("::")),
        ExprKind::Field(base, n) => Some(format!("{}::{n}", path_text(base)?)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(src: &str) -> File {
        let mut ids = 0;
        match parse_file(src, &mut ids) {
            Ok(f) => f,
            Err(e) => panic!("{}:{}: {}", e.line, e.col, e.msg),
        }
    }

    #[test]
    fn newline_rules() {
        let f = parse(
            "fn f() -> int {\n  let x = 1 +\n    2\n  let y = [1,\n 2]\n  x\n    .max(3)\n}\n",
        );
        let ItemKind::Fn(f) = &f.items[0].kind else {
            panic!()
        };
        assert_eq!(f.body.as_ref().map(|b| b.stmts.len()), Some(3));
    }

    #[test]
    fn struct_with_methods_and_defaults() {
        let f = parse(
            "struct User {\n  name: str\n  age: int = 0\n  fn greet(self) -> str { \"hi {self.name}\" }\n}\n",
        );
        let ItemKind::Struct(s) = &f.items[0].kind else {
            panic!()
        };
        assert_eq!(s.methods.len(), 1);
        let Fields::Named(fields) = &s.fields else {
            panic!()
        };
        assert!(fields[1].default.is_some());
    }

    #[test]
    fn match_if_else_and_closures() {
        parse(
            "fn f(x: int?) {\n  match x {\n    Some(n) if n > 1 => print(n)\n    _ => {}\n  }\n  if a {\n  }\n  else if b { } else { }\n  let g = |a, b| a + b\n}\n",
        );
    }

    #[test]
    fn errors_point_at_line() {
        let mut ids = 0;
        let e = parse_file("fn f() {\n  let = 3\n}\n", &mut ids)
            .err()
            .map(|e| e.line);
        assert_eq!(e, Some(2));
    }
}
