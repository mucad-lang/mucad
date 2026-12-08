// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

mod identifier;

pub use identifier::{Case, Identifier, IdentifierList, ShortId};
use serde::{Deserialize, Serialize};
use strum::{Display, EnumString};

/// The possible type of workbenches
#[derive(Debug, PartialEq, Hash, Copy, Clone, Serialize, Deserialize)]
pub enum WorkbenchKind {
    /// `sketch`
    Sketch,
    /// `part`
    Part,
    /// `op`
    Op,
}

impl std::fmt::Display for WorkbenchKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match &self {
                WorkbenchKind::Sketch => "sketch",
                WorkbenchKind::Part => "part",
                WorkbenchKind::Op => "op",
            }
        )
    }
}

/// Visibility of a symbol.
///
/// This is used to determine if an entity is public or private.
/// By default, entities are private.
#[derive(Debug, Hash, Clone, PartialEq, Default, Serialize, Deserialize)]
pub enum Visibility {
    /// `pub`
    Public,
    /// Everything is private by default.
    #[default]
    Private,
}

impl Visibility {
    /// Returns true if visibility is public.
    pub fn is_public(&self) -> bool {
        matches!(self, Visibility::Public)
    }
}

impl std::fmt::Display for Visibility {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Visibility::Private => Ok(()),
            Visibility::Public => write!(f, "pub "),
        }
    }
}

/// The type of the operator for binary operations.
///
/// The doc comment of a variant describes the operator, e.g. in the language reference.
#[derive(
    Debug,
    PartialEq,
    Hash,
    Clone,
    Copy,
    EnumString,
    Display,
    Serialize,
    Deserialize,
    strum::EnumIter,
    strum::EnumMessage,
    strum::IntoStaticStr,
)]
pub enum BinaryOperator {
    /// Adds numbers and quantities, concatenates strings and lists, e.g. `1mm + 2mm`.
    #[strum(serialize = "+")]
    Add,
    /// Subtracts numbers and quantities, or a model from another one, e.g. `a - b`.
    #[strum(serialize = "-")]
    Subtract,
    /// Multiplies numbers and quantities, e.g. `2 * 3mm`.
    #[strum(serialize = "*")]
    Multiply,
    /// Divides numbers and quantities, e.g. `10mm / 2`.
    #[strum(serialize = "/")]
    Divide,
    /// Remainder of numbers and quantities, e.g. `10mm %% 2 == 0mm`.
    #[strum(serialize = "%%")]
    Remainder,
    /// The union of models, or the logical or of booleans, e.g. `a | b`.
    #[strum(serialize = "|")]
    Union,
    /// The intersection of models, or the logical and of booleans, e.g. `a & b`.
    #[strum(serialize = "&")]
    Intersect,
    /// The exclusive or of booleans like `xor`, e.g. `a ^ b`.
    #[strum(serialize = "^")]
    PowerXor,
    /// Greater than, e.g. `x > 0`.
    #[strum(serialize = ">")]
    GreaterThan,
    /// Less than, e.g. `x < 0`.
    #[strum(serialize = "<")]
    LessThan,
    /// Greater than or equal, e.g. `x >= 0`.
    #[strum(to_string = ">=", serialize = "≥")]
    GreaterEqual,
    /// Less than or equal, e.g. `x <= 1`.
    #[strum(to_string = "<=", serialize = "≤")]
    LessEqual,
    /// Equal, e.g. `x == 1`.
    #[strum(serialize = "==")]
    Equal,
    /// Nearly equal, e.g. of quantities with rounding errors: `a ~ b`.
    #[strum(to_string = "~", serialize = "~=")]
    Near,
    /// Not equal, e.g. `x != 1`.
    #[strum(serialize = "!=")]
    NotEqual,
    /// The logical and of booleans, e.g. `a and b`.
    #[strum(serialize = "and")]
    And,
    /// The logical or of booleans, e.g. `a or b`.
    #[strum(serialize = "or")]
    Or,
    /// The exclusive or of booleans, e.g. `a xor b`.
    #[strum(serialize = "xor")]
    Xor,
}

/// The type of the operator for unary operations.
///
/// The doc comment of a variant describes the operator, e.g. in the language reference.
#[derive(
    Debug,
    PartialEq,
    Hash,
    Clone,
    Copy,
    Display,
    EnumString,
    Serialize,
    Deserialize,
    strum::EnumIter,
    strum::EnumMessage,
    strum::IntoStaticStr,
)]
pub enum UnaryOperator {
    /// Negates a number or a quantity, e.g. `-x`.
    #[strum(serialize = "-")]
    Minus,
    /// Keeps a number or a quantity, e.g. `+x`.
    #[strum(serialize = "+")]
    Plus,
    /// The logical not of a boolean, e.g. `!done`.
    #[strum(serialize = "!")]
    Not,
}
