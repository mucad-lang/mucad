# Properties

Properties are values of a workbench, which can be read from its models.

```mu,properties
sketch Disc(radius: Length) {
    prop diameter = radius * 2;
    Circle(radius);
}

d = Disc(r = 5mm).diameter;
print(d);
```

<!-- TODO -->
