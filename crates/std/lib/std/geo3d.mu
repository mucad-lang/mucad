// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: MIT

//! 3D parts: spheres, cubes, cylinders and tori.

/// Sphere definition
///
/// ```mu,sphere
/// std::geo3d::Sphere(r = 10mm); // With a radius.
/// ```
pub part Sphere(radius: Length) {
    init(diameter: Length) {
        radius = diameter / 2;
    }

    __mu::geo3d::Sphere(radius);
}

/// Cube definition
///
/// ```mu,cube
/// std::geo3d::Cube(s = 10mm); // With a size.
/// // With a size in x, y and z.
/// std::geo3d::Cube(size_x = 10mm, size_y = 5mm, size_z = 3mm).translate(x = 20mm);
/// ```
pub part Cube(size_x: Length, size_y: Length, size_z: Length) {
    init(size: Length) {
        size_x = size;
        size_y = size;
        size_z = size;
    }

    std::geo2d::Rect(width = size_x, height = size_y)
        .std::ops::extrude(height = size_z)
        .std::ops::translate(z = -size_z / 2.0);
}

/// Cylinder definition.
///
/// ```mu,cylinder
/// std::geo3d::Cylinder(r = 10mm, h = 5mm); // With a radius and a height.
/// ```
pub part Cylinder(
    radius_bottom: Length,
    radius_top: Length,
    height: Length,
    offset: Length = 0.0mm,
) {
    /// Initialize by `radius` and `height`. Cylinder will be centered.
    init(radius: Length, height: Length) {
        radius_bottom = radius;
        radius_top    = radius;
        offset        = -height / 2;
    }

    /// Initialize by `radius`, `height` and `offset`.
    init(radius: Length, height: Length, offset: Length) {
        radius_bottom = radius;
        radius_top    = radius;
    }

    /// Initialize by `radius`, `bottom` and `top`.
    init(radius: Length, bottom: Length, top: Length) {
        radius_bottom = radius;
        radius_top    = radius;
        height        = top - bottom;
        offset        = bottom;
    }

    /// Initialize by `diameter` and `height`. Cylinder will be centered.
    init(diameter: Length, height: Length) {
        radius_bottom = diameter / 2.0;
        radius_top    = diameter / 2.0;
        offset        = -height / 2;
    }

    s = radius_top / radius_bottom;
    std::geo2d::Circle(radius = radius_bottom)
        .std::ops::extrude(height, scale = (x = s, y = s))
        .std::ops::translate(z = offset);
}

/// A torus.
///
/// ```mu,torus
/// std::geo3d::Torus(major_radius = 45mm, minor_radius = 5mm);
/// ```
pub part Torus(major_radius: Length, minor_radius: Length) {
    std::geo2d::Circle(radius = minor_radius)
        .std::ops::translate(x = major_radius)
        .std::ops::revolve();
}
