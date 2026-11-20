# Introduction

µcad (pronounced *mucad*) is a declarative programming language for *Computer Aided Design*: simple shapes are composed into complex geometries, which are exported e.g. as STL or SVG.

<!-- TODO: Write this section. -->

**To cover:**

- Purpose and audience of this reference (vs. the tutorial)
- Design goals: declarative, quantities with units, parametric workbenches, reproducible output
- How a program is processed: parse, resolve, evaluate, render, export (one sentence each)
- Notation used in this book: grammar snippets, µcad code blocks, which are tested

## A first example

```mu,first_example?mode=compile
use std::math::*;
use std::geo3d::*;

part CsgCube(size: Length) {
    body = Sphere(size / 1.5) & Cube(size);
    holes = Cylinder(size, diameter = size / 1.5).orient([X, Y, Z]);
    body - holes;
}

CsgCube(50mm);
```
