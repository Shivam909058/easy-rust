//! Tokenizer for RT source. Newlines are real tokens because RT has no semicolons.

/// One piece of a string literal: plain text (Rust escapes kept, braces unescaped)
/// or an interpolated `{expr}` / `{expr:spec}`.
#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    Text(String),
    Interp {
        src: String,
        spec: Option<String>,
        line: u32,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    Lifetime(String),
    Int(String),
    Float(String),
    Str(Vec<Piece>),
    /// Raw strings, byte strings and char literals: copied to Rust untouched.
    Verbatim(String),
    /// `name!(...)`: the body (with delimiters) is passed through to Rust untouched.
    Macro {
        name: String,
        body: String,
    },
    /// `rust { ... }`: inline Rust, emitted as-is.
    RawRust(String),
    /// `@derive(Debug)` / `#[derive(Debug)]` → attribute body without `#[ ]`.
    Attr(String),
    P(&'static str),
    Newline,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub tok: Tok,
    pub line: u32,
    pub col: u32,
}

#[derive(Debug)]
pub struct LexError {
    pub line: u32,
    pub col: u32,
    pub msg: String,
}

// Longest first, so "..=" wins over "..".
const PUNCTS: [&str; 50] = [
    "..=", "<<=", ">>=", "::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "*=",
    "/=", "%=", "^=", "&=", "|=", "<<", ">>", "..", "+", "-", "*", "/", "%", "^", "!", "&", "|",
    "=", "<", ">", ".", ",", ";", ":", "?", "#", "(", ")", "[", "]", "{", "}", "~", "$", "@",
];

pub fn lex(src: &str) -> Result<Vec<Token>, LexError> {
    let mut lx = Lexer {
        s: src.chars().collect(),
        i: 0,
        line: 1,
        col: 1,
        out: Vec::new(),
        ret_type: false,
    };
    lx.run()?;
    Ok(lx.out)
}

struct Lexer {
    s: Vec<char>,
    i: usize,
    line: u32,
    col: u32,
    out: Vec<Token>,
    /// True between `->` and the next `{`/newline: there `int! {` is a fallible
    /// return type followed by a body, not a macro call.
    ret_type: bool,
}

impl Lexer {
    fn peek(&self, k: usize) -> char {
        self.s.get(self.i + k).copied().unwrap_or('\0')
    }

    fn eof(&self) -> bool {
        self.i >= self.s.len()
    }

    fn bump(&mut self) -> char {
        let c = self.peek(0);
        self.i += 1;
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        c
    }

    fn err<T>(&self, msg: impl Into<String>) -> Result<T, LexError> {
        Err(LexError {
            line: self.line,
            col: self.col,
            msg: msg.into(),
        })
    }

    fn push(&mut self, tok: Tok, line: u32, col: u32) {
        match tok {
            Tok::P("->") => self.ret_type = true,
            Tok::P("{") | Tok::Newline => self.ret_type = false,
            _ => {}
        }
        self.out.push(Token { tok, line, col });
    }

    fn last_is(&self, f: impl Fn(&Tok) -> bool) -> bool {
        self.out.last().is_some_and(|t| f(&t.tok))
    }

    fn run(&mut self) -> Result<(), LexError> {
        while !self.eof() {
            let (line, col) = (self.line, self.col);
            let c = self.peek(0);
            match c {
                '\n' => {
                    self.bump();
                    if !self.out.is_empty() && !self.last_is(|t| *t == Tok::Newline) {
                        self.push(Tok::Newline, line, col);
                    }
                }
                c if c.is_whitespace() => {
                    self.bump();
                }
                '/' if self.peek(1) == '/' && self.peek(2) == '/' && self.peek(3) != '/' => {
                    // `/// text` documents the next item: it becomes #[doc = "text"]
                    for _ in 0..3 {
                        self.bump();
                    }
                    if self.peek(0) == ' ' {
                        self.bump();
                    }
                    let mut text = String::new();
                    while !self.eof() && self.peek(0) != '\n' {
                        text.push(self.bump());
                    }
                    let escaped = text.trim_end().replace('\\', "\\\\").replace('"', "\\\"");
                    self.push(Tok::Attr(format!("doc = \"{escaped}\"")), line, col);
                }
                '/' if self.peek(1) == '/' => {
                    while !self.eof() && self.peek(0) != '\n' {
                        self.bump();
                    }
                }
                '/' if self.peek(1) == '*' => self.block_comment()?,
                '"' => {
                    let t = self.string()?;
                    self.push(t, line, col);
                }
                'r' if self.peek(1) == '"'
                    || (self.peek(1) == '#' && matches!(self.peek(2), '"' | '#')) =>
                {
                    let t = self.raw_string(1)?;
                    self.push(Tok::Verbatim(t), line, col);
                }
                'b' if self.peek(1) == 'r' && matches!(self.peek(2), '"' | '#') => {
                    let t = self.raw_string(2)?;
                    self.push(Tok::Verbatim(t), line, col);
                }
                'b' if self.peek(1) == '"' || self.peek(1) == '\'' => {
                    self.bump();
                    let q = self.peek(0);
                    let t = format!("b{}", self.quoted(q)?);
                    self.push(Tok::Verbatim(t), line, col);
                }
                '\'' => {
                    let t = self.char_or_lifetime()?;
                    self.push(t, line, col);
                }
                // `name @ pattern`: an attribute never has a space after `@`
                '@' if !(self.peek(1) == '_' || self.peek(1).is_alphabetic()) => {
                    self.bump();
                    self.push(Tok::P("@"), line, col);
                }
                '@' => {
                    self.bump();
                    let t = self.attr()?;
                    self.push(Tok::Attr(t), line, col);
                }
                '#' if self.peek(1) == '!' && self.peek(2) == '[' => {
                    // `#![...]` applies to the whole file
                    self.bump();
                    self.bump();
                    let body = self.delimited()?;
                    self.push(
                        Tok::Attr(format!("!{}", body[1..body.len() - 1].trim())),
                        line,
                        col,
                    );
                }
                '#' if self.peek(1) == '[' => {
                    self.bump();
                    let body = self.delimited()?;
                    self.push(
                        Tok::Attr(body[1..body.len() - 1].trim().to_string()),
                        line,
                        col,
                    );
                }
                c if c.is_ascii_digit() => {
                    let t = self.number();
                    self.push(t, line, col);
                }
                c if c == '_' || c.is_alphabetic() => self.ident(line, col)?,
                _ => {
                    let Some(p) = PUNCTS
                        .iter()
                        .find(|p| p.chars().enumerate().all(|(k, pc)| self.peek(k) == pc))
                    else {
                        return self.err(format!("unexpected character '{c}'"));
                    };
                    for _ in 0..p.len() {
                        self.bump();
                    }
                    self.push(Tok::P(p), line, col);
                }
            }
        }
        let (line, col) = (self.line, self.col);
        if !self.out.is_empty() && !self.last_is(|t| *t == Tok::Newline) {
            self.push(Tok::Newline, line, col);
        }
        self.push(Tok::Eof, line, col);
        Ok(())
    }

    fn block_comment(&mut self) -> Result<(), LexError> {
        let mut depth = 0;
        loop {
            if self.eof() {
                return self.err("unterminated /* comment");
            }
            if self.peek(0) == '/' && self.peek(1) == '*' {
                depth += 1;
                self.bump();
            } else if self.peek(0) == '*' && self.peek(1) == '/' {
                depth -= 1;
                self.bump();
                if depth == 0 {
                    self.bump();
                    return Ok(());
                }
            }
            self.bump();
        }
    }

    /// At `extern` or `unsafe`: does an `[unsafe] extern "ABI" { ... }` block follow?
    fn extern_block_ahead(&self, word: &str) -> bool {
        let skip = |mut k: usize| {
            while matches!(self.peek(k), ' ' | '\t' | '\n' | '\r') {
                k += 1;
            }
            k
        };
        let mut k = 0;
        if word == "unsafe" {
            k = skip(k);
            if !"extern"
                .chars()
                .enumerate()
                .all(|(i, c)| self.peek(k + i) == c)
            {
                return false;
            }
            k += "extern".len();
        }
        k = skip(k);
        if self.peek(k) != '"' {
            return false;
        }
        k += 1;
        while self.peek(k) != '"' {
            if matches!(self.peek(k), '\0' | '\n') {
                return false;
            }
            k += 1;
        }
        self.peek(skip(k + 1)) == '{'
    }

    fn ident(&mut self, line: u32, col: u32) -> Result<(), LexError> {
        let mut s = String::new();
        while self.peek(0) == '_' || self.peek(0).is_alphanumeric() {
            s.push(self.bump());
        }
        // `macro_rules! name { ... }` and `extern "C" { ... }` are Rust, kept as written
        if s == "macro_rules" && self.peek(0) == '!' {
            self.bump();
            while matches!(self.peek(0), ' ' | '\t') {
                self.bump();
            }
            let mut name = String::new();
            while self.peek(0) == '_' || self.peek(0).is_alphanumeric() {
                name.push(self.bump());
            }
            while matches!(self.peek(0), ' ' | '\t') {
                self.bump();
            }
            let body = self.delimited()?;
            let semi = if body.starts_with('{') { "" } else { ";" };
            self.push(
                Tok::RawRust(format!("macro_rules! {name} {body}{semi}")),
                line,
                col,
            );
            return Ok(());
        }
        if (s == "extern" || s == "unsafe") && self.extern_block_ahead(&s) {
            while self.peek(0) != '"' {
                self.bump();
            }
            let abi = self.quoted('"')?;
            while self.peek(0) != '{' {
                self.bump();
            }
            let body = self.delimited()?;
            self.push(
                Tok::RawRust(format!("unsafe extern {abi} {body}")),
                line,
                col,
            );
            return Ok(());
        }
        let after_spaces = |lx: &Lexer, from: usize| {
            let mut k = from;
            while matches!(lx.peek(k), ' ' | '\t') {
                k += 1;
            }
            k
        };
        if self.peek(0) == '!' && self.peek(1) != '=' && !self.ret_type {
            let k = after_spaces(self, 1);
            if matches!(self.peek(k), '(' | '[' | '{') {
                for _ in 0..k {
                    self.bump();
                }
                let body = self.delimited()?;
                self.push(Tok::Macro { name: s, body }, line, col);
                return Ok(());
            }
        }
        if s == "rust" && self.peek(after_spaces(self, 0)) == '{' {
            while matches!(self.peek(0), ' ' | '\t') {
                self.bump();
            }
            let body = self.delimited()?;
            self.push(Tok::RawRust(body[1..body.len() - 1].to_string()), line, col);
            return Ok(());
        }
        self.push(Tok::Ident(s), line, col);
        Ok(())
    }

    fn number(&mut self) -> Tok {
        let mut s = String::new();
        let after_dot = self.last_is(|t| *t == Tok::P("."));
        if self.peek(0) == '0'
            && matches!(self.peek(1), 'x' | 'o' | 'b')
            && self.peek(2).is_ascii_hexdigit()
        {
            s.push(self.bump());
            s.push(self.bump());
            while self.peek(0).is_ascii_alphanumeric() || self.peek(0) == '_' {
                s.push(self.bump());
            }
            return Tok::Int(s);
        }
        let digits = |lx: &mut Lexer, s: &mut String| {
            while lx.peek(0).is_ascii_digit() || lx.peek(0) == '_' {
                s.push(lx.bump());
            }
        };
        digits(self, &mut s);
        if after_dot {
            return Tok::Int(s); // tuple field: `pair.0.1`
        }
        let mut float = false;
        if self.peek(0) == '.' && self.peek(1).is_ascii_digit() {
            float = true;
            s.push(self.bump());
            digits(self, &mut s);
        }
        let exp_sign = matches!(self.peek(1), '+' | '-') && self.peek(2).is_ascii_digit();
        if matches!(self.peek(0), 'e' | 'E') && (self.peek(1).is_ascii_digit() || exp_sign) {
            float = true;
            s.push(self.bump());
            if exp_sign {
                s.push(self.bump());
            }
            digits(self, &mut s);
        }
        if self.peek(0).is_ascii_alphabetic() {
            let start = s.len();
            while self.peek(0).is_ascii_alphanumeric() {
                s.push(self.bump());
            }
            float |= s[start..].starts_with('f');
        }
        if float { Tok::Float(s) } else { Tok::Int(s) }
    }

    /// `"..."` with `{expr}` interpolation. `{{` / `}}` are literal braces.
    fn string(&mut self) -> Result<Tok, LexError> {
        self.bump();
        let mut pieces = Vec::new();
        let mut text = String::new();
        loop {
            if self.eof() {
                return self.err("unterminated string");
            }
            match self.bump() {
                '"' => break,
                '\\' => {
                    text.push('\\');
                    let n = self.bump();
                    text.push(n);
                    if n == 'u' && self.peek(0) == '{' {
                        while !self.eof() && self.peek(0) != '}' {
                            text.push(self.bump());
                        }
                        text.push(self.bump());
                    }
                }
                '{' if self.peek(0) == '{' => {
                    self.bump();
                    text.push('{');
                }
                '}' if self.peek(0) == '}' => {
                    self.bump();
                    text.push('}');
                }
                '{' => {
                    if !text.is_empty() {
                        pieces.push(Piece::Text(std::mem::take(&mut text)));
                    }
                    let line = self.line;
                    let src = self.interp_src()?;
                    let (src, spec) = split_spec(&src);
                    if src.trim().is_empty() {
                        return self.err("empty {} in string; write {{ for a literal brace");
                    }
                    pieces.push(Piece::Interp { src, spec, line });
                }
                '}' => return self.err("single '}' in string; write '}}' for a literal brace"),
                c => text.push(c),
            }
        }
        if !text.is_empty() || pieces.is_empty() {
            pieces.push(Piece::Text(text));
        }
        Ok(Tok::Str(pieces))
    }

    fn interp_src(&mut self) -> Result<String, LexError> {
        let mut depth = 0usize;
        let mut s = String::new();
        loop {
            if self.eof() || self.peek(0) == '\n' {
                return self.err("unterminated {…} inside string");
            }
            match self.peek(0) {
                '}' if depth == 0 => {
                    self.bump();
                    return Ok(s);
                }
                '{' | '(' | '[' => depth += 1,
                '}' | ')' | ']' => depth -= 1,
                '"' => {
                    s.push_str(&self.quoted('"')?);
                    continue;
                }
                _ => {}
            }
            s.push(self.bump());
        }
    }

    /// Consumes a `"..."` or `'...'` literal verbatim (escapes untouched).
    fn quoted(&mut self, q: char) -> Result<String, LexError> {
        let mut s = String::from(self.bump());
        loop {
            if self.eof() {
                return self.err("unterminated literal");
            }
            let c = self.bump();
            s.push(c);
            if c == '\\' {
                s.push(self.bump());
            } else if c == q {
                return Ok(s);
            }
        }
    }

    /// `r"..."`, `r#"..."#`, `br"..."`: `prefix` is the number of letters before the hashes.
    fn raw_string(&mut self, prefix: usize) -> Result<String, LexError> {
        let mut s = String::new();
        for _ in 0..prefix {
            s.push(self.bump());
        }
        let mut hashes = 0;
        while self.peek(0) == '#' {
            hashes += 1;
            s.push(self.bump());
        }
        if self.peek(0) != '"' {
            return self.err("malformed raw string");
        }
        s.push(self.bump());
        loop {
            if self.eof() {
                return self.err("unterminated raw string");
            }
            let c = self.bump();
            s.push(c);
            if c == '"' && (0..hashes).all(|k| self.peek(k) == '#') {
                for _ in 0..hashes {
                    s.push(self.bump());
                }
                return Ok(s);
            }
        }
    }

    fn char_or_lifetime(&mut self) -> Result<Tok, LexError> {
        let is_char = self.peek(1) == '\\' || (self.peek(1) != '\'' && self.peek(2) == '\'');
        if is_char {
            return Ok(Tok::Verbatim(self.quoted('\'')?));
        }
        let mut s = String::from(self.bump());
        while self.peek(0) == '_' || self.peek(0).is_alphanumeric() {
            s.push(self.bump());
        }
        if s.len() == 1 {
            return self.err("stray ' (char literals look like 'a')");
        }
        Ok(Tok::Lifetime(s))
    }

    /// `@name`, `@a.b`, `@name(args)` → `name`, `a::b`, `name(args)`.
    fn attr(&mut self) -> Result<String, LexError> {
        let mut s = String::new();
        loop {
            while self.peek(0) == '_' || self.peek(0).is_alphanumeric() {
                s.push(self.bump());
            }
            if self.peek(0) == '.' && (self.peek(1) == '_' || self.peek(1).is_alphabetic()) {
                self.bump();
                s.push_str("::");
            } else if self.peek(0) == ':' && self.peek(1) == ':' {
                self.bump();
                self.bump();
                s.push_str("::");
            } else {
                break;
            }
        }
        if s.is_empty() {
            return self.err("expected attribute name after @");
        }
        if self.peek(0) == '(' {
            s.push_str(&self.delimited()?);
        }
        Ok(s)
    }

    /// Consumes a balanced `(...)`, `[...]` or `{...}` group verbatim, skipping
    /// over strings, chars and comments so braces inside them don't count.
    fn delimited(&mut self) -> Result<String, LexError> {
        let mut s = String::new();
        let mut stack = Vec::new();
        loop {
            if self.eof() {
                return self.err("unclosed delimiter");
            }
            let c = self.peek(0);
            match c {
                '(' | '[' | '{' => stack.push(c),
                ')' | ']' | '}' => {
                    let open = stack.pop();
                    let want = match c {
                        ')' => '(',
                        ']' => '[',
                        _ => '{',
                    };
                    if open != Some(want) {
                        return self.err(format!("mismatched '{c}'"));
                    }
                    if stack.is_empty() {
                        s.push(self.bump());
                        return Ok(s);
                    }
                }
                '"' => {
                    s.push_str(&self.quoted('"')?);
                    continue;
                }
                'r' if (self.peek(1) == '"'
                    || (self.peek(1) == '#' && matches!(self.peek(2), '"' | '#')))
                    && !s.ends_with(|ch: char| ch == '_' || ch.is_alphanumeric()) =>
                {
                    s.push_str(&self.raw_string(1)?);
                    continue;
                }
                '\'' if self.peek(1) == '\\' || (self.peek(1) != '\'' && self.peek(2) == '\'') => {
                    s.push_str(&self.quoted('\'')?);
                    continue;
                }
                '/' if self.peek(1) == '/' => {
                    while !self.eof() && self.peek(0) != '\n' {
                        s.push(self.bump());
                    }
                    continue;
                }
                _ => {}
            }
            s.push(self.bump());
        }
    }
}

/// Splits `expr:spec` at the first top-level single `:` (so `a::b` stays intact).
fn split_spec(src: &str) -> (String, Option<String>) {
    let b: Vec<char> = src.chars().collect();
    let (mut depth, mut in_str) = (0i32, false);
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            '\\' if in_str => i += 1,
            '"' => in_str = !in_str,
            '(' | '[' | '{' | '|' if !in_str => depth += if b[i] == '|' { 0 } else { 1 },
            ')' | ']' | '}' if !in_str => depth -= 1,
            ':' if !in_str && depth == 0 => {
                let double = b.get(i + 1) == Some(&':') || (i > 0 && b[i - 1] == ':');
                if !double {
                    let expr: String = b[..i].iter().collect();
                    let spec: String = b[i + 1..].iter().collect();
                    return (expr, Some(spec));
                }
            }
            _ => {}
        }
        i += 1;
    }
    (src.to_string(), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<Tok> {
        lex(src)
            .map(|t| t.into_iter().map(|t| t.tok).collect())
            .unwrap_or_default()
    }

    #[test]
    fn interpolation_and_escapes() {
        let toks = kinds(r#""hi {name}, {{x}} {n:>5}""#);
        let Tok::Str(p) = &toks[0] else {
            panic!("not a string: {toks:?}")
        };
        assert_eq!(p[0], Piece::Text("hi ".into()));
        assert!(matches!(&p[1], Piece::Interp { src, spec: None, .. } if src == "name"));
        assert_eq!(p[2], Piece::Text(", {x} ".into()));
        assert!(
            matches!(&p[3], Piece::Interp { src, spec: Some(s), .. } if src == "n" && s == ">5")
        );
    }

    #[test]
    fn macro_vs_fallible_return_type() {
        let toks = kinds("fn f() -> int! {\n}\nx = json!({\"a\": 1})");
        assert!(toks.contains(&Tok::P("!")));
        assert!(toks.contains(&Tok::Macro {
            name: "json".into(),
            body: "({\"a\": 1})".into()
        }));
    }

    #[test]
    fn numbers_ranges_and_tuple_fields() {
        assert_eq!(
            kinds("1..10")[..3],
            [Tok::Int("1".into()), Tok::P(".."), Tok::Int("10".into())]
        );
        assert_eq!(
            kinds("p.0.1")[..5],
            [
                Tok::Ident("p".into()),
                Tok::P("."),
                Tok::Int("0".into()),
                Tok::P("."),
                Tok::Int("1".into())
            ]
        );
        assert_eq!(kinds("2.5e-3")[0], Tok::Float("2.5e-3".into()));
    }

    #[test]
    fn raw_rust_block_and_char_vs_lifetime() {
        let toks = kinds("rust { let s = \"}\"; }\n'a' 'outer");
        assert_eq!(toks[0], Tok::RawRust(" let s = \"}\"; ".into()));
        assert!(toks.contains(&Tok::Verbatim("'a'".into())));
        assert!(toks.contains(&Tok::Lifetime("'outer".into())));
    }
}
