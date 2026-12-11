# Objects, Encapsulation and Inheritance

## Objects: data with methods

An object bundles data with the operations on it. Structs and enums with
methods do exactly that:

```rt
struct Counter {
    count: int = 0

    fn tick(mut self) {
        self.count += 1
    }
}

fn main() {
    var c = Counter()
    c.tick()
    c.tick()
    print(c.count)
}
```

```output
2
```

## Encapsulation: hiding the inside

Encapsulation means that other code uses a type through its methods and cannot
reach its details. RT items are public unless marked `private`, and privacy
works between modules (files):

```rt
mod stats {
    struct Average {
        private values: list[float]

        fn new() -> Average {
            Average([])
        }

        fn add(mut self, value: float) {
            self.values.push(value)
        }

        fn get(self) -> float {
            let total: float = self.values.iter().sum()
            total / float(self.values.len())
        }
    }
}

fn main() {
    var average = stats.Average.new()
    average.add(4.0)
    average.add(8.0)
    print(average.get())
}
```

```output
6
```

Code outside `stats` cannot write `average.values`. That lets you change how the
average is stored, for instance to a running total, without breaking any caller.
See [Privacy](ch07-04-privacy.md).

## Inheritance: not available

A struct cannot inherit fields or methods from another struct. The two things
inheritance is used for have their own tools:

- **Sharing code:** a trait with a default method. Every type that implements
  the trait gets the method.
- **Using one type where another is expected:** generics with trait bounds, or
  [trait objects](ch18-02-trait-objects.md).

To reuse another struct's data, put it in a field.

```rt
trait Describe {
    fn name(self) -> str
    fn describe(self) -> str {
        "this is {self.name()}"
    }
}

struct Engine {
    power: int
}

struct Car {
    engine: Engine
}

impl Describe for Car {
    fn name(self) -> str {
        "a car with {self.engine.power} hp"
    }
}

fn main() {
    let car = Car(Engine(90))
    print(car.describe())
}
```

```output
this is a car with 90 hp
```

This is called *composition*. It avoids a common problem of inheritance, where a
subclass receives behavior that does not fit it.
