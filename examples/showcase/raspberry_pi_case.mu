// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: MIT

//! A case for the Raspberry Pi 4 Model B: a base with openings for all ports and a lid with
//! vents and a slot for the GPIO header.
//!
//! The board sits on four standoffs and is screwed to them with M2.5 screws. The lid has a lip,
//! which fits into the base. The lid is lifted to show the board inside.
//!
//! The positions of the holes and the ports are taken from the mechanical drawing of the
//! Raspberry Pi 4, measured from the bottom left corner of the board, with the USB and Ethernet
//! ports on the right and the USB-C and HDMI ports at the bottom.

use std::geo2d::*;
use std::geo3d::*;
use std::ops::*;

/// The width of the board.
const BOARD_WIDTH = 85mm;

/// The depth of the board.
const BOARD_DEPTH = 56mm;

/// The thickness of the board.
const PCB = 1.4mm;

/// The thickness of the walls.
const WALL = 2mm;

/// The thickness of the floor and the lid.
const FLOOR = 2mm;

/// The gap between the board and the walls.
const GAP = 0.6mm;

/// The height of the standoffs, on which the board sits.
const STANDOFF = 4mm;

/// The height inside the case, from the floor to the lid.
const INNER_HEIGHT = 26mm;

/// The radius of the outer corners of the case.
const CORNER = 4mm;

/// The play between the lip of the lid and the walls.
const PLAY = 0.2mm;

/// The distance, by which the lid is lifted to show the inside.
const EXPLODE = 30mm;

/// The height of the bottom of the board.
fn board_bottom() -> Length {
    return FLOOR + STANDOFF;
}

/// The height of the top of the board, on which the ports sit.
fn board_top() -> Length {
    return board_bottom() + PCB;
}

/// The height of the case without the lid.
fn base_height() -> Length {
    return FLOOR + INNER_HEIGHT;
}

/// Move a part from the bottom left corner of the board to its place in the case.
op on_board(x: Length, y: Length, z = 0mm) {
    @input.translate(x = x - BOARD_WIDTH / 2, y = y - BOARD_DEPTH / 2, z);
}

/// The outline of the inside or, with the walls, the outside of the case.
sketch Outline(grow = 0mm) {
    RoundedRect(
        width  = BOARD_WIDTH + 2 * GAP + 2 * grow,
        height = BOARD_DEPTH + 2 * GAP + 2 * grow,
        radius = CORNER - WALL + grow,
    );
}

/// A box shaped opening in a wall, centered at a point on the board.
part Opening(x: Length, y: Length, z: Length, size_x: Length, size_y: Length, size_z: Length) {
    Cube(size_x, size_y, size_z).on_board(x, y, z);
}

/// The openings for the ports in the walls of the base.
part Openings() {
    // The x and y of the walls on the right, at the bottom and on the left.
    right  = BOARD_WIDTH + GAP + WALL / 2;
    bottom = -GAP - WALL / 2;
    left   = -GAP - WALL / 2;
    depth  = 3 * WALL;

    {
        // Two USB 2.0 and two USB 3.0 ports, and the Ethernet port on the right.
        Opening(
            x      = right,
            y      = [9mm, 27mm],
            z      = board_top() + 8mm,
            size_x = depth,
            size_y = 14.5mm,
            size_z = 17mm,
        );
        Opening(
            x      = right,
            y      = 45.75mm,
            z      = board_top() + 6.75mm,
            size_x = depth,
            size_y = 17mm,
            size_z = 14.5mm,
        );

        // The USB-C power port and the two micro HDMI ports at the bottom.
        Opening(
            x      = 11.2mm,
            y      = bottom,
            z      = board_top() + 1.6mm,
            size_x = 10mm,
            size_y = depth,
            size_z = 4.5mm,
        );
        Opening(
            x      = [26mm, 39.5mm],
            y      = bottom,
            z      = board_top() + 1.75mm,
            size_x = 8mm,
            size_y = depth,
            size_z = 4.5mm,
        );

        // The audio jack at the bottom.
        Cylinder(d = 7mm, h = depth)
            .rotate(x = 90°)
            .on_board(x = 53.5mm, y = bottom, z = board_top() + 3mm);

        // The micro SD card on the left, below the board.
        Opening(
            x      = left,
            y      = 28mm,
            z      = board_bottom() - 1mm,
            size_x = depth,
            size_y = 13mm,
            size_z = 4mm,
        );
    }.union();
}

