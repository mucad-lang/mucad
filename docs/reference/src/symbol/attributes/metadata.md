# Metadata Attributes

Metadata attributes describe a symbol or the models of a statement.

<!-- TODO: Write this section. -->

**To cover:**

- Stability `#[stable]`, `#[experimental]` and `#[deprecated(since = …, note = …, removal_in = …)]`
- The version, in which a symbol was introduced `#[introduced("0.6.0")]`
- How using experimental or deprecated symbols is reported, e.g. `--deny-experimental`
- Model attributes: `color`, `name`, `layer`, `resolution`

## Metadata attributes

```mu,metadata_attributes?mode=compile
#[introduced("0.6.0")]
#[experimental]
pub sketch Disc(radius: Length) {
    #[color = "red"]
    std::geo2d::Circle(radius);
}

Disc(5mm);
```
