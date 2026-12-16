# Modules

Modules group symbols in a namespace, either inline or in a file.

<!-- TODO -->

```mu
/// A file module.
///
/// The file we are working on is called `foo.mu`.
mod my_module; // Loads `foo/my_module.mu` or `foo/my_module/mod.mu`.

/// An inline module inside a file.
mod my_inline_module {
    pub mod nested_inline_module {
        // Modules can contain definitions
        fn foo(a: Integer) -> Integer { a }
    }
}
```