/// The x and y of the mounting holes of the board.
fn holes_x() -> [Length] {
    return [3.5mm, 61.5mm];
}
fn holes_y() -> [Length] {
    return [3.5mm, 52.5mm];
}

/// The four standoffs with holes for M2.5 screws.
part Standoffs() {
    (Circle(d = 6mm) - Circle(d = 2.2mm))
        .extrude(STANDOFF + 0.1mm)
        .on_board(x = holes_x(), y = holes_y(), z = FLOOR - 0.1mm);
}

/// The base: a box with rounded corners, the standoffs and the openings for the ports.
part Base() {
    box = Outline(grow = WALL).extrude(base_height())
        - Outline().extrude(base_height()).translate(z = FLOOR);

    box | Standoffs() - Openings();
}

/// The lid: a plate with a lip below, vents above the processor and a slot for the GPIO header.
part Lid() {
    lip = (Outline(grow = -PLAY) - Outline(grow = -PLAY - 1.5mm)).extrude(3mm).translate(z = -3mm);

    // Vents above the processor at the middle of the board.
    vents = RoundedRect(width = 2mm, height = 22mm, radius = 1mm)
        .translate(x = [-6..6] * 4mm)
        .on_board(x = 30mm, y = 30mm);

    // A slot for a ribbon cable to the GPIO header at the top.
    slot = RoundedRect(width = 54mm, height = 7mm, radius = 1mm).on_board(x = 32.5mm, y = 52.5mm);

    plate = (Outline(grow = WALL) - vents - slot).extrude(FLOOR);

    (plate | lip).translate(z = base_height() + EXPLODE);
}

/// A simple model of the board of the Raspberry Pi 4.
part PiBoard() {
    (
        RoundedRect(width = BOARD_WIDTH, height = BOARD_DEPTH, radius = 3mm)
            - Circle(d = 2.7mm).on_board(x = holes_x(), y = holes_y())
    ).extrude(PCB).translate(z = board_bottom());
}

/// Simple models of the ports, the GPIO header and the processor on the board.
part PiPorts() {
    z = board_top();
    {
        // USB and Ethernet, which stand out over the right edge.
        Cube(size_x = 17.5mm, size_y = 13.1mm, size_z = 16mm).on_board(
            x = 78.25mm,
            y = [9mm, 27mm],
            z = z + 8mm,
        );
        Cube(size_x = 21mm, size_y = 16mm, size_z = 13.5mm).on_board(
            x = 76.5mm,
            y = 45.75mm,
            z = z + 6.75mm,
        );
        // USB-C, micro HDMI and audio at the bottom edge.
        Cube(size_x = 9mm, size_y = 7.5mm, size_z = 3.2mm).on_board(
            x = 11.2mm,
            y = 3mm,
            z = z + 1.6mm,
        );
        Cube(size_x = 7.5mm, size_y = 6.5mm, size_z = 3mm).on_board(
            x = [26mm, 39.5mm],
            y = 2.5mm,
            z = z + 1.5mm,
        );
        Cylinder(d = 6mm, h = 12mm).rotate(x = 90°).on_board(x = 53.5mm, y = 6mm, z = z + 3mm);
        // The GPIO header and the processor.
        Cube(size_x = 51mm, size_y = 5mm, size_z = 8.5mm).on_board(
            x = 32.5mm,
            y = 52.5mm,
            z = z + 4.25mm,
        );
        Cube(size_x = 15mm, size_y = 15mm, size_z = 2.4mm).on_board(
            x = 30mm,
            y = 30mm,
            z = z + 1.2mm,
        );
    }.union();
}

#[color = "#F2F2F2"]
Base();

#[color = "#C51A4A"]
Lid();

#[color = "#1E7B3A"]
PiBoard();

#[color = "#B8BCC2"]
PiPorts();
