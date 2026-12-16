# Recap

<mucad-viewer src="brick_parametric.mu" style="height: 300px"></mucad-viewer>

Congratulations, you have now successfully finished this tutorial!

In this tutorial, you should have learned about the following things:

- Using basic 2D primitives in the standard library, such as  [`Rect`](std::geo2d::Rect), [`Circle`](std::geo2d::Circle), [`Frame`](std::geo2d::Frame).
- Defining and using named values and models.
- Combining geometries with [`subtract`](std::ops::subtract) and [`union`](std::ops::union) and their respective operators: `|`, `-`
- Using the `use` statement
- Moving geometries with `translate`
- [List](mu://ref/list) and list expansions
- Ranges
- Constants
- Extruding sketches with [`extrude`](std::ops::extrude)
- Creating custom sketches, parts and operations
- Controlling export with attributes

If you cannot get enough, try to master the additional exercises...

## Additional Exercises

1. [Play around](https://play.mucad.org) with the parameters of `Brick`, e.g. create a 5x7 brick.
2. Can you provoke any errors with bad parameters?
3. Use list expansion to create three different bricks.
4. Make multiple bricks from two lists of given sizes (rows and columns).
