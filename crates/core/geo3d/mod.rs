// Copyright © 2025-2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! 3D Geometry

mod align;
mod bounds;
mod collection;
mod extrude;
mod geometry;
mod mesh;
mod plane;
mod reflect;
mod triangle;
mod vertex;

pub use align::*;
pub use bounds::*;
pub use collection::*;
pub use extrude::*;
use geo::CoordsIter;
pub use geometry::*;
pub use manifold_rust::manifold::Manifold;
pub use mesh::TriangleMesh;
pub use plane::Plane;
pub use reflect::*;
pub use vertex::Vertex;

use manifold_rust::{
    linalg::Vec2,
    types::{Polygons, SimplePolygon},
};

use crate::{LineString, MultiPolygon, Polygon};

/// Convert something into manifold polygons.
pub trait ToPolygons {
    /// Convert into a polygon.
    fn to_polygons(&self) -> Polygons;
}

impl ToPolygons for Polygon {
    fn to_polygons(&self) -> Polygons {
        fn line_string_to_simple_polygon(line_string: &LineString) -> SimplePolygon {
            line_string
                .coords_iter()
                .map(|coord| Vec2::new(coord.x, coord.y))
                .collect()
        }
        use geo::BooleanOps;
        self.rings().map(line_string_to_simple_polygon).collect()
    }
}

impl ToPolygons for MultiPolygon {
    fn to_polygons(&self) -> Polygons {
        self.iter()
            .flat_map(|polygon| polygon.to_polygons())
            .collect()
    }
}

#[test]
fn test_mesh_volume() {
    let manifold = Manifold::sphere(1.0, 512);
    let mesh = TriangleMesh::from(manifold.get_mesh_gl(0));

    let volume = mesh.volume();
    assert!((volume - 4.0 / 3.0 * std::f64::consts::PI).abs() < 1e-3);
}
