# Lists

A list type `[T]` holds values of the same type `T`.

<!-- TODO: Write this section. -->

**To cover:**

- List types `[Length]`, `[Integer]`, and `List` for `[Any]`
- The element type of a list literal
- Builtin functions on lists, e.g. `std::list::count`

## List types

```mu,list_types?mode=compile
fn total(lengths: [Length]) -> Length {
    return lengths[0] + lengths[1];
}

sum = total([1, 2]mm);
count = std::list::count([1, 2, 3]);
```
