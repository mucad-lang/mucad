// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: MIT

//! A snowflake created using recursion.

const ANGLE     = 60°;
const THICKNESS = 0.5mm;

/// A single recursive branch of a snowflake.
sketch Branch(length: Length, ratio: Scalar, n: Integer, i = 0, j = 1) {
    std::geo2d::Segment(length);

    if i < n {
        i = i + 1;
        l = length / 2 / j / i * ratio;
        Branch(l, ratio, n, i, j = [1..n])
            .rotate([ANGLE, -ANGLE]) // Mirror
            .translate(x = j * length / (n + 1));
    }
}

sketch Snowflake(radius = 30mm, ratio = 100%, n = 2) {
    use std::ops::*;
    branch = Branch(radius, ratio, n, j = [1..n]);
    branch.polar_array(6).buffer(THICKNESS);
}

#[color = "white"]
Snowflake([1..4] / 4).std::ops::align(X).std::ops::center();
