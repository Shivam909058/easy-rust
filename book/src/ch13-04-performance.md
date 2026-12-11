# Performance

Iterator chains are not slower than hand-written loops. The compiler turns both
into essentially the same machine code, which Rust calls a *zero-cost
abstraction*. Pick whichever reads better.

```rt
fn main() {
    var by_loop = 0
    for n in 1..=1000 {
        if n % 3 == 0 {
            by_loop += n
        }
    }
    let by_iterator: int = (1..=1000).filter(|n| n % 3 == 0).sum()
    print(by_loop, by_iterator)
}
```

```output
166833 166833
```

What does cost something is copying. RT clones a value that you use again after
handing it over, so for big data in a hot path use `ref` parameters and
`iter()`. Measure with an optimized build:

```sh
rt run --release
```

## Summary

Closures capture their surroundings, iterators process sequences lazily, and
neither costs speed.

Next: [More About rt and crates.io](ch14-00-more-about-rt.md).
