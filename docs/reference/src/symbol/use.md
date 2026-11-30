# Aliases

Aliases are symbols, the make other symbols available under a different, preferably shorter, name. 
Aliases are defined by the `use` keyword.

```mu,alias_function
use std::math::sqrt;

a = 2cm;
b = 5cm;
c = sqrt(a * a + b * b);
x = std::math::PI;

use Circle as Disc;
Disc(r = 5mm).translate(x = 1mm);
```

<!-- TODO -->

## Explicit aliases 

```mu,aliases
use Circle as Disc;

Disc(r = 5mm).translate(x = 1mm);
```

## Implicit aliases

```mu,alias_function
use std::math::sqrt;

a = 2cm;
b = 5cm;
c = sqrt(a * a + b * b);
x = std::math::PI;
```

An alias of a constant cannot be called.

```mu,alias_not_callable
use std::math::PI;
PI(); // error: Symbol `__mu::math::PI` cannot be called.
```
