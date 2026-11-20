# Match Priorities

If several initializers match the arguments, the one with the highest priority is chosen.

<!-- TODO: Write this section. -->

**To cover:**

- Priority by exact names, then by short names
- Initializers with the same priority are chosen by their order

## Priorities

```mu,match_priorities?mode=compile
use std::geo2d::*;

Circle(r = 5mm);   // `radius`, not `diameter`
Circle(d = 4mm);   // `diameter`
```
