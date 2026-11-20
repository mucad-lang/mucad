# Match Errors

A call fails, if its arguments do not match the parameters.

<!-- TODO: Write this section. -->

**To cover:**

- Missing arguments
- Unexpected named and positional arguments
- Ambiguous short names, e.g. `f` for `foo` and `foz`
- Arguments given twice, e.g. as `r` and `radius`

## Unexpected argument

```mu,unexpected_argument?mode=compile&result=fail
use std::geo2d::*;

Circle(5mm, foo = 1);
```
