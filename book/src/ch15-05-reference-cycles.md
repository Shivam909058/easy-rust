# Reference Cycles and Weak

Rust prevents many memory mistakes, but not all leaks. If two `Rc` values point
to each other, each keeps the other's count above zero, and neither is ever
freed. That is a *reference cycle*.

```rt
use std.rc.Rc
use std.cell.RefCell

struct Node {
    next: RefCell<Option<Rc<Node>>>
}

impl Drop for Node {
    fn drop(mut self) {
        print("node freed")
    }
}

fn main() {
    let a = Rc.new(Node(RefCell.new(None)))
    let b = Rc.new(Node(RefCell.new(Some(Rc.clone(&a)))))
    *a.next.borrow_mut() = Some(Rc.clone(&b))
    print(Rc.strong_count(&a), Rc.strong_count(&b))
}
```

```output
2 2
```

"node freed" is never printed. When `main` ends, each count drops from 2 to 1,
not to 0.

## Weak pointers

`Weak<T>` points to a value without owning it. It does not keep the value alive,
so it cannot form a leaking cycle. The usual rule for a tree: a parent owns its
children with `Rc`, and a child refers back to its parent with `Weak`.

```rt
use std.rc.{Rc, Weak}
use std.cell.RefCell

struct Node {
    name: str
    parent: RefCell<Weak<Node>>
    children: RefCell<list[Rc<Node>]>
}

fn node(name: str) -> Rc<Node> {
    Rc.new(Node(name, RefCell.new(Weak.new()), RefCell.new([])))
}

fn parent_name(child: &Node) -> str {
    match child.parent.borrow().upgrade() {
        Some(parent) => parent.name
        None => "(none)"
    }
}

fn main() {
    let leaf = node("leaf")
    print(parent_name(&leaf))

    {
        let branch = node("branch")
        branch.children.borrow_mut().push(Rc.clone(&leaf))
        *leaf.parent.borrow_mut() = Rc.downgrade(&branch)
        print(parent_name(&leaf))
        print(Rc.strong_count(&branch), Rc.weak_count(&branch))
    }

    print(parent_name(&leaf))
}
```

```output
(none)
branch
1 1
(none)
```

`Rc.downgrade` makes a `Weak` from an `Rc`. Because the value may be gone, you
call `upgrade()` to use it, which returns `Some` while the value is alive and
`None` afterwards. Once `branch` goes out of scope its strong count is zero, so
it is freed even though `leaf` still holds a weak pointer to it.

## Summary

- `Box<T>` puts a value on the heap; recursive types need it.
- `Deref` makes a wrapper usable like its contents; `Drop` runs at the end.
- `Rc<T>` shares ownership; `RefCell<T>` allows changes, checked at run time.
- `Weak<T>` refers without owning, which breaks cycles.
