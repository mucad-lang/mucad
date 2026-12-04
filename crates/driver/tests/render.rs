// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Rendering of compiled sources with a render cache, e.g. in the viewer.

use mucad_core::DVec3;
use mucad_driver::{Compiler, prelude as mu};

/// A compiler and a renderer with a render cache, which are kept between compilations.
struct Session {
    compiler: Compiler,
    renderer: mu::render::Renderer,
}

impl Session {
    fn new() -> Self {
        Self {
            compiler: Compiler::from_config(&mu::DriverConfig {
                search_paths: vec!["../std/lib".into()],
                ..Default::default()
            }),
            renderer: mu::render::Renderer::new()
                .with_cache(mu::SharedMut::new(mu::render::RenderCache::new())),
        }
    }

    fn render(&mut self, code: &str) -> mu::render::GeometryTree {
        let (model, diags) = self.compiler.compile(code).expect("A model");
        assert!(!diags.has_errors(), "{diags:?}");
        let (tree, issues) = self.renderer.render(&model).expect("A geometry tree");
        assert!(!issues.has_errors(), "{issues:?}");
        tree
    }
}

/// A changed source is rendered again, although its model tree has the same structure.
#[test]
fn render_changed_source() {
    let mut session = Session::new();
    let small = session.render("Circle(radius = 1mm);");
    let large = session.render("Circle(radius = 5mm);");

    assert_ne!(small.root().hash, large.root().hash);
    assert!((small.bounds().max.x - 1.0).abs() < 1e-6);
    assert!((large.bounds().max.x - 5.0).abs() < 1e-6);
}

/// An unchanged source has the same hashes, so its geometry is taken from the render cache.
#[test]
fn render_unchanged_source() {
    let mut session = Session::new();
    let first = session.render("Circle(radius = 1mm);");
    let second = session.render("Circle(radius = 1mm);");

    assert_eq!(first.root().hash, second.root().hash);
    assert_eq!(first.bounds().max, second.bounds().max);
}

/// The hash of a node contains the hashes of its children.
#[test]
fn render_changed_child() {
    let mut session = Session::new();
    let first = session.render("{ Circle(radius = 1mm); Rect(2mm); }");
    let second = session.render("{ Circle(radius = 1mm); Rect(3mm); }");

    assert_ne!(first.root().hash, second.root().hash);
    assert!(
        (second.bounds().max.x - 1.5).abs() < 1e-6,
        "{:?}",
        second.bounds()
    );
}

/// The bounds of the rendered geometry of `code`, which uses `std::ops`.
fn ops_bounds(code: &str) -> mucad_core::Bounds3D {
    let tree = Session::new().render(&format!("use std::ops::*;\n{code}"));
    tree.bounds()
}

fn assert_bounds(code: &str, min: impl Into<DVec3>, max: impl Into<DVec3>) {
    let bounds = ops_bounds(code);
    let (actual_min, actual_max) = bounds.min_max();
    let close = |a: &DVec3, b: DVec3| {
        (a.x - b[0]).abs() < 1e-6 && (a.y - b[1]).abs() < 1e-6 && (a.z - b[2]).abs() < 1e-6
    };
    assert!(
        close(actual_min, min.into()) && close(actual_max, max.into()),
        "{code}: {actual_min:?} {actual_max:?}"
    );
}

/// Models are aligned one after another with spacing.
#[test]
fn render_align() {
    assert_bounds(
        "Circle(radius = [1, 2]mm).align(std::math::X, 1mm);",
        [0.0, -2.0, 0.0],
        [7.0, 2.0, 0.0],
    );
}

/// Mirror keeps the original, reflect only keeps the reflection.
#[test]
fn render_mirror_reflect() {
    assert_bounds(
        "Circle(radius = 1mm).translate(x = 3mm).mirror(n = std::math::X);",
        [-4.0, -1.0, 0.0],
        [4.0, 1.0, 0.0],
    );
    assert_bounds(
        "Circle(radius = 1mm).translate(x = 3mm).reflect(n = std::math::X);",
        [-4.0, -1.0, 0.0],
        [-2.0, 1.0, 0.0],
    );
    assert_bounds(
        "std::geo3d::Cube(2mm).translate(z = 3mm).mirror(n = std::math::Z);",
        [-1.0, -1.0, -4.0],
        [1.0, 1.0, 4.0],
    );
}

