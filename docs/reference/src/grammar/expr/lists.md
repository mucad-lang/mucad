# Lists

A list is an ordered sequence of values in square brackets.

<!-- TODO: Write this section. -->

**To cover:**

- List expression `[a, b, c]`, trailing comma
- A unit behind a list applies to all elements, e.g. `[1, 2, 3]mm`
- Range expressions `[start..end]`, which include the end, see [Range Lists](../../types/lists/range.md)
- Element access `list[index]`, and what happens out of bounds
- Lists as arguments, see [List Expansion](../../eval/argument_match/list_expansion.md)

## Lists

```mu,lists?mode=compile
numbers = [1, 2, 3];
lengths = [1, 2, 3]mm;
range = [1..4];       // [1, 2, 3, 4]
first = numbers[0];
```

## Element access

```mu,list_access?mode=compile
points = [(x = 1mm, y = 2mm), (x = 3mm, y = 4mm)];
std::assert_eq(points[1].y, 4mm);
lengths = [1..3]mm;
std::assert_eq(lengths[2], 3mm);
```
