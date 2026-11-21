# How to construct a Brick

Let's 
Before designing a fully customizable brick, we will first
construct a brick of and make it customizable afterwards.

Our brick consists of three base shapes, that are 
We will design three components by *extrusion* of the following 2D sketches:

* *Base*: A rectangular frame with struts (purple).
* *Cap*: A rectangular top plate that closes the base structure (cyan).
* *Knobs*: The knobs of a brick placed on top of the cap (green).

```mu,construction?mode=viewer_only
use std::geo2d::*;
use std::ops::*;

const SPACING = 8mm;

sketch Base(width: Length, height: Length) {
    thickness = 1.2mm;
    frame = Frame(width, height, thickness);
    struts = Ring(outer_diameter = 6.51mm, inner_diameter = 4.8mm)
        .translate(x = [0..2] * SPACING)
        .center();
    frame | struts;
}

use Rect as Cap;

sketch Knobs() {
    Circle(
        diameter = 4.8mm,
        center = (x = [0..3] * SPACING, y = [0..1] * SPACING),
    ).center();
}

width = 31.8mm;
height = 15.8mm;

{
    use std::color::*; 

    #[color = PURPLE]
    Base(width, height);
    
    #[color = CYAN]
    Cap(width, height);
    
    #[color = GREEN]
    Knobs();    
}.align(X, spacing = 1cm).center();
```

<!-- TODO: viewer only -->

In the next steps, we will define the 2D sketches that required to eventually create a 3D model of the Toy brick.

Finally, we will encapsulate everything into a library.
