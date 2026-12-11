// Highlights code blocks (RT, Rust, shell sessions, config files) and wraps each
// line in <span class="l"> so lines can be numbered and marked. Without this
// script the pages still show plain, readable code.
(() => {
  const KEYWORDS = {
    rt: "fn let var const static struct enum trait impl type use test rust private pub async await move mut ref own self Self if else match while for in loop break continue return as and or not where dyn true false",
    rust: "fn let const static struct enum trait impl type use pub async await move mut ref self Self if else match while for in loop break continue return as where dyn mod crate super unsafe true false",
  };
  const TYPES = new Set("int float str bool char byte list map set i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64".split(" "));
  const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

  // RT and Rust source → [[class, text], ...]
  function source(src, lang) {
    const kw = new Set(KEYWORDS[lang].split(" "));
    const out = [];
    let plain = "";
    const push = (cls, text) => {
      if (plain) out.push(["", plain]);
      plain = "";
      out.push([cls, text]);
    };
    let i = 0;
    while (i < src.length) {
      const rest = src.slice(i);
      let m;
      if ((m = rest.match(/^(\/\/[^\n]*|\/\*[\s\S]*?(\*\/|$))/))) push("c", m[0]);
      else if ((m = rest.match(/^b?r(#*)"/))) {
        const end = src.indexOf('"' + m[1], i + m[0].length);
        m = [src.slice(i, end < 0 ? src.length : end + 1 + m[1].length)];
        push("s", m[0]);
      } else if (/^b?"/.test(rest)) m = [string(src, i, lang, push)];
      else if ((m = rest.match(/^'(\\.|[^\\'\n])'/))) push("s", m[0]);
      else if ((m = rest.match(/^(@[A-Za-z_][\w.]*|#!?\[[^\]\n]*\])/))) push("a", m[0]);
      else if ((m = rest.match(/^[A-Za-z_]\w*(!(?=\s*[(\[{]))?/))) {
        const w = m[0];
        if (w.endsWith("!")) push("m", w);
        else if (kw.has(w)) push("k", w);
        else if (TYPES.has(w) || /^[A-Z]/.test(w)) push("t", w);
        else plain += w;
      } else if ((m = rest.match(/^\d[\d_]*(\.\d[\d_]*)?([eE][+-]?\d+)?([iuf]\d+|usize|isize)?/))) push("n", m[0]);
      else {
        m = [src[i]];
        plain += src[i];
      }
      i += m[0].length;
    }
    if (plain) out.push(["", plain]);
    return out;
  }

  // A "..." string. In RT, {expressions} inside it are interpolated; {{ and }} are braces.
  function string(src, start, lang, push) {
    let j = start + (src[start] === "b" ? 2 : 1);
    let lit = src.slice(start, j);
    while (j < src.length && src[j] !== '"') {
      const two = src.slice(j, j + 2);
      if (src[j] === "\\" || (lang === "rt" && (two === "{{" || two === "}}"))) {
        lit += two;
        j += 2;
      } else if (lang === "rt" && src[j] === "{") {
        let depth = 0;
        let k = j;
        for (; k < src.length; k++) {
          if (src[k] === '"') {
            k++;
            while (k < src.length && src[k] !== '"') k += src[k] === "\\" ? 2 : 1;
          } else if (src[k] === "{") depth++;
          else if (src[k] === "}" && --depth === 0) break;
        }
        push("s", lit);
        push("i", src.slice(j, k + 1));
        lit = "";
        j = k + 1;
      } else {
        lit += src[j++];
      }
    }
    lit += src[j] || "";
    push("s", lit);
    return src.slice(start, j + 1);
  }

  // Shell sessions: "$ command" lines and their output.
  function session(src) {
    return src.split("\n").flatMap((line, n) => {
      const nl = n ? [["", "\n"]] : [];
      if (line.startsWith("$ ")) return [...nl, ["p", "$ "], ["cmd", line.slice(2)]];
      return [...nl, ["o", line]];
    });
  }

  // TOML, YAML, Dockerfile: comments, section headers, keys, strings, instructions.
  function config(src, lang) {
    return src.split("\n").flatMap((line, n) => {
      const toks = n ? [["", "\n"]] : [];
      let m;
      if ((m = line.match(/^(\s*)(#.*)$/))) return [...toks, ["", m[1]], ["c", m[2]]];
      if (lang === "toml" && (m = line.match(/^(\[\[?[^\]]+\]\]?)(.*)$/))) return [...toks, ["k", m[1]], ["", m[2]]];
      if (lang === "dockerfile" && (m = line.match(/^([A-Z]+)(\s.*)?$/))) return [...toks, ["k", m[1]], ...strings(m[2] || "")];
      if ((m = line.match(/^(\s*-?\s*)([\w.-]+)(\s*[=:])(.*)$/)) && lang !== "dockerfile") {
        return [...toks, ["", m[1]], ["t", m[2]], ["", m[3]], ...strings(m[4])];
      }
      return [...toks, ...strings(line)];
    });
  }

  function strings(text) {
    return text.split(/("(?:\\.|[^"\\])*"|'[^']*')/).map((part, i) => [i % 2 ? "s" : "", part]);
  }

  function render(tokens) {
    const lines = [""];
    for (const [cls, text] of tokens) {
      text.split("\n").forEach((piece, i) => {
        if (i) lines.push("");
        if (piece) lines[lines.length - 1] += cls ? `<span class="${cls}">${esc(piece)}</span>` : esc(piece);
      });
    }
    return lines;
  }

  // "copy:19-20 err:10,13" → {19: ["copy"], 20: ["copy"], 10: ["err"], 13: ["err"]}
  function marks(spec) {
    const byLine = {};
    for (const part of (spec || "").split(/\s+/).filter(Boolean)) {
      const [key, ranges] = part.split(":");
      for (const r of ranges.split(",")) {
        const [a, b] = r.split("-").map(Number);
        for (let n = a; n <= (b || a); n++) (byLine[n] = byLine[n] || []).push(key);
      }
    }
    return byLine;
  }

  const lexers = { rt: source, rust: source, console: session, toml: config, yaml: config, dockerfile: config };

  for (const code of document.querySelectorAll("pre > code[class*='lang-']")) {
    const lang = (code.className.match(/lang-([\w-]+)/) || [])[1];
    const text = code.textContent.replace(/\n$/, "");
    const lex = lexers[lang];
    const lines = lex ? render(lex(text, lang)) : text.split("\n").map(esc);
    const marked = marks(code.parentElement.dataset.marks);
    code.innerHTML = lines
      .map((html, n) => {
        const k = marked[n + 1] ? ` data-k="${marked[n + 1].join(" ")}"` : "";
        return `<span class="l"${k} style="--i:${n}">${html}</span>`;
      })
      .join("\n");
  }

  // Code that is wider than its box can be scrolled with the keyboard.
  for (const pre of document.querySelectorAll("figure.code pre")) {
    if (pre.scrollWidth > pre.clientWidth) pre.tabIndex = 0;
  }

  // Landing page: pressing a decision highlights the RT lines and the Rust lines it is about.
  for (const box of document.querySelectorAll(".translate")) {
    const buttons = box.querySelectorAll("button[data-k]");
    const show = (key) => {
      box.dataset.active = key;
      buttons.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.k === key)));
    };
    buttons.forEach((b) => {
      b.addEventListener("click", () => show(b.dataset.k));
      b.addEventListener("mouseenter", () => show(b.dataset.k));
      b.addEventListener("focus", () => show(b.dataset.k));
    });
  }
})();
