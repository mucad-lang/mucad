const ANGLE     = 60°;
const THICKNESS = 0.5mm;

sketch Branch(length: Length, n: Integer, i = 0, j = 1) {
    std::geo2d::Segment(length);

    if i < n {
        i = i + 1;
        l = length / 2 / j / i;
        Branch(l, n, i, j = [1..n])
            .rotate([ANGLE, -ANGLE])
            .translate(x = j * length / (n + 1));
    }
}

sketch Snowflake(radius = 30mm, n = 2) {
    use std::ops::*;
    branch = Branch(radius, n, j = [1..n]);
    branch.polar_array(6).buffer(THICKNESS);
}

#[color = "white"]
Snowflake();
