# Recap

<mucad-viewer src="snowflake.mu" style="height: 300px"></mucad-viewer>

What have we learned in the tutorial:

- Constructing a `sketch Snowflake` using [`Segment`](`std::geo2d::Segment`).
- Using the [`polar_array`](`std::ops::polar_array`) and [`buffer`](`std::ops::buffer`) operations.
- Using global constants, e.g. `ANGLE` and `THICKNESS`.
- How to implement recursion.
- Create variations of snowflakes using parametrisation.

## Exercise

- Experiment with different parametrisations, e.g. change `6` for the `polar_array`.
- Try to attach a hanger to the snowflake.
- [Extrude](`std::ops::extrude`) the snowflake sketch into a part, and export it as STL to print it
  with your 3D printer.
