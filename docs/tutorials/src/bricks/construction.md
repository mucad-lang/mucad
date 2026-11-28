# How to construct a Brick

Before designing a fully customizable brick, we will first
construct a brick with fixed measures and make it customizable afterwards.

Our brick consists of three base shapes.
We will design three components by *extrusion* of the following 2D sketches:

* *Base*: A rectangular frame with struts (purple).
* *Cap*: A rectangular top plate that closes the base structure (cyan).
* *Knobs*: The knobs of a brick placed on top of the cap (green).

<mucad-codesnippet layout="viewer-only" src="construction.mu">
</mucad-codesnippet>

In the next steps, we will define the 2D sketches that are required to eventually create a 3D model
of the toy brick.
