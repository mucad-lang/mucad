# Parameters

Parameters are the inputs of functions, workbenches and initializers.

<!-- TODO: Write this section. -->

**To cover:**

- Parameters with a type `radius: Length`
- Parameters with a default value `n = 3`, whose type is the type of the value
- Parameters with a type and a default value
- Parameters with tuple types, e.g. `center = (x = 0mm, y = 0mm)`
- How arguments are matched to parameters, see [Argument Matching](../eval/argument_match/README.md)

## Parameters

```mu,parameters?mode=compile
sketch Polygon(radius: Length, n = 6, center = (x = 0mm, y = 0mm)) {
    std::geo2d::Ngon(n, radius).std::ops::translate(x = center.x, y = center.y);
}

Polygon(5mm);
Polygon(5mm, n = 8);
```
