# Attributes

Attributes add information to symbols, which they create.

<!-- TODO -->

## API stability

The `#[experimental]`, `#[deprecated]` and `#[introduced(...)]` attributes attach status about the API stability for each symbol.

```mu,metadata_attributes
#[introduced("0.6.0")]
#[experimental]
pub sketch Disc(radius: Length) {
    #[color = "red"]
    std::geo2d::Circle(radius);
}

Disc(5mm);
```
