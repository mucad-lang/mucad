# Workbenches

Calling a workbench matches the arguments, runs an initializer and the building code, and returns a
model.

<!-- TODO -->

```mu
part Pillar(diameter: Length) {
    init(radius: Length) {
        diameter = radius * 2;
    }

    prop radius = diameter / 2;

    Circle(diameter).extrude(100mm);
}

left  = Pillar(d = 40mm);
right = Pillar(r = left.radius);

#[color = "green"]
left.translate(x = -100mm);

#[color = "red"]
right.translate(x = 100mm);
```
