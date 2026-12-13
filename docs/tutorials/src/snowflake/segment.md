# A Segment

A snowflake geometry is made out of segments.
A [`Segment`](`std::geo2d::Segment`) is a 2D line segment defined with two points.

```mu,segment
std::geo2d::Segment(length = 50mm);
```

A snowflake is hexagonal shape, which means we have to create 6 branches in 60° angles.

```mu,segment_hex
std::geo2d::Segment(length = 50mm).rotate([1..6] * 60°);
```

We can use the [`polar_array`](`std::ops::polar_array`) operation to simplify this even more:

```mu
use std::ops::polar_array;
radius = 30mm;

std::geo2d::Segment(length = radius).polar_array(6);
```

Let's put this into a `sketch Snowflake` with a radius as parameter.

```mu
sketch Snowflake(radius = 30mm) {
    use std::ops::polar_array;
    std::geo2d::Segment(length = radius).polar_array(6);
}

#[color = "white"]
Snowflake(); // We need to call the `Snowflake` sketch.
```
