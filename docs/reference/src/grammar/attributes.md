# Attributes

Attributes attach metadata to a statement, e.g. a color to a model or a version to a symbol
definition.

```mu,attributes
#[color = "red"]
Circle(r = 5mm);

#[export("square.svg")]
Rect(10mm).translate(x = 10mm);
```

To get a list of which attributes exist, see [Attributes](../symbol/attributes/README.md).
