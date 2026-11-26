# List expression

A *list expressions* are syntax expressions to express *lists*. A *list* is an ordered sequence of
values, in *list expression* they expressed in square brackets `[]`.

```mu,lists
numbers = [1, 2, 3];   // A list of three integers.
lengths = [1, 2, 3]mm; // A list of three lengths in `mm`
range   = [1..4];      // A range expression will result into a list of `[1, 2, 3, 4]`
first   = numbers[0];  // Access to the first alement of list.
```

## Element access

```mu,list_access
points = [(x = 1mm, y = 2mm), (x = 3mm, y = 4mm)];
assert_eq(points[1].y, 4mm);
lengths = [1..3]mm;
assert_eq(lengths[2], 3mm);
```
