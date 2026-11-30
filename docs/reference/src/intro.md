# Introduction

µcad (pronounced *mucad*) is a declarative programming language for *Computer Aided Design*: simple
shapes are composed as building plans for complex geometries, which can be further processed for
visualizing and manufacturing.

The µcad language specification consists of three core parts:

1) The µcad compiler.
2) The µcad standard library.
3) **This µcad language reference**.

> [!IMPORTANT]
> *This language reference is a work in progress*.

## A first example

```mu,first_example
use std::math::*;
use std::geo3d::*;

part CsgCube(size: Length) {
    body  = Sphere(size / 1.5) & Cube(size);
    holes = Cylinder(size, diameter = size / 1.5).orient([X, Y, Z]);
    body - holes;
}

CsgCube(50mm);
```

## Design goals

µcad is a *declarative language* for a CAD-specific domain. This means that the human's intent in
designing parametric parts is in the foreground, not how the machine eventually executes it. µcad is
supposed to be read and written by humans, but agents are supposed to handle it, too.

µcad's design is supposed to be explicit, simple and ergonomic when used in the CAD-specific area.
Hence, µcad comes with a set of useful features for the CAD domain, such as:

* Quantities with units of 128-bit fixed-point precision: `50mm`.
* Parametric workbenches to create 2D sketches and 3D parts.
* List expansions to create copies.
* Binary operators `|`, `-` for CSG operations.
* A library system to make workbench definitions publicly reusable.
* A CAD-Kernel-agnostic architecture.

µcad is not designed to replace a *general-purpose language*. If a certain geometry cannot be
expressed in a readable manner, it might be worth integrating it as a *builtin* feature in Rust as
`BuiltinFn` instead of in µcad directly. However, µcad contains a list of reserved keywords for possible future extensions.

## What the µcad reference is

The term *reference* originates from the Latin word *referre*, which means *to carry back* or
*relate*. In that sense, this reference serves as a guide, carrying you back to the specific grammar
rules and features of µcad. Moreover, this reference also describes the language features and how
they relate to each other.



## What the µcad reference is *NOT*

The language reference is not a book that teaches you how to program in µcad.
In case you are interested in learning µcad step by step,
please refer to one of the [tutorials](https://docs.mucad.org/latest/tutorials).

In practice, the actual µcad compiler implementation is eventually the source of truth for the
language. As such, the µcad reference is part of the µcad language specification, but is *NOT*
*compiler documentation*. The compiler documentation is spread among its specific Rust crates.

The µcad language reference is *NOT* the reference for the µcad standard library. The reference
describes features and ergonomics of the language itself; the standard library contains a
predefined set of symbols in the language.

<!-- mucad://docs/tutorials  -> https://docs.mucad.org/$ver/tutorials -->

## How to use this book

This book contains a definition and explanation of the µcad language and its features. The
structure of this reference roughly follows the way a µcad source file is processed by the µcad compiler:

* [Lexical Structure](./lex/README.md): The tokens, keywords and operators used in the µcad
  language.
* [Grammar and Syntax](./grammar/README.md): Syntax elements and grammar rules.
* [Type system](./types/README.md): Type system, built-in types and type checking.
* [Library system](./symbol/README.md): Libraries and symbols like workbenches to create
  reusable part definitions.
* [Evaluation](./eval/README.md): How parts are constructed from workbenches during evaluation.

Code sections come with the interactive µcad web viewer, so you can try and view each code snippet
directly. Each code section is also part of the µcad test suite.