/// Copies of a model are distributed in the cells of a grid.
#[test]
fn render_multiply_distribute_grid() {
    let tree = Session::new().render("Circle(radius = 1mm).std::ops::multiply(3);");
    assert_eq!(tree.root().outputs.len(), 3);

    assert_bounds(
        "Circle(radius = 1mm).multiply(4).distribute_grid(size = 10mm, rows = 2, columns = 2);",
        [-3.5, -3.5, 0.0],
        [3.5, 3.5, 0.0],
    );
}

/// A profile is turned around the axis at a distance and moved along the axis.
#[test]
fn render_spiralize() {
    assert_bounds(
        "Circle(radius = 1mm).spiralize(inner_radius = 5mm, outer_radius = 5mm, angle = 360°, height = 10mm);",
        [-6.0, -6.0, -1.0],
        [6.0, 6.0, 11.0],
    );
    // The distance from the axis grows from the inner to the outer radius:
    // after half a turn, the profile is at a distance of 4mm on the other side.
    let bounds = ops_bounds(
        "Circle(radius = 1mm).spiralize(inner_radius = 2mm, outer_radius = 4mm, angle = 180°, height = 4mm);",
    );
    let (min, max) = bounds.min_max();
    assert!((min.x + 5.0).abs() < 1e-6, "{min:?}");
    assert!(
        (min.z + 1.0).abs() < 1e-6 && (max.z - 5.0).abs() < 1e-6,
        "{min:?} {max:?}"
    );
}

/// A box of 10 × 1 × 2 mm with its corner at the origin, rotated by `rotation`.
fn rotated_box(rotation: &str) -> String {
    format!(
        "Rect(width = 10mm, height = 1mm, x = 0mm, y = 0mm)\
            .extrude(height = 2mm).rotate({rotation});"
    )
}

/// The size of the bounds in X, Y and Z, rounded to 1/1000 mm.
fn size(tree: &mu::render::GeometryTree) -> [f64; 3] {
    let bounds = tree.bounds();
    let round = |value: f64| (value * 1000.0).round() / 1000.0;
    [
        round(bounds.max.x - bounds.min.x),
        round(bounds.max.y - bounds.min.y),
        round(bounds.max.z - bounds.min.z),
    ]
}

/// Rotations are right-handed and Euler angles follow FreeCAD: roll about X, then pitch about Y,
/// then yaw about Z, the axes stay fixed.
#[test]
fn render_rotate_conventions() {
    let mut session = Session::new();
    for (rotation, expected) in [
        // Counter-clockwise about the X axis: Y becomes Z.
        ("roll = 90°", [10.0, 2.0, 1.0]),
        // Counter-clockwise about the Z axis: X becomes Y.
        ("yaw = 90°", [1.0, 10.0, 2.0]),
        // First roll (Y becomes Z), then yaw (X becomes Y).
        ("roll = 90°, yaw = 90°", [2.0, 10.0, 1.0]),
        ("xyz = (x = 90°, y = 0°, z = 90°)", [2.0, 10.0, 1.0]),
        // First about Z (X becomes Y), then about X (Y becomes Z).
        ("zyx = (x = 90°, y = 0°, z = 90°)", [1.0, 2.0, 10.0]),
        ("zyx = (x = 90°, y = 0°, z = 0°)", [10.0, 2.0, 1.0]),
    ] {
        let tree = session.render(&rotated_box(rotation));
        assert_eq!(size(&tree), expected, "rotate({rotation})");
    }

    // Counter-clockwise: the box rotated about Z lies on the negative X side.
    let tree = session.render(&rotated_box("yaw = 90°"));
    assert!(tree.bounds().max.x < 1e-6, "{:?}", tree.bounds());
}

/// A positive angle revolves and spirals counter-clockwise about the Z axis, from X towards Y.
#[test]
fn render_revolve_and_spiral_direction() {
    let mut session = Session::new();
    for code in [
        "Rect(width = 1mm, height = 2mm, x = 5mm, y = 0mm).revolve(90°);",
        "Rect(width = 1mm, height = 2mm, x = 5mm, y = 0mm)\
            .std::ops::spiralize(inner_radius = 0mm, outer_radius = 0mm, angle = 90°, height = 10mm);",
    ] {
        let bounds = session.render(code).bounds();
        assert!(bounds.min.y > -1e-6, "{code}: {bounds:?}");
        assert!(bounds.max.y > 5.9, "{code}: {bounds:?}");
        // The profile's Y is the height.
        assert!(bounds.min.z > -1e-6, "{code}: {bounds:?}");
    }
}

