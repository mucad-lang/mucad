// Copyright © 2025-2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! 2D Geometry

mod align;
pub mod bezier;
mod bounds;
mod circle;
mod collection;
mod geometry;
mod primitives;
mod reflect;
mod segment;
mod size;

use crate::*;

pub use align::*;
pub use bounds::*;
pub use circle::*;
pub use collection::*;
use geo::AffineTransform;
pub use geometry::*;
pub use primitives::*;
pub use reflect::*;
pub use segment::*;
pub use size::*;

pub use geo::{BooleanOps, Buffer, ConvexHull};

/// Forward type from `geo::Coord`;
pub type Coord = geo::Coord<Scalar>;

/// Trait to return all points of 2D geometry.
pub trait FetchPoints2D {
    /// Returns all points.
    fn fetch_points_2d(&self) -> Vec<DVec2>;
}

/// Transformed version of a 2D geometry.
pub trait Transformed2D<T = Self> {
    /// Transform from matrix.
    fn transformed_2d(&self, mat: &DMat3) -> T;
}

/// Convert a [`DMat3`]` into an affine transform.
pub(crate) fn mat3_to_affine_transform(mat: &DMat3) -> AffineTransform {
    geo::AffineTransform::new(
        mat.x_axis.x,
        mat.y_axis.x,
        mat.z_axis.x,
        mat.x_axis.y,
        mat.y_axis.y,
        mat.z_axis.y,
    )
}

/// Iterator over `n` points of a regular convex polygon (Ngon).
pub struct NgonIterator {
    /// Number of points.
    n: u32,
    /// Current point.
    i: u32,
}

impl NgonIterator {
    /// Create new iterator.
    pub fn new(n: u32) -> Self {
        Self { n, i: 0 }
    }
}

impl Iterator for NgonIterator {
    type Item = geo::Coord<Scalar>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.i < self.n {
            use std::f64::consts::PI;
            let angle = 2.0 * PI * (self.i as f64) / (self.n as f64);
            self.i += 1;
            Some(geo::coord! {x: angle.cos(), y: angle.sin() })
        } else {
            None
        }
    }
}

/// An iterator that iterates over grid cells of a rectangle.
pub struct GridCells {
    rect: Rect,
    rows: Integer,
    columns: Integer,
    current: Integer,
}

impl GridCells {
    /// Construct new grid cell iterator.
    pub fn new(rect: Rect, rows: Integer, columns: Integer) -> Self {
        Self {
            rect,
            rows,
            columns,
            current: 0,
        }
    }
}

impl Iterator for GridCells {
    type Item = Rect;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current >= self.rows * self.columns {
            return None;
        }

        let cell_width = self.rect.width() / self.columns as Scalar;
        let cell_height = self.rect.height() / self.rows as Scalar;

        let row = self.current / self.columns;
        let col = self.current % self.columns;
        let x = self.rect.min().x + col as Scalar * cell_width;
        let y = self.rect.min().y + row as Scalar * cell_height;

        self.current += 1;

        Some(Rect::new(
            geo::coord! {x: x, y: y},
            geo::coord! {x: x + cell_width, y: y + cell_height},
        ))
    }
}
