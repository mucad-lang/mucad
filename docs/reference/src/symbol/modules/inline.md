# Inline Modules

An inline module is defined with its symbols in the same file.

<!-- TODO: Write this section. -->

**To cover:**

- `mod name { … }` and the statements, which are allowed in it
- Paths into inline modules

## Inline module

```mu,inline_module?mode=compile
mod shapes {
    pub sketch Square(size: Length) {
        std::geo2d::Rect(size);
    }
}

shapes::Square(3mm);
```
