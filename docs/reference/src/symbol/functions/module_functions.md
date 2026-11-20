# Module Functions

Module functions are defined in a module or a file, and are called by their path.

<!-- TODO: Write this section. -->

**To cover:**

- Functions in modules and their visibility
- Calling functions by path or after `use`

## Module function

```mu,module_function?mode=compile
mod math {
    pub fn double(x: Length) -> Length {
        return x * 2;
    }
}

d = math::double(2mm);
```
