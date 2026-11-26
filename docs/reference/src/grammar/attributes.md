# Attributes

Attributes attach metadata to a statement, e.g. a color to a model or a version to a symbol definition.

```mu,attributes
#[color = "red"]
Circle(r = 5mm);

#[export("square.svg")]
Rect(10mm).translate(x = 10mm);
```

## Inner and outer attributes

Syntactically, there two 

## Tags

## Metadata values

## Comments


<!-- TODO: Write this section. -->

**To cover:**

- Outer attributes `#[…]` in front of a statement and inner attributes `#![…]` of a module or file
- Forms: tags `#[name]`, values `#[name = value]` and commands `#[name(arguments)]`
- Several attributes in one `#[a, b = 1]` or in several lines
- Which attributes exist, see [Attributes](../symbol/attributes/README.md)
