# Command Attributes

Command attributes do something with the models of a statement, e.g. export them into a file.

## Export

The `#[export]` attribute marks a geometry to be exported.

The file format is chosen by the file extension, using the default exporters.

```mu,export_attribute
#[export = "disc.svg"] // Export this circle into `disc.svg`.
Circle(r = 5mm);
```

### Invalid exports

Exports are only allowed in the drawing code of a source file, not in workbenches or functions.
An export of a statement without a name needs a file name, and file names are strings.

```mu,export_without_file
#[export] // error: An export of a statement without name requires a file name
Circle(radius = 1mm);
```

```mu,export_in_workbench
sketch S() {
    #[export = "s.svg"] // error: Export attributes are only allowed in source workbenches
    Circle(radius = 1mm);
}
```

```mu,export_file_name
#[export = 42] // error: Invalid value of attribute `export`: Cannot convert value 42 to String
c = Circle(radius = 1mm);
```

```mu,export_of_value
#[export = "x.svg"] // error: Attributes can only be attached to models, not to `42`
x = 42;
```
