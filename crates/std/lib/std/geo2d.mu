// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: MIT

//! 2D sketches, e.g. circles, rectangles, polygons, gear profiles and text.

/// Circle definition with an offset.
///
/// ```mu,circle
/// use std::geo2d::Circle;
///
/// Circle(r = 10mm); // With a radius.
/// Circle(d = 5mm, center = (x = 20mm, y = 0mm)); // With a diameter, at a center.
/// ```
pub sketch Circle(radius: Length, center = (x = 0.0mm, y = 0.0mm)) {
    init(diameter: Length, center = (x = 0.0mm, y = 0.0mm)) {
        radius = diameter / 2.0;
    }

    __mu::geo2d::Circle(radius).__mu::ops::translate(x = center.x, y = center.y, z = 0mm);
}

/// A frame with a thickness.
///
/// ```mu,frame
/// std::geo2d::Frame(width = 30mm, height = 20mm, thickness = 2mm);
/// ```
pub sketch Frame(width: Length, height: Length, thickness: Length) {
    std::assert(thickness > 0.0mm, "Thickness must be a positive number (thickness = {thickness})");
    Rect(width, height) - Rect(width = width - 2 * thickness, height = height - 2 * thickness);
}

/// A regular hexagon.
///
/// ```mu,hexagon
/// std::geo2d::Hexagon(radius = 10mm);
/// ```
pub sketch Hexagon(radius: Length) {
    Ngon(6, radius);
}

/// The profile of an involute spur gear with the standard pressure angle of 20°.
///
/// Two gears mesh, if they have the same module and pressure angle.
/// The backlash is the play between their teeth, the clearance the gap between the tips of
/// the teeth of one gear and the root circle of the other.
///
/// ```mu,involute_gear_profile
/// std::geo2d::InvoluteGearProfile(module = 2mm, teeth = 20);
/// ```
#[introduced("0.7.0")]
#[experimental]
pub sketch InvoluteGearProfile(
    module: Length,
    teeth: Integer,
    pressure_angle = 20°,
    backlash       = 0mm,
    clearance: Length,
) {
    /// The clearance of a quarter of the module, like in OpenSCAD.
    init(module: Length, teeth: Integer, pressure_angle = 20°, backlash = 0mm) {
        clearance = module / 4;
    }

    /// The radius of the pitch circle, at which two gears roll on each other.
    prop pitch_radius = module * teeth / 2.0;
    /// The radius of the tips of the teeth.
    prop outer_radius = pitch_radius + module;
    /// The angle between two teeth.
    prop tooth_angle = 360° / teeth;
    /// The distance between two teeth at the pitch circle, the circular pitch.
    prop tooth_distance = (outer_radius - pitch_radius) * math::PI;

    __mu::geo2d::InvoluteGearProfile(module, teeth, pressure_angle, backlash, clearance);
}

/// A line between two points, or a horizontal or vertical line of a width or a height.
///
/// ```mu,line?mode=todo
/// std::geo2d::Line(width  = 20mm); // A horizontal line.
/// std::geo2d::Line(height = 10mm, x = 5mm); // A vertical line.
/// ```
#[deprecated(since = "0.7.1", note = "Use `std::geo2d::Segment` instead", removal_in = "0.8.0")]
pub sketch Line(p0: Vec2, p1: Vec2) {
    init(width: Length, y = 0.0mm) {
        p0 = (x = -width / 2mm, y = y / 1mm);
        p1 = (x = width / 2mm, y = y / 1mm);
    }

    init(height: Length, x = 0.0mm) {
        p0 = (x = x / 1mm, y = -height / 2mm);
        p1 = (x = x / 1mm, y = height / 2mm);
    }

    init(width: Length, p: (x: Length, y: Length)) {
        p0 = (x = p.x / 1mm, y = p.y / 1mm);
        p1 = (x = (p.x + width) / 1mm, y = p.y / 1mm);
    }

    __mu::geo2d::Segment(x0 = p0.x * 1mm, y0 = p0.y * 1mm, x1 = p1.x * 1mm, y1 = p1.y * 1mm);
}

/// A linear segments defined by two points.
///
/// ```mu,line?mode=todo
/// std::geo2d::Segment(width  = 20mm); // A horizontal segment.
/// std::geo2d::Segment(height = 10mm, x = 5mm); // A vertical segment.
/// ```
#[experimental]
pub sketch Segment(x0: Length, y0: Length, x1: Length, y1: Length) {
    init(length: Length, angle = 0°) {
        x0 = 0mm;
        y0 = 0mm;
        x1 = length * math::cos(angle);
        y1 = length * math::sin(angle);
    }

    /// Centered horizontal segment.
    init(width: Length, y = 0.0mm) {
        x0 = -width / 2;
        y0 = y;
        x1 = width / 2;
        y1 = y;
    }

    /// Centered vertical segment.
    init(height: Length, x = 0.0mm) {
        x0 = x;
        y0 = -height / 2;
        x1 = x;
        y1 = height / 2;
    }

    __mu::geo2d::Segment(x0, y0, x1, y1);
}

/// A regular convex polygon with `n` corners.
///
/// ```mu,ngon
/// std::geo2d::Ngon(n = 5, radius = 10mm);
/// ```
pub sketch Ngon(n: Integer, radius: Length) {
    std::assert(n > 2, "N must be at least 3.");
    __mu::geo2d::Ngon(n, radius);
}

