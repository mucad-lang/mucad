// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: MIT

//! A M6 cylinder head screw with a Torx (hexalobular) socket.
//!
//! The thread is the ISO metric profile of the sketch `IsoThreadProfile`, swept along a helix.

use std::math::sqrt;
use std::ops::spiralize;

/// The basic ISO metric thread profile (ISO 68-1) of one turn.
sketch IsoThreadProfile(pitch: Length, overlap = 0.05mm) {
    h     = sqrt(3.0) / 2.0 * pitch; // Height of the fundamental triangle.
    depth = 5.0 / 8.0 * h;     // Depth of the thread.
    root  = 3.0 / 4.0 * pitch; // Width of the tooth at the minor diameter.
    crest = pitch / 8.0;       // Width of the flat crest at the major diameter.

    {
        Rect(width = overlap, height = root,  x = -overlap,        y = -root / 2.0);
        Rect(width = overlap, height = crest, x = depth - overlap, y = -crest / 2.0);
    }.hull();
}

/// A right-hand ISO metric external thread from Z = 0 to Z = `length`, with a 45° chamfer.
part MetricThread(diameter: Length, pitch: Length, length: Length) {
    depth  = 5.0 / 8.0 * sqrt(3.0) / 2.0 * pitch;
    r      = diameter / 2.0;
    r_core = r - depth; // Radius of the minor diameter.

    // The helix starts one turn below and ends one turn above, the ends are trimmed.
    turns  = length / pitch + 2.0;
    thread = IsoThreadProfile(pitch)
        .spiralize(
            inner_radius = r_core,
            outer_radius = r_core,
            angle        = turns * 360°,
            height       = turns * pitch,
        )
        .translate(z = -pitch);

    core = std::geo3d::Cylinder(radius = r_core, bottom = 0mm, top = length);

    // The envelope of the thread: a chamfer at the bottom and a cylinder above.
    r_trim   = r + 0.1mm;
    chamfer  = std::geo3d::Cylinder(radius_bottom = r_core, radius_top = r_trim, height = depth);
    envelope = chamfer | std::geo3d::Cylinder(radius = r_trim, bottom = depth, top = length);

    (core | thread) & envelope;
}

/// A hexalobular (Torx) socket with the point-to-point diameter `a` and the inner diameter `b`.
sketch Hexalobular(a: Length, b: Length) {
    use std::ops::polar_array;

    r_lobe  = a * 11%; // Radius of the lobe tips.
    r_flute = a * 18%; // Radius of the flutes.

    lobes  = Circle(radius = r_lobe).polar_array(6, a / 2.0 - r_lobe).hull();
    flutes = Circle(radius = r_flute).polar_array(6, b / 2.0 + r_flute).rotate(30°);

    #[resolution = 400%]
    lobes - flutes;
}

/// A cylinder head screw with a hexalobular socket after DIN EN ISO 14579, the default is a M6x20.
///
/// The head is on top of the XY plane, the shank below.
part TorxCylinderScrew(
    d      = 6mm,
    pitch  = 1mm,
    length = 20mm,
    d_k    = 10mm,
    k      = 6mm,
    a      = 5.575mm,
    b      = 3.99mm,
    t      = 2.5mm,
) {
    // The head with a small chamfer at the top edge.
    c    = 0.4mm;
    head = std::geo3d::Cylinder(radius = d_k / 2.0, bottom = 0mm, top = k - c)
        | std::geo3d::Cylinder(
            radius_bottom = d_k / 2.0,
            radius_top    = d_k / 2.0 - c,
            height        = c,
            offset        = k - c,
        );

    socket = Hexalobular(a, b).extrude(height = t + 1mm).translate(z = k - t);

    shank = MetricThread(diameter = d, pitch, length).translate(z = -length);

    (head - socket) | shank;
}

TorxCylinderScrew();
