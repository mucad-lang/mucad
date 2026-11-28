// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: MIT

//! The µcad standard library: 2D sketches, 3D parts, operations, math, list and string functions,
//! and functions to check values and to report, e.g. `assert` and `print`.
//!
//! It builds on the builtin library `__mu` of the compiler, see the language reference.

pub mod geo2d;
pub mod geo3d;
pub mod list;
pub mod math;
pub mod ops;
pub mod string;

// Check a condition and stop with an error message if it does not hold.
pub use __mu::debug::assert;
pub use __mu::debug::assert_eq;
pub use __mu::debug::expect;
pub use __mu::debug::panic;

pub use __mu::debug::error;
pub use __mu::debug::warning;
pub use __mu::debug::info;
pub use __mu::debug::print;
