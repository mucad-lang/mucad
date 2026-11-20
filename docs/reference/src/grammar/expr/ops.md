# Operations

Operations combine values with unary and binary operators.

<!-- TODO: Write this section. -->

**To cover:**

- Unary operators `-`, `+`, `!`
- Arithmetic `+ - * /`, comparisons, `==`/`!=`, `~` (near), boolean `and`/`or`/`xor`
- Operations on geometry: union `|`, intersection `&`, difference `-`
- Precedence and associativity, e.g. `|` binds stronger than `*`
- Operations on lists and tuples, see [List Operators](../../types/lists/operators.md) and [Tuple Operators](../../types/tuples/operators.md)
- Type errors, e.g. adding a length to an angle

<!-- mucad:operator_precedence() -->

## Operations

```mu,operations?mode=compile
use std::geo2d::*;

a = 1 + 2 * 3;                              // 7
ring = Circle(r = 5mm) - Circle(r = 2mm);   // difference of two circles
close = 1.0 ~ 1.0;                          // near
both = a == 7 and close;
```
