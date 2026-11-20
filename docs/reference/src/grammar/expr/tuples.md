# Tuples

A tuple groups values, which are named or positional, in round brackets.

<!-- TODO: Write this section. -->

**To cover:**

- Named tuples `(x = 1mm, y = 2mm)` and positional tuples `(1mm, 2mm)`
- Mixed tuples and the order of their fields
- Field access `tuple.x`
- Tuples vs. bracketed expressions: `(1)` is no tuple
- Tuple types, see [Tuples](../../types/tuples/README.md)

## Tuples

```mu,tuples?mode=compile
point = (x = 1mm, y = 2mm);
x = point.x;
pair = (1mm, 2mm);
```
