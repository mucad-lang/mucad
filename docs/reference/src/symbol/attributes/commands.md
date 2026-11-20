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
