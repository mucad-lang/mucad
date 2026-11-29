// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: MIT

// Definitions with a body are separated by one blank line from the statements around them.
const A = 1mm;
/// Doc.
part Foo(x: Length) {
    init(y: Length) { x = y; }
    init(z: Scalar) { x = z * 1mm; }
    fn helper() { return 1; }
    Cube(x);
}
// A comment
mod inner {
    fn f() { return 2; }
}


fn g() {
    return 3;
}
Foo(x = 2mm);
fn a() { return 1; } // about a
// about b
fn b() { return 2; }
x = 1; // x
// about c

fn c() { return 3; }
part P() {
    y = 2;
    fn d() { return 4; } // d
}
