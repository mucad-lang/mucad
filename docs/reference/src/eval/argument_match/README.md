# Argument Matching

*Argument Matching* describes the algorithm by which µcad matches the arguments of a call to its parameters.

```mu,argument_matching
use std::geo2d::*;

Circle(radius = 5mm); // by name
Circle(r      = 5mm); // by short name
Circle(5mm); // by position or type
```

Arguments of a call are matched to the parameters in three steps:

1. Named arguments by the name of the parameter, or by a short name, e.g. `r` for `radius`.
2. Positional arguments by inline identifier or by type.
3. Default values for the parameters without an argument.

> [!NOTE]
> There are variadic builtins `(*)`, which take all arguments.
