// Copyright © 2025-2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! 3D extrusion algorithm.

use geo::{MultiPolygon, TriangulateEarcut};

use crate::*;

/// The transform of a 2D profile to `angle` around the Z axis, e.g. to revolve it.
///
/// The profile's X is the distance from the axis and its Y the height (Z).
/// A positive angle rotates counter-clockwise (right-hand rule), from the X towards the Y axis.
fn revolve_matrix(angle: Angle) -> DMat4 {
    // Columns: X stays X, Y becomes Z, Z becomes Y.
    let profile_to_xz = DMat4::from_cols_array(&[
        1.0, 0.0, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0, //
        0.0, 1.0, 0.0, 0.0, //
        0.0, 0.0, 0.0, 1.0, //
    ]);
    DMat4::from_rotation_z(angle.0) * profile_to_xz
}

/// Extrude.
pub trait Extrude {
    /// Extrude a single slice of the geometry with top and bottom plane.
    fn extrude_slice(&self, m_a: &DMat4, m_b: &DMat4) -> TriangleMesh;

    /// Generate the cap geometry.
    fn cap(&self, _m: &DMat4, _bottom: bool) -> TriangleMesh {
        TriangleMesh::default()
    }

    /// Perform a helix/spiral‐extrusion: rotate profile while translating upward,
    /// with varying radius from inner_radius to outer_radius and a given number of full turns.
    /// `height` = total vertical height of the helix.
    /// `inner_radius` = distance of the profile from the axis at the start (bottom) of the helix.
    /// `outer_radius` = distance of the profile from the axis at the end (top) of the helix.
    /// `turns` = number of full revolutions (2π each) over the height.
    /// `segments_per_turn` = subdivisions per turn.
    fn spiralize(
        &self,
        height: Scalar,
        inner_radius: Scalar,
        outer_radius: Scalar,
        turns: Scalar,
        segments_per_turn: usize,
    ) -> WithBounds3D<TriangleMesh> {
        let mut mesh = TriangleMesh::default();

        if segments_per_turn < 2 || turns <= 0.0 {
            return WithBounds3D::default();
        }

        // total number of segments
        let total_segments = (turns * segments_per_turn as Scalar).round() as usize;
        if total_segments < 1 {
            return WithBounds3D::default();
        }

        // rotation angle per segment
        let total_angle = turns * 2.0 * std::f64::consts::PI;
        let delta_angle = total_angle / (total_segments as Scalar);

        // height translation per segment
        let delta_height = height / (total_segments as Scalar);

        // radius interpolation per segment
        let delta_radius = (outer_radius - inner_radius) / (total_segments as Scalar);

        // Generate transforms: move the profile away from the axis and upward, then rotate.
        let transforms: Vec<DMat4> = (0..=total_segments)
            .map(|i| {
                let angle_i = delta_angle * (i as Scalar);
                let height_i = delta_height * (i as Scalar);
                let radius_i = inner_radius + delta_radius * (i as Scalar);

                // Rotate around the Z axis like `revolve_extrude`,
                // where the profile's X is the distance from the axis and its Y is the height.
                revolve_matrix(Angle(angle_i))
                    * DMat4::from_translation(DVec3::new(radius_i, height_i, 0.0))
            })
            .collect();

        // For each segment, extrude between slice i and i+1
        for i in 0..total_segments {
            let m_a = &transforms[i];
            let m_b = &transforms[i + 1];
            // The profile's normal points against the sweep, so slices run backwards.
            let slice = self.extrude_slice(m_b, m_a);
            mesh.append(&slice);
        }

        // Optionally cap start and end
        {
            let m_start = &transforms[0];
            let m_end = transforms.last().expect("Transform");
            mesh.append(&self.cap(m_start, false));
            mesh.append(&self.cap(m_end, true));
        }

        let bounds = mesh.calc_bounds_3d();
        mesh.repair(&bounds);
        WithBounds3D::new(mesh, bounds)
    }
}

impl Extrude for LineString {
    fn extrude_slice(&self, m_a: &DMat4, m_b: &DMat4) -> TriangleMesh {
        let mut mesh = TriangleMesh::default();

        let points = self.points();
        let len = points.len();
        if len < 2 {
            return mesh; // Not enough points to extrude
        }
        // Reserve space for positions and indices
        mesh.positions.reserve(len * 2); // each point produces 2 vertices
        mesh.triangle_indices.reserve(len * 2); // each side produces 2 triangles

        let m_a = m_a.as_mat4();
        let m_b = m_b.as_mat4();

        // Interleave bottom and top vertex positions
        for point in points {
            let point = Vec3::new(point.x() as f32, point.y() as f32, 0.0_f32);
            mesh.positions.push(m_a.project_point3(point)); // bottom
            mesh.positions.push(m_b.project_point3(point)); // top
        }

        let range = if self.is_closed() {
            0..len
        } else {
            0..(len - 1)
        };

        for i in range {
            let next = (i + 1) % len;

            let bl = (i * 2) as u32;
            let br = (next * 2) as u32;
            let tl = bl + 1;
            let tr = br + 1;
            mesh.triangle_indices.push(Triangle(bl, br, tr));
            mesh.triangle_indices.push(Triangle(bl, tr, tl));
        }

        mesh
    }
}

impl Extrude for Polygon {
    fn extrude_slice(&self, m_a: &DMat4, m_b: &DMat4) -> TriangleMesh {
        let mut mesh = TriangleMesh::default();
        mesh.append(&self.exterior().extrude_slice(m_a, m_b));
        for interior in self.interiors() {
            mesh.append(&interior.extrude_slice(m_a, m_b));
        }
        mesh
    }

    fn cap(&self, m: &DMat4, flip: bool) -> TriangleMesh {
        let raw_triangulation = self.earcut_triangles_raw();
        let m = m.as_mat4();

        TriangleMesh {
            positions: raw_triangulation
                .vertices
                .iter()
                .map(|chunk| m.project_point3(Vec3::new(chunk[0] as f32, chunk[1] as f32, 0.0_f32)))
                .collect(),
            normals: None,
            triangle_indices: raw_triangulation
                .triangle_indices
                .as_slice()
                .as_chunks::<3>()
                .0
                .iter()
                .map(|chunk| match flip {
                    true => Triangle(chunk[2] as u32, chunk[1] as u32, chunk[0] as u32),
                    false => Triangle(chunk[0] as u32, chunk[1] as u32, chunk[2] as u32),
                })
                .collect(),
        }
    }
}

impl Extrude for MultiPolygon {
    fn extrude_slice(&self, m_a: &DMat4, m_b: &DMat4) -> TriangleMesh {
        let mut mesh = TriangleMesh::default();
        self.iter().for_each(|polygon| {
            mesh.append(&polygon.extrude_slice(m_a, m_b));
        });
        mesh
    }

    fn cap(&self, m: &DMat4, flip: bool) -> TriangleMesh {
        let mut mesh = TriangleMesh::default();
        self.iter().for_each(|polygon| {
            mesh.append(&polygon.cap(m, flip));
        });
        mesh
    }
}

impl Extrude for Geometries2D {
    fn extrude_slice(&self, m_a: &DMat4, m_b: &DMat4) -> TriangleMesh {
        let multi_polygon: MultiPolygon = self.clone().into();
        multi_polygon.extrude_slice(m_a, m_b)
    }

    fn cap(&self, m: &DMat4, flip: bool) -> TriangleMesh {
        let multi_polygon: MultiPolygon = self.clone().into();
        multi_polygon.cap(m, flip)
    }
}