/// Rectangle definition.
///
/// ```mu,rect
/// use std::geo2d::Rect;
///
/// Rect(width = 10mm, height = 5mm);      // Centered, with a width and a height.
/// Rect(size  = 4mm).translate(x = 15mm); // A square.
/// ```
pub sketch Rect(width: Length, height: Length, x: Length, y: Length) {
    init(width: Length, height: Length) {
        x = -width / 2.0;  // center x
        y = -height / 2.0; // center y
    }

    init(size: Length) {
        width  = size;
        height = size;
        x      = -size / 2.0; // center x
        y      = -size / 2.0; // center y
    }

    __mu::geo2d::Rect(width, height, x, y);
}

/// A ring between an outer and an inner circle.
///
/// ```mu,ring
/// std::geo2d::Ring(outer_radius   = 10mm, inner_radius = 8mm);
/// std::geo2d::Ring(outer_diameter = 10mm, thickness    = 1mm).translate(x = 25mm);
/// ```
pub sketch Ring(outer_radius: Length, inner_radius: Length) {
    init(outer_radius: Length, thickness: Length) {
        inner_radius = outer_radius - thickness;
    }

    init(outer_diameter: Length, inner_diameter: Length) {
        outer_radius = outer_diameter / 2;
        inner_radius = inner_diameter / 2;
    }

    init(outer_diameter: Length, thickness: Length) {
        inner_radius = outer_diameter / 2 - thickness;
        outer_radius = outer_diameter / 2;
    }

    Circle(radius = outer_radius) - Circle(radius = inner_radius);
}

/// A rounded rectangle.
///
/// ```mu,rounded_rect
/// // Centered, with a width, a height and a radius of the corners.
/// std::geo2d::RoundedRect(width = 20mm, height = 10mm, radius = 2mm);
/// ```
pub sketch RoundedRect(
    width: Length,
    height: Length,
    x: Length,
    y: Length,
    radius_bottom_left  = 0mm,
    radius_bottom_right = 0mm,
    radius_top_left     = 0mm,
    radius_top_right    = 0mm,
) {
    init(width: Length, height: Length, radius: Length) {
        x = -width / 2.0;  // center x
        y = -height / 2.0; // center y
        radius_bottom_left  = radius;
        radius_bottom_right = radius;
        radius_top_left     = radius;
        radius_top_right    = radius;
    }

    init(size: Length, radius: Length) {
        width  = size;
        height = size;
        x      = -size / 2.0; // center x
        y      = -size / 2.0; // center y
        radius_bottom_left  = radius;
        radius_bottom_right = radius;
        radius_top_left     = radius;
        radius_top_right    = radius;
    }

    init(
        size: Length,
        radius_bottom_left  = 0.01mm,
        radius_bottom_right = 0.01mm,
        radius_top_left     = 0.01mm,
        radius_top_right    = 0.01mm,
    ) {
        width  = size;
        height = size;
        x      = -size / 2.0; // center x
        y      = -size / 2.0; // center y
    }

    std::assert(radius_bottom_left + radius_bottom_right <= width);
    std::assert(radius_top_left + radius_top_right <= width);
    std::assert(radius_bottom_left + radius_top_left <= height);
    std::assert(radius_bottom_right + radius_top_right <= height);

    {
        Circle(radius_bottom_left, (x = x + radius_bottom_left, y = y + radius_bottom_left));
        Circle(
            radius_bottom_right,
            (x = x + width - radius_bottom_right, y = y + radius_bottom_right),
        );
        Circle(radius_top_left, (x = x + radius_top_left, y = y + height - radius_top_left));
        Circle(
            radius_top_right,
            (x = x + width - radius_top_right, y = y + height - radius_top_right),
        );
    }.std::ops::hull()
}

/// Circle sector definition.
///
/// ```mu,sector
/// std::geo2d::Sector(radius = 10mm, start = 0°,  end    = 90°);
/// std::geo2d::Sector(radius = 10mm, angle = 60°, offset = 180°); // Centered at 180°.
/// ```
pub sketch Sector(radius: Length, start: Angle, end: Angle) {
    init(radius: Length, angle: Angle, offset = 0°) {
        start = offset - angle / 2;
        end   = offset + angle / 2;
    }

    __mu::geo2d::Sector(radius, start, end);
}

/// The profile of a gear with sinusoidal teeth.
///
/// ```mu,sinusoidal_gear_profile
/// std::geo2d::SinusoidalGearProfile(module = 1mm, teeth = 12);
/// ```
pub sketch SinusoidalGearProfile(module: Length, teeth: Integer, roundness = 0.5, stretch = 0.5) {
    prop pitch_radius = module * teeth;
    prop outer_radius = pitch_radius + module;
    prop tooth_angle  = 360° / teeth;

    __mu::geo2d::SinusoidalGearProfile(module, teeth, roundness, stretch);
}

/// Text definition.
///
/// ```mu,text?mode=todo
/// std::geo2d::Text(height = 10mm, text = "µcad");
/// ```
#[experimental]
pub sketch Text(height: Length, text: String, font_file = "") {
    __mu::geo2d::Text(height, text, font_file);
}

/// A path like the `d` attribute of an SVG path, with coordinates in millimeters.
///
/// A closed path is a polygon, an open path consists of lines. The y axis is flipped, because it
/// points down in SVG and up in µcad, so that a path of an SVG file is not upside down.
///
/// ```mu,svg_path
/// std::geo2d::SvgPath(d = "M 0 0 L 10 0 L 10 10 Z"); // A triangle.
/// // An open curve as lines.
/// std::geo2d::SvgPath(d = "M 0 0 C 5 10 15 10 20 0", closed = false).translate(x = 15mm);
/// // A triangle without flipping the y axis.
/// std::geo2d::SvgPath(d = "M 0 0 L 10 0 L 10 10 Z", flip = false).translate(x = 40mm);
/// ```
pub sketch SvgPath(d: String, closed: Bool = true, flip: Bool = true) {
    __mu::geo2d::SvgPath(d, closed, flip);
}
