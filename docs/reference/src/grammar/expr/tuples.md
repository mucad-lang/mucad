# Tuples

A *tuple expression* sets of named or unnamed values, in round
brackets.

```mu,tuples
point = (x = 1mm, y = 2mm); // Named tuple
pair  = (1mm, 2mm); // Unnamed tuple
x     = point.x; // Tuple access by name
```

A tuple expression must contain at least one comma and two elements. 
An expression like `(1)` is a *bracketed expression* and is no tuple.

<!-- TODO: Write this section. -->

**To cover:**

- Named tuples `(x = 1mm, y = 2mm)` and positional tuples `(1mm, 2mm)`
- Mixed tuples and the order of their fields
- Field access `tuple.x`
- Tuples vs. bracketed expressions: `(1)` is no tuple
- Tuple types, see [Tuples](../../types/tuples/README.md)

## Tuples