/// The 2D geometries of the rendered `code`, e.g. a polygon, and the bounds.
fn render_2d(code: &str) -> (Vec<mucad_core::Geometry2D>, mucad_core::Bounds3D) {
    let tree = Session::new().render(code);
    let geometries = tree.root().outputs.to_2d().expect("2D").to_vec();
    (geometries, tree.bounds())
}

/// An SVG path is a polygon with its y axis flipped, so that it points down like in SVG.
#[test]
fn render_svg_path() {
    let (geometries, bounds) = render_2d("std::geo2d::SvgPath(d = \"M 0 0 L 10 0 L 10 10 Z\");");
    let [mucad_core::Geometry2D::MultiPolygon(polygons)] = &geometries[..] else {
        panic!("A polygon: {geometries:?}");
    };
    assert_eq!(polygons.0.len(), 1);
    assert_eq!((bounds.min.x, bounds.max.x), (0.0, 10.0));
    assert_eq!((bounds.min.y, bounds.max.y), (-10.0, 0.0));

    // Without flipping, the y axis is the one of the path.
    let (_, bounds) =
        render_2d("std::geo2d::SvgPath(d = \"M 0 0 L 10 0 L 10 10 Z\", flip = false);");
    assert_eq!((bounds.min.y, bounds.max.y), (0.0, 10.0));
}

/// An open SVG path consists of lines.
#[test]
fn render_svg_path_open() {
    let (geometries, _) =
        render_2d("std::geo2d::SvgPath(d = \"M 0 0 L 10 0 M 0 5 L 10 5\", closed = false);");
    let [mucad_core::Geometry2D::MultiLineString(lines)] = &geometries[..] else {
        panic!("Lines: {geometries:?}");
    };
    assert_eq!(lines.0.len(), 2);
}

/// A subpath inside another one is a hole, e.g. in the letter `o`.
#[test]
fn render_svg_path_hole() {
    let code = "std::geo2d::SvgPath(d = \"M 0 0 H 10 V 10 H 0 Z M 2 2 H 8 V 8 H 2 Z\");";
    let (geometries, _) = render_2d(code);
    let [mucad_core::Geometry2D::MultiPolygon(polygons)] = &geometries[..] else {
        panic!("A polygon: {geometries:?}");
    };
    assert_eq!(polygons.0.len(), 1);
    assert_eq!(polygons.0[0].interiors().len(), 1);
}

/// An invalid SVG path is an error, but rendering continues with the other models.
#[test]
fn render_svg_path_invalid() {
    let mut session = Session::new();
    let (model, _) = session
        .compiler
        .compile("std::geo2d::SvgPath(d = \"M 0 0 L 10\");\nCircle(radius = 2mm);")
        .expect("A model");
    let (tree, issues) = session.renderer.render(&model).expect("A geometry tree");

    let errors: Vec<_> = issues.iter().map(|issue| issue.to_string()).collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].starts_with("invalid SVG path"), "{errors:?}");
    assert!(
        (tree.bounds().max.x - 2.0).abs() < 1e-6,
        "{:?}",
        tree.bounds()
    );
}

/// 2D and 3D geometries are not combined, which is a render error instead of a panic.
#[test]
fn mixed_geometry() {
    for code in [
        "Circle(4mm) - std::geo3d::Sphere(3mm);",
        "Circle(4mm) | std::geo3d::Sphere(3mm);",
        "{ Circle(4mm); std::geo3d::Sphere(3mm); }.std::ops::hull();",
        "{ Circle(4mm); std::geo3d::Sphere(3mm); }.std::ops::center();",
        "std::geo3d::Sphere(3mm).extrude(1mm);",
    ] {
        let mut session = Session::new();
        let (model, diags) = session.compiler.compile(code).expect("A model");
        assert!(!diags.has_errors(), "{code}: {diags:?}");
        let issues = match session.renderer.render(&model) {
            Ok((_, issues)) | Err(issues) => issues,
        };
        assert!(issues.has_errors(), "{code}");
        let message = format!("{issues:?}");
        assert!(message.contains("InvalidOutputType"), "{code}: {message}");
    }
}
