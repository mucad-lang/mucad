/// A plate with a hole.
part Plate(
    /// The size of the plate.
    size: Length,
    /// The thickness of the plate.
    thickness      = 2mm,
    radius: Length = 1mm, // Undocumented.
) {
    std::geo3d::Cube(size_x = size, size_y = size, size_z = thickness);
}

/// A function with a documented parameter.
fn double(
    /// The value to double.
    x: Integer,
) -> Integer {
    return x * 2;
}

Plate(size = 10mm);
