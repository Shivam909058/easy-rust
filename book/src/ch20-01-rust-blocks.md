# Writing Rust Inside RT

RT is a different syntax for Rust, not a smaller language. Most of Rust has an
RT spelling, and for the rest you write Rust itself, either in a `rust { }`
block or in a `.rs` file next to your `.rt` files. Nothing is lost, and you do
not need a foreign function interface: it all becomes one Rust program.

## rust blocks as items

At the top level of a file, `rust { }` holds whole items: functions, structs,
`impl` blocks, macro definitions. RT copies the contents into the generated
file unchanged.

```rt
rust {
    pub fn checksum(bytes: &[u8]) -> u32 {
        bytes.iter().map(|&b| u32::from(b)).sum()
    }
}

fn main() {
    print(checksum(b"abc"))
}
```

```output
294
```

Inside the block you write Rust: semicolons, `let mut`, `format!`, `&str`.
RT does not copy values, convert literals or interpolate strings there. Mark
items `pub` if other modules should see them.

## rust blocks as statements and values

Inside a function, a `rust { }` block runs as statements, and it can use the
variables around it. Its last expression is its value, so it can sit on the
right side of `let`:

```rt
fn main() {
    let limit: int = 10
    rust {
        for i in 0..3 {
            println!("step {i} of {limit}");
        }
    }
    let total: int = rust { (1..=limit).sum() }
    print("total {total}")
}
```

```output
step 0 of 10
step 1 of 10
step 2 of 10
total 55
```

Give the variable a type when Rust cannot infer one from the block alone.

Ownership inside a block is Rust's. RT does not see which variables the block
uses, so a block that moves a value really moves it. Pass `&x` or call
`x.clone()` in the block when you need the value again.

## unsafe, in RT

`unsafe` has RT syntax, so a `rust { }` block is not needed for it. Raw
pointers, `unsafe fn`, `static mut` and `extern "C"` work as in Rust:

```rt
unsafe fn read(p: *const int) -> int {
    unsafe { *p }
}

extern "C" {
    fn abs(x: i32) -> i32;
}

fn main() {
    let n: int = 7
    let p = &n as *const int
    let value = unsafe { read(p) }
    print(value)
    print(unsafe { abs(-3) })
}
```

```output
7
3
```

`unsafe` does not turn Rust's checks off. It allows a few extra operations
(reading a raw pointer, calling an `unsafe fn` or a foreign function, touching
a `static mut`) and makes you responsible for their rules. The body of
`extern "C" { }` is Rust, kept as written, including its semicolons.

## Plain .rs files

A file ending in `.rs` in `src/` is used exactly as it is. This suits code you
copied from a Rust project, generated code, or a module that leans on
lifetimes and borrowing.

```text
src/
├── main.rt
└── geometry.rs
```

```rust
// src/geometry.rs
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
```

```rt,ignore
// src/main.rt
use geometry.longest

fn main() {
    print(longest("pointer", "ref"))
}
```

RT writes the `mod geometry;` line for you, because `main.rt` is an RT file. A
Rust file that has child modules of its own declares them with `mod`, as in any
Rust project. `rt` also leaves `.rs` files in `tests/` and `examples/` alone.

A `.rs` file does not know about RT's conventions. If it calls an RT function,
it sees the generated signature (a `str` parameter is `impl Into<String>`,
an `int` is `i64`); [How RT Translates to Rust](reference-translation.md)
lists them, and `rt emit` shows any file.

## Which one to use

| You have | Use |
|---|---|
| a few lines RT cannot express, or a macro definition | a `rust { }` block |
| a whole module of existing or lifetime-heavy Rust | a `.rs` file |
| `unsafe`, FFI, raw pointers | RT syntax, as above |

## Summary

`rust { }` embeds Rust as items, statements or a value. `.rs` files live beside
`.rt` files and are compiled unchanged. Inside both, Rust's own rules apply,
including ownership, so RT's copying stops at the edge.
