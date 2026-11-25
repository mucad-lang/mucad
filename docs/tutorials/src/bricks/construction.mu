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
    #[color = "purple"]
    Base(width, height);

    #[color = "cyan"]
    Cap(width, height);

    #[color = "green"]
    Knobs();
}.align(X, spacing = 1cm).center();
