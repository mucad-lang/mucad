# List Expansion

A list as the argument for a parameter that is not a list results in one call for each element.

<!-- TODO:INCOMPLETE -->

```mu,list_expansion
use std::geo2d::*;

Circle(r = [1, 2, 3]mm); // three circles
```
