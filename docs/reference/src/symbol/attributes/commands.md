# Command Attributes

Command attributes do something with the models of a statement, e.g. export them into a file.

<!-- TODO: Write this section. -->

**To cover:**

- `#[export]`, `#[export = "file.svg"]` and `#[export("file.svg")]`
- The file format by extension and the default exporters
- Where export attributes are allowed

## Export

```mu,export_attribute?mode=compile
#[export = "disc.svg"]
std::geo2d::Circle(r = 5mm);
```

## Invalid exports

An export of a statement without name needs a file name, exports are only allowed in source
files, outside of workbenches, and their file names are strings.

```mu,export_without_file?mode=compile
#[export] // error: An export of a statement without name requires a file name
std::geo2d::Circle(radius = 1mm);
```

```mu,export_in_workbench?mode=compile
sketch S() {
    #[export = "s.svg"] // error: Export attributes are only allowed in source workbenches
    std::geo2d::Circle(radius = 1mm);
}
```

```mu,export_file_name?mode=compile
#[export = 42] // error: Invalid value of attribute `export`: Cannot convert value 42 to String
c = std::geo2d::Circle(radius = 1mm);
```

```mu,export_of_value?mode=compile
#[export = "x.svg"] // error: Attributes can only be attached to models, not to `42`
x = 42;
```
