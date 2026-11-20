# Properties

Properties are values of a workbench, which can be read from its models.

<!-- TODO: Write this section. -->

**To cover:**

- `prop name = value;` in the building code
- Parameters are properties, too
- Reading properties, e.g. `model.name`

## Properties

```mu,properties?mode=compile
sketch Disc(radius: Length) {
    prop diameter = radius * 2;
    std::geo2d::Circle(radius);
}

d = Disc(5mm).diameter;
```
