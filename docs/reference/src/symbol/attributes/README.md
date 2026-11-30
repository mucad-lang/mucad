# Attributes

Attributes add information to the symbols of definitions.

<!-- TODO -->

## API stability

The `#[experimental]`, `#[deprecated]` and `#[introduced(...)]` attributes attach the status of its API stability to a symbol.

```mu,metadata_attributes
#[introduced("0.6.0")]
#[experimental]
pub sketch Disc(radius: Length) {
    #[color = "red"]
    std::geo2d::Circle(radius);
}

Disc(5mm);
```
