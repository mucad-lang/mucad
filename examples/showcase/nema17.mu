// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: MIT

//! A NEMA 17 stepper motor, as used in 3D printers.
//!
//! The mounting face lies in the XY plane, the shaft points up along the Z axis.

use std::geo2d::*;
use std::geo3d::*;
use std::ops::*;

/// The width of the square flange.
const SIZE = 42.3mm;

/// The distance of the mounting holes.
const HOLE_DISTANCE = 31mm;

/// The thickness of the end caps.
const CAP = 8mm;



/// The outline of the motor: a square with corners cut by a circle of the diameter `corners`.
sketch Outline(corners: Length) {
    Rect(SIZE) & Circle(d = corners);
}

/// The front end cap with the pilot and the four mounting holes for M3 screws.
part FrontCap(hole_depth = 4.5mm) {
    holes = Circle(d = 2.5mm)
        .translate(x = [-1, 1] * HOLE_DISTANCE / 2, y = [-1, 1] * HOLE_DISTANCE / 2)
        .extrude(hole_depth)
        .translate(z = -hole_depth);
    pilot = Circle(d = 22mm).extrude(2mm);

    (Outline(corners = 50mm).extrude(CAP).translate(z = -CAP) - holes) | pilot;
}

/// The stator sits between the end caps, with grooves between the stacks of sheets.
part Stator(length: Length) {
    height  = length - 2 * CAP;
    outline = Outline(corners = 48mm);
    groove  = (outline - outline.buffer(-0.3mm)).extrude(0.4mm);

    outline.extrude(height).translate(z = -CAP - height)
        - groove.translate(z = [1..4] * (-height / 5)).translate(z = -CAP);
}

/// The rear end cap, with a pocket for the connector at the side.
part RearCap(length: Length) {
    pocket = Cube(size_x = 17mm, size_y = 7mm, size_z = 7.5mm).translate(
        y = SIZE / 2 - 2.5mm,
        z = -length + CAP / 2,
    );

    Outline(corners = 50mm).extrude(CAP).translate(z = -length) - pocket;
}

/// The six pin connector (JST XH) in the rear end cap, open to the side.
part Connector(length: Length) {
    pins = Rect(size = 1.2mm)
        .translate(x = [0..5] * 2.5mm)
        .translate(x = -6.25mm)
        .extrude(5mm)
        .rotate(x = -90°);
    shell = Cube(size_x = 16mm, size_y = 6mm, size_z = 7mm);

    (shell - pins.translate(y = 1mm)).translate(y = SIZE / 2 - 2.5mm, z = -length + CAP / 2);
}

/// The shaft of the motor with a flat side to attach things.
part Shaft(diameter = 5mm, length = 24mm, flat_length = 15mm, flat_depth = 0.5mm) {
    flat = Cube(size_x = diameter, size_y = diameter, size_z = flat_length).translate(
        x = diameter - flat_depth,
        z = length - flat_length / 2,
    );

    Cylinder(r = diameter / 2, bottom = -10mm, top = length) - flat;
}

// A motor of 40mm length, other common lengths are 34mm, 48mm and 60mm.
length = 40mm;

#[color = "#2A2C30"]
{
    FrontCap();
    RearCap(length);
}.union();

#[color = "#B9BEC4"]
Stator(length);

#[color = "#D8DADD"]
Shaft();

#[color = "#F2EEDC"]
Connector(length);
