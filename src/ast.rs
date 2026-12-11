//! Syntax tree for RT. Kept close to the surface syntax; all Rust-specific
//! decisions (clones, borrows, type names) are made in `codegen`.

pub type Line = u32;

#[derive(Debug, Clone)]
pub struct File {
    /// `#![...]` attributes for the whole file.
    pub inner_attrs: Vec<String>,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone)]
pub struct Item {
    pub line: Line,
    pub attrs: Vec<String>,
    pub private: bool,
    /// `pub(crate)`, `pub(super)`...: replaces the default `pub`.
    pub vis: Option<String>,
    pub quals: Quals,
    pub kind: ItemKind,
}

/// Qualifiers before `fn`, `impl` or `trait`: `const`, `async`, `unsafe`, `extern "C"`.
#[derive(Debug, Clone, Default)]
pub struct Quals {
    pub is_const: bool,
    pub is_async: bool,
    pub is_unsafe: bool,
    pub abi: Option<String>,
}

#[derive(Debug, Clone)]
pub enum ItemKind {
    Use(UseDecl),
    Fn(FnDecl),
    Struct(StructDecl),
    Enum(EnumDecl),
    Trait(TraitDecl),
    Impl(ImplDecl),
    Const {
        name: String,
        ty: Option<Type>,
        /// `None` for a trait's `const N: int`
        value: Option<Expr>,
        is_static: bool,
        /// `static mut`
        mutable: bool,
    },
    TypeAlias {
        name: String,
        generics: Generics,
        /// `type Item: Display` in a trait
        bounds: Vec<Bound>,
        /// `None` for a trait's `type Item`
        ty: Option<Type>,
    },
    /// `mod name { ... }` written inline, or `mod name` for a file (`None`)
    Mod {
        name: String,
        items: Option<Vec<Item>>,
    },
    Test {
        name: String,
        is_async: bool,
        body: Block,
    },
    Raw(String),
}

#[derive(Debug, Clone)]
pub struct UseDecl {
    pub is_pub: bool,
    pub path: Vec<String>,
    pub tail: UseTail,
}

#[derive(Debug, Clone)]
pub enum UseTail {
    /// `use a.b.c` / `use a.b.c as d`
    Single(Option<String>),
    /// `use a.b.*`
    Glob,
    /// `use a.b.{c, d.e as f}`
    Group(Vec<(Vec<String>, Option<String>)>),
}

