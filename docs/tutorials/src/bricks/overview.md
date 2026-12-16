# Putting it together

Below is the code of the sketches of the three components, which we have now successfully defined:

```mu,overview
use std::geo2d::*;
use std::ops::*;

const SPACING = 8mm;

sketch Base(width: Length, height: Length) {
    thickness = 1.2mm;
    frame     = Frame(width, height, thickness);
    struts    = Ring(outer_diameter = 6.51mm, inner_diameter = 4.8mm)
        .translate(x = [1..3] * SPACING)
        .center();
    frame | struts;
}

use Rect as Cap;

sketch Knobs() {
    Circle(diameter = 4.8mm, center = (x = [1..4] * SPACING, y = [1..2] * SPACING)).center();
}
```

<mucad-codesnippet layout="viewer-only" src="construction.mu">
</mucad-codesnippet>

Across our Brick universe, a constant spacing of `8mm` is supposed to be used everywhere.
To address this, we can store it in a *constant* named `SPACING` using the `const` keyword.

This makes `SPACING` available in all sketches within that file (or *module*). The name of a
constant must be in capital letters. It can be used from within the current module/file and from all
sketches and parts within that module.

## Intermission: An analogy to natural language

In the previous sections, you have been introduced to the main concepts of µcad.
If we draw an analogy to natural language, we can summarize:

* The workbenches `Base`, `Frame` and `Circle` act like nouns, the subject of the sentence –
  it's the geometry being described or manipulated.
* The operation `translate` functions like a verb, indicating operations being applied to the
  geometry.
* The parameters `x = 20mm` and `45°` serve as adverbs, specifying how the operations are carried
  out.
* Groups `{}` serve as subclauses.
* Assignments `a = Rect(...)` are used to give things a unique name: *`a` is a rectangle*.

This analogy helps illustrate how the µcad syntax is designed to be both readable and logical,
resembling the structure of natural language in a way that makes the code easier to understand.

Now we have seen all the concepts we need to design our brick in 3D.
