# Aliases

`use` makes symbols of other modules available by a shorter name.

<!-- TODO: Write this section. -->

**To cover:**

- `use a::b;` and the name `b`
- `use a::b as c;` with another name
- `use a::*;` for all public symbols of a module
- `pub use` to re-export
- Conflicts of names

## Aliases

```mu,aliases
use Circle as Disc;

Disc(r = 5mm).translate(x = 1mm);
```

## Aliases of functions and constants

```mu,alias_function
use std::math::sqrt;

a = 2cm;
b = 5cm;
c = sqrt(a * a + b * b);
x = std::math::PI;
```

An alias of a value cannot be called.

```mu,alias_not_callable
use std::math::PI;
PI(); // error: Symbol `__mu::math::PI` cannot be called.
```