#[derive(Debug, Clone)]
pub struct FnDecl {
    pub name: String,
    pub is_async: bool,
    pub generics: Generics,
    pub self_param: SelfParam,
    /// `self: Box<Self>`
    pub self_type: Option<Type>,
    pub params: Vec<Param>,
    pub ret: RetType,
    pub where_clause: Vec<(Type, Vec<Bound>)>,
    /// `None` for a trait method without a default body.
    pub body: Option<Block>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SelfParam {
    None,
    /// `self` → `&self`
    Ref,
    /// `mut self` → `&mut self`
    Mut,
    /// `own self` → `self`
    Own,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParamMode {
    /// `x: T` → owned value; callers clone unless it is their last use.
    Owned,
    /// `var x: T` → owned and mutable inside the function.
    Var,
    /// `mut x: T` → `&mut T` (in-out). Callers write `f(mut x)`.
    Mut,
    /// `ref x: T` → `&T` (read-only borrow). Callers write `f(ref x)`.
    Ref,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub mode: ParamMode,
    pub pat: Pattern,
    pub ty: Type,
}

#[derive(Debug, Clone)]
pub enum RetType {
    Unit,
    /// `-> !`: returns nothing but may fail → `anyhow::Result<()>`.
    UnitResult,
    Type(Type),
}

#[derive(Debug, Clone, Default)]
pub struct Generics {
    pub params: Vec<GenericParam>,
}

#[derive(Debug, Clone)]
pub struct GenericParam {
    /// Includes the leading `'` for lifetimes.
    pub name: String,
    pub bounds: Vec<Bound>,
    /// `const N: usize` → the type.
    pub const_ty: Option<Type>,
    /// `T = Default`
    pub default: Option<Type>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Bound {
    Lifetime(String),
    /// `?Sized`
    Maybe(Type),
    Trait(Type),
}

#[derive(Debug, Clone)]
pub struct StructDecl {
    pub name: String,
    pub generics: Generics,
    pub fields: Fields,
    pub methods: Vec<Item>,
    /// `union` instead of `struct`
    pub is_union: bool,
    pub where_clause: Vec<(Type, Vec<Bound>)>,
}

#[derive(Debug, Clone)]
pub enum Fields {
    Named(Vec<Field>),
    Tuple(Vec<Type>),
    Unit,
}

#[derive(Debug, Clone)]
pub struct Field {
    pub line: Line,
    pub attrs: Vec<String>,
    pub private: bool,
    /// `pub(crate)` and friends
    pub vis: Option<String>,
    pub name: String,
    pub ty: Type,
    pub default: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct EnumDecl {
    pub name: String,
    pub generics: Generics,
    pub variants: Vec<Variant>,
    pub methods: Vec<Item>,
    pub where_clause: Vec<(Type, Vec<Bound>)>,
}

#[derive(Debug, Clone)]
pub struct Variant {
    pub line: Line,
    pub attrs: Vec<String>,
    pub name: String,
    pub fields: Fields,
    pub discriminant: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct TraitDecl {
    pub name: String,
    pub generics: Generics,
    pub supertraits: Vec<Bound>,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone)]
pub struct ImplDecl {
    pub generics: Generics,
    pub trait_: Option<Type>,
    pub ty: Type,
    pub where_clause: Vec<(Type, Vec<Bound>)>,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    /// `int`, `str`, `list[T]`, `Vec<T>`, `a::b::C<T>`, `T`.
    Named {
        path: Vec<String>,
        args: Vec<Type>,
    },
    Ref {
        mutable: bool,
        lifetime: Option<String>,
        inner: Box<Type>,
    },
    Tuple(Vec<Type>),
    Slice(Box<Type>),
    /// `[T; N]` with `N` kept as source text.
    Array(Box<Type>, String),
    /// `T?` → `Option<T>`
    Optional(Box<Type>),
    /// `T!` → `anyhow::Result<T>`
    Fallible(Box<Type>),
    /// `fn(A, B) -> R`
    Fn {
        params: Vec<Type>,
        ret: Option<Box<Type>>,
    },
    /// `Fn(A) -> R` / `FnMut` / `FnOnce` used as a trait bound.
    FnTrait {
        name: String,
        params: Vec<Type>,
        ret: Option<Box<Type>>,
    },
    Impl(Vec<Bound>),
    Dyn(Vec<Bound>),
    /// `#[from] io.Error` inside a tuple variant
    Attributed(Vec<String>, Box<Type>),
    /// `*const T` / `*mut T`
    RawPtr {
        mutable: bool,
        inner: Box<Type>,
    },
    Infer,
    Never,
}

impl Type {
    pub fn named(name: &str) -> Type {
        Type::Named {
            path: vec![name.to_string()],
            args: Vec::new(),
        }
    }

    /// The single-segment name of a `Named` type, if it is one.
    pub fn simple_name(&self) -> Option<&str> {
        match self {
            Type::Named { path, .. } if path.len() == 1 => Some(&path[0]),
            Type::Named { path, .. } => path.last().map(String::as_str),
            _ => None,
        }
    }

    pub fn args(&self) -> &[Type] {
        match self {
            Type::Named { args, .. } => args,
            _ => &[],
        }
    }
}

#[derive(Debug, Clone)]
pub enum Pattern {
    Wild,
    Rest,
    Bind {
        name: String,
        mutable: bool,
        by_ref: bool,
        sub: Option<Box<Pattern>>,
    },
    Lit(Box<Expr>),
    Range {
        lo: Option<Box<Expr>>,
        hi: Option<Box<Expr>>,
        inclusive: bool,
    },
    Tuple(Vec<Pattern>),
    Path(Vec<String>),
    TupleStruct {
        path: Vec<String>,
        args: Vec<PatArg>,
    },
    Slice(Vec<Pattern>),
    Ref {
        mutable: bool,
        inner: Box<Pattern>,
    },
    Or(Vec<Pattern>),
}

#[derive(Debug, Clone)]
pub struct PatArg {
    pub name: Option<String>,
    pub pat: Pattern,
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub id: u32,
    pub line: Line,
    pub kind: ExprKind,
}

#[derive(Debug, Clone)]
pub enum StrPart {
    Text(String),
    Interp {
        expr: Box<Expr>,
        spec: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    Int(String),
    Float(String),
    Bool(bool),
    Str(Vec<StrPart>),
    Verbatim(String),
    Ident(String),
    /// Explicit `a::b::c` path, optionally with a turbofish on the last segment.
    Path(Vec<String>, Vec<Type>),
    Unit,
    Tuple(Vec<Expr>),
    List(Vec<Expr>),
    ListRepeat(Box<Expr>, Box<Expr>),
    Map(Vec<(Expr, Expr)>),
    Call {
        callee: Box<Expr>,
        args: Vec<Arg>,
    },
    MethodCall {
        recv: Box<Expr>,
        name: String,
        turbofish: Vec<Type>,
        args: Vec<Arg>,
    },
    Field(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Cast(Box<Expr>, Type),
    Range {
        lo: Option<Box<Expr>>,
        hi: Option<Box<Expr>>,
        inclusive: bool,
    },
    Try(Box<Expr>),
    Await(Box<Expr>),
    Closure {
        is_async: bool,
        is_move: bool,
        params: Vec<(Pattern, Option<Type>)>,
        ret: Option<Type>,
        body: Box<Expr>,
    },
    Block(Block),
    /// `unsafe { ... }`
    Unsafe(Block),
    /// `'label: { ... }`
    Labeled {
        label: String,
        body: Block,
    },
    Async {
        is_move: bool,
        body: Block,
    },
    If {
        cond: Box<Cond>,
        then: Block,
        els: Option<Box<Expr>>,
    },
    Match {
        scrut: Box<Expr>,
        arms: Vec<Arm>,
    },
    While {
        label: Option<String>,
        cond: Box<Cond>,
        body: Block,
    },
    For {
        label: Option<String>,
        pat: Pattern,
        iter: Box<Expr>,
        body: Block,
    },
    Loop {
        label: Option<String>,
        body: Block,
    },
    Break {
        label: Option<String>,
        value: Option<Box<Expr>>,
    },
    Continue(Option<String>),
    Return(Option<Box<Expr>>),
    /// `path!(...)` passed through verbatim.
    Macro {
        path: String,
        body: String,
    },
    /// `rust { ... }` used as a value: inline Rust, emitted as a block.
    Raw(String),
}

#[derive(Debug, Clone)]
pub enum Cond {
    Expr(Expr),
    Let(Pattern, Expr),
    /// `let Some(x) = a && x > 3`
    Chain(Vec<Cond>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ArgMode {
    Plain,
    /// `ref x` → `&x`
    Ref,
    /// `mut x` → `&mut x`
    Mut,
    /// `..base` in a struct literal
    Spread,
}

#[derive(Debug, Clone)]
pub struct Arg {
    pub name: Option<String>,
    pub mode: ArgMode,
    pub value: Expr,
}

#[derive(Debug, Clone)]
pub struct Arm {
    pub line: Line,
    pub pat: Pattern,
    pub guard: Option<Expr>,
    pub body: Expr,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnOp {
    Neg,
    Not,
    Deref,
    Ref,
    RefMut,
    /// `&raw const x`
    RawConst,
    /// `&raw mut x`
    RawMut,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl BinOp {
    pub fn rust(self) -> &'static str {
        use BinOp::*;
        match self {
            Add => "+",
            Sub => "-",
            Mul => "*",
            Div => "/",
            Rem => "%",
            And => "&&",
            Or => "||",
            BitAnd => "&",
            BitOr => "|",
            BitXor => "^",
            Shl => "<<",
            Shr => ">>",
            Eq => "==",
            Ne => "!=",
            Lt => "<",
            Le => "<=",
            Gt => ">",
            Ge => ">=",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Block {
    pub stmts: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub line: Line,
    /// `@allow(...)` written above the statement
    pub attrs: Vec<String>,
    pub kind: StmtKind,
}

#[derive(Debug, Clone)]
pub enum StmtKind {
    Let {
        mutable: bool,
        pat: Pattern,
        ty: Option<Type>,
        init: Option<Expr>,
        els: Option<Block>,
    },
    /// `x = v`, `x += v` (`op` is the compound operator).
    Assign {
        op: Option<BinOp>,
        target: Expr,
        value: Expr,
    },
    /// `semi` records an explicit `;`, which discards the value even in tail position.
    Expr {
        expr: Expr,
        semi: bool,
    },
    Item(Box<Item>),
    Raw(String),
}
