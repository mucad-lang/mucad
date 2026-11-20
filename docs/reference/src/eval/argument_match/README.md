# Argument Matching

Arguments of a call are matched to the parameters in three steps.

<!-- TODO: Write this section. -->

**To cover:**

- 1. Named arguments by the name of the parameter, or by a short name, e.g. `r` for `radius`
- 2. Positional arguments by inline identifier or by type
- 3. Default values for the parameters without argument
- Variadic builtins, which take all arguments

## Matching

```mu,argument_matching?mode=compile
use std::geo2d::*;

Circle(radius = 5mm);   // by name
Circle(r = 5mm);        // by short name
Circle(5mm);            // by type
```
