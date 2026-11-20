# Visibility

Symbols are private by default, `pub` makes them visible outside of their module.

<!-- TODO: Write this section. -->

**To cover:**

- Private and public symbols
- `pub use` to re-export symbols
- Errors of using private symbols

## Visibility

```mu,visibility?mode=compile
mod shapes {
    pub const SIZE = 10mm;
    const HIDDEN = 1mm;
}

size = shapes::SIZE;
```
