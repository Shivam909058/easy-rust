// RT syntax highlighting for the highlight.js that mdBook bundles.
(function () {
  if (typeof hljs === "undefined") return;

  hljs.registerLanguage("rt", function (hljs) {
    var KEYWORDS = {
      keyword:
        "fn let var const static struct enum trait impl type use test rust private pub async await " +
        "move mut ref own self Self if else match while for in loop break continue return as and or not where dyn",
      literal: "true false None Some Ok Err",
      built_in:
        "int float str byte bool char list map set print eprint panic assert assert_eq assert_ne todo " +
        "unreachable dbg i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 String Vec Option " +
        "Result Box Rc Arc"
    };
    var INTERPOLATION = { className: "subst", begin: /\{(?!\{)/, end: /\}/, keywords: KEYWORDS };
    var STRING = {
      className: "string",
      variants: [
        { begin: /b?r(#*)"/, end: /"(#*)/ },
        {
          begin: /b?"/,
          end: /"/,
          contains: [hljs.BACKSLASH_ESCAPE, { begin: /\{\{|\}\}/ }, INTERPOLATION]
        }
      ]
    };
    INTERPOLATION.contains = [STRING, hljs.C_NUMBER_MODE];
    return {
      name: "RT",
      keywords: KEYWORDS,
      contains: [
        hljs.C_LINE_COMMENT_MODE,
        hljs.COMMENT("/\\*", "\\*/", { contains: ["self"] }),
        STRING,
        { className: "string", begin: /'(\\.|[^\\'])'/ },
        { className: "symbol", begin: /'[a-zA-Z_][a-zA-Z0-9_]*/ },
        {
          className: "number",
          begin: /\b(0x[0-9a-fA-F_]+|0b[01_]+|0o[0-7_]+|[0-9][0-9_]*(\.[0-9][0-9_]*)?([eE][+-]?[0-9_]+)?)([iuf](8|16|32|64|128|size))?/
        },
        { className: "meta", begin: /@[A-Za-z_][\w.]*/ },
        { className: "meta", begin: /#\[/, end: /\]/ },
        { className: "built_in", begin: /\b[a-z_][a-zA-Z0-9_]*!/ },
        { className: "title", begin: /(?<=\bfn\s+)[a-zA-Z_][a-zA-Z0-9_]*/ },
        { className: "type", begin: /\b[A-Z][a-zA-Z0-9_]*/ }
      ]
    };
  });

  // mdBook highlights code before this file runs: redo the RT blocks now.
  var blocks = document.querySelectorAll("code.language-rt");
  for (var i = 0; i < blocks.length; i++) {
    var block = blocks[i];
    block.textContent = block.textContent;
    block.classList.remove("hljs");
    if (hljs.highlightElement) hljs.highlightElement(block);
    else hljs.highlightBlock(block);
  }
})();
