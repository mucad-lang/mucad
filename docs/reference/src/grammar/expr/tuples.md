# Tuples

A *tuple expression* is a set of named or unnamed values in round brackets, which expresses
[*tuples*](../../types/tuples.md).

```mu,tuples
point = (x = 1mm, y = 2mm); // Named tuple
pair  = (1mm, 2mm);         // Unnamed tuple
x     = point.x; // Tuple access by name
```

A tuple expression must contain at least one comma and two elements. 
An expression like `(1)` is a *bracketed expression* and is no tuple.
