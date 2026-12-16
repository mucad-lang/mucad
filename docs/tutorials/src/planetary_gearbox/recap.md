# Recap

<mucad-viewer src="planetary_gearbox.mu" style="height: 300px"></mucad-viewer>

Let's sum up what we have learned in this tutorial:

- Constructing 3D gears using [`std::geo2d::InvoluteGearProfile`](std::geo2d::InvoluteGearProfile) and [`extrude`](std::ops::extrude).
- How to use operations to position geometries correctly.
- Using `assert` to prevent invalid configurations.

## Exercises

1) Attach a bolt (e.g. a [`Cylinder`](`std::geo3d::Cylinder`)) to each planet gear using
   `op planet_at` and `prop planet_angles`.
2) Make the number of planets in the gear box parametric and limit the number of planets using
   ([`assert`](`std::assert`)).
3) Make the `SunGear` rotatable while keeping the `RingGear` static.
