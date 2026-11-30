// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: MIT

//! Aluminum T-slot profiles of the 40mm grid with slot 8, e.g. 40x40 and 40x80.
//!
//! A profile is made of square cells of 40mm. Each cell has a center bore for a tapped M8 end
//! screw and four hollow chambers in its corners. Each outer face of a cell has a T-slot: a
//! narrow opening behind a lip and a wider chamber below, which takes T-nuts and screw heads.
//!
//! The dimensions follow the common slot 8 profiles, rounded for simplicity.

use std::geo2d::*;
use std::ops::*;

/// The grid size of a cell.
const GRID = 40mm;

/// The width of the slot opening.
const SLOT = 8.2mm;

/// The thickness of the lip at the slot opening.
const LIP = 3mm;

/// The width of the chamber behind the lip.
const CHAMBER = 16mm;

/// The depth of the slot from the face to the bottom of the chamber.
const DEPTH = 12.2mm;

/// The diameter of the center bore.
const BORE = 6.8mm;

/// The size of the hollow chambers in the corners of a cell.
const HOLLOW = 7mm;

/// A T-slot at the top face of a cell, which is centered at the origin.
///
/// The chamber narrows from the lip to its bottom like a dovetail.
sketch TSlot() {
    face    = GRID / 2;
    opening = Rect(width = SLOT, height = LIP + 1mm, x = -SLOT / 2, y = face - LIP);
    chamber = {
        Rect(width = CHAMBER, height = 2mm,   x = -CHAMBER / 2, y = face - LIP - 2mm);
        Rect(width = SLOT,    height = 0.1mm, x = -SLOT / 2,    y = face - DEPTH);
    }.hull();
    opening | chamber;
}

/// The cuts of the cell `(cx, cy)` of a profile of `nx` by `ny` cells: the center bore, the
/// hollow corner chambers and a T-slot at each outer face.
sketch CellCuts(cx: Integer, cy: Integer, nx: Integer, ny: Integer) {
    pos     = [-1, 1] * GRID * 34%;
    bore    = Circle(d = BORE);
    hollows = RoundedRect(size = HOLLOW, radius = 1.5mm).translate(
        x = pos,
        y = pos,
    );
    slot = TSlot();
    {
        bore;
        hollows;
        if cy == ny - 1 {
            slot;
        }
        if cy == 0 {
            slot.rotate(180°);
        }
        if cx == nx - 1 {
            slot.rotate(-90°);
        }
        if cx == 0 {
            slot.rotate(90°);
        }
    }
    .union()
    .translate(x = (cx + 0.5) * GRID - nx * GRID / 2, y = (cy + 0.5) * GRID - ny * GRID / 2);
}

/// The cross section of a profile of `nx` by `ny` cells, centered at the origin.
sketch ProfileSection(nx = 1, ny = 1) {
    RoundedRect(width = nx * GRID, height = ny * GRID, radius = 1.5mm)
        - CellCuts(cx = [0..nx - 1], cy = [0..ny - 1], nx, ny);
}

/// An aluminum profile of `nx` by `ny` cells and a `length` along the Z axis.
part AluminumProfile(nx = 1, ny = 1, length = 100mm) {
    ProfileSection(nx, ny).extrude(length);
}

#[color = "#C9CDD2"]
AluminumProfile([1..2], [1..2]).distribute_grid(200mm, 200mm, 2 , 2); // 40x40
