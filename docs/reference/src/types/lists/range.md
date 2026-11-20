# Range Lists

A range `[start..end]` is a list of the integers from `start` to `end`.

<!-- TODO: Write this section. -->

**To cover:**

- Ranges include their end, `[1..4]` is `[1, 2, 3, 4]`
- Empty ranges, if `start` is greater than `end`
- Ranges with a unit, e.g. `[1..3]mm`
- Ranges in arguments, e.g. to create several models

## Ranges

```mu,ranges?mode=compile
std::print("{[1..4]}");   // [1, 2, 3, 4]
```
