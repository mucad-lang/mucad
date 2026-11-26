# Metadata Attributes

Metadata attributes describe a symbol or the models of a statement.

<!-- TODO: Write this section. -->

**To cover:**

- Stability `#[stable]`, `#[experimental]` and `#[deprecated(since = …, note = …, removal_in = …)]`
- The version, in which a symbol was introduced `#[introduced("0.6.0")]`
- How using experimental or deprecated symbols is reported, e.g. `--deny-experimental`
- Model attributes: `color`, `name`, `layer`, `resolution`

## Metadata attributes

```mu,metadata_attributes
#[introduced("0.6.0")]
#[experimental]
pub sketch Disc(radius: Length) {
    #[color = "red"]
    std::geo2d::Circle(radius);
}

Disc(5mm);
```

## Invalid model attributes

```mu,invalid_model_attributes
#[color = 42] // error: Invalid value of attribute `color`: Cannot convert value 42 to Color
a = std::geo2d::Circle(radius = 1mm);
#[color = "no color"] // error: Invalid value of attribute `color`: Cannot convert to color: Unknown
                      // color name: no color
b = std::geo2d::Circle(radius = 1mm);
#[resolution = 10°] // error: Invalid value of attribute `resolution`: Cannot convert value 10° to
                    // Length or Scalar
c = std::geo2d::Circle(radius = 1mm);
#[color = "red"] // error: Attributes can only be attached to models, not to `42`
x = 42;
```
