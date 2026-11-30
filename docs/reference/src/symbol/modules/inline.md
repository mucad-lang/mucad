# Inline Modules

An inline module is defined with its symbols in the same file.

```mu,inline_module
mod shapes {
    pub sketch Square(size: Length) {
        std::geo2d::Rect(size);
    }
}

shapes::Square(3mm);
```

<!-- TODO -->
