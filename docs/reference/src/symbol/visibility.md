# Visibility

Symbols are private by default, `pub` makes them visible outside of their module.

```mu,visibility
mod shapes {
    pub const SIZE = 10mm;
    const HIDDEN   = 1mm;
}

size = shapes::SIZE;
```

<!-- TODO -->
