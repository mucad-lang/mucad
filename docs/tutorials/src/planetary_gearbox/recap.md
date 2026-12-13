# Recap

Let's sum up what we have learned in this tutorial:

- Constructing an [`InvoluteGear`](`std::geo2d::InvoluteGearProfile`).

## Exercises

1) Attach a bolt (e.g. a [`Cylinder`](`std::geo3d::Cylinder`)) to each planet gear using
   `op planet_at` and `prop planet_angles`.
2) Make the number of planets in gear box parametric and limit the number of planets using
   ([`assert`](`std::assert`)).
3) Make the `SunGear` rotatable and will keeping the `RingGear` static.
