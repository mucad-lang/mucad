# A Segment

Our snowflake geometry is made out of segments.
A [`Segment`](`std::geo2d::Segment`) is a 2D line segment defined by two points.

A snowflake is hexagonal in shape, so we need to create six branches at 60° angles.

```mu,segment_hex
angles = [1..6] * 60°;
std::geo2d::Segment(length = 50mm).rotate(angles);
```

We can use the [`polar_array`](`std::ops::polar_array`) operation to simplify this even more:

```mu
use std::ops::polar_array;
std::geo2d::Segment(length = 50mm).polar_array(6);
```

Let's put this into a `sketch Snowflake` with a radius as parameter.

```mu
sketch Snowflake(radius = 30mm) {
    use std::ops::polar_array;
    std::geo2d::Segment(length = radius).polar_array(6);
}

#[color = "white"]
Snowflake(); // We need to call the `Snowflake` sketch in order to have a viewer output.
```
