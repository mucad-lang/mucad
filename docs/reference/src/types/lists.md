# Lists

*Lists* are containers of consecutive elements.

```mu,list_types
fn total(lengths: [Length]) -> Length {
    return lengths[0] + lengths[1];
}

assert_eq(total([1, 2]mm), 3mm);
assert_eq(std::list::count([1, 2, 3]), 3);
```

A list `[T]` holds values of the same type `T`.
Moreover, there is the list type `[Any]` with the alias `List`, which can hold elements of any type.
A list can have an optional unit suffix, e.g. `mm`.

## List operations

```mu,list_operations
l = [1, 2, 3, 4]mm;

// Access the first and the third element.
assert_eq(l[0] + l[2], 4mm);

// Multiplication of a list.
assert_eq(2 * l, [2, 4, 6, 8]mm);

// Add a value to the list.
assert_eq(l + 2mm, [3, 4, 5, 6]mm);

// Get the number of elements.
assert_eq(std::list::count(l), 4);
```

## Ranges

A range expression `[start..end]` constructs a list of the integers from `start` to `end`.

```mu,ranges
std::print("{[1..4]}"); // [1, 2, 3, 4]

assert_eq([1..4]mm, [1, 2, 3, 4]mm);
```
