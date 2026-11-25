// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: MIT

//! An example to show how list expansion and 3D hull operation can be used to construct a rounded cube.

part RoundedCube(size: Length, radius: Length) {
    w = [-1, 1] * (size / 2 - radius);
    std::geo3d::Sphere(radius)
        .translate(x = w, y = w, z = w)
        .hull();
}

RoundedCube(20mm, 2mm);
