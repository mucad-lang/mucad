// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! µcad unit syntax element.

use serde::{Deserialize, Serialize};

use crate::{QuantityType, Scalar, Ty, Type};

/// A fixed-point number with more fractional bits than a [`Scalar`] for the factors of units.
///
/// The integer part has 31 bits for factors up to `1_000_000_000` (`m³`).
type Factor = fixed::FixedI128<fixed::types::extra::U96>;

/// Definition of type & scale of numbers.
///
/// The text of a unit is written behind a number, e.g. `mm` of `10mm`, also in other ways, e.g.
/// `m2` for `m²`. The doc comment of a variant describes the unit, e.g. in the language
/// reference.
#[derive(
    Default,
    Clone,
    Debug,
    Copy,
    Hash,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    strum::Display,
    strum::EnumIter,
    strum::EnumMessage,
    strum::EnumString,
    strum::IntoStaticStr,
)]
pub enum Unit {
    // Scalar
    /// No unit, e.g. of a scalar `2`.
    #[default]
    #[strum(to_string = "")]
    None,
    /// Percent of a scalar, e.g. `50%` is `0.5`.
    #[strum(to_string = "%")]
    Percent,
    // Length
    /// Meters.
    #[strum(to_string = "m")]
    Meter,
    /// Centimeters.
    #[strum(to_string = "cm")]
    Centimeter,
    /// Millimeters, the base unit of lengths.
    #[strum(to_string = "mm")]
    Millimeter,
    /// Micrometers.
    #[strum(to_string = "µm")]
    Micrometer,
    /// Inches.
    #[strum(to_string = "in", serialize = "\"")]
    Inch,
    /// Feet.
    #[strum(to_string = "ft", serialize = "'")]
    Foot,
    /// Yards.
    #[strum(to_string = "yd")]
    Yard,
    // Angle
    /// Degrees.
    #[strum(to_string = "deg")]
    Deg,
    /// Degrees.
    #[strum(to_string = "°")]
    DegS,
    /// Gradians.
    #[strum(to_string = "grad")]
    Grad,
    /// Turns.
    #[strum(to_string = "turns")]
    Turns,
    /// Radians, the base unit of angles.
    #[strum(to_string = "rad")]
    Rad,
    // Weight
    /// Grams, the base unit of weights.
    #[strum(to_string = "g")]
    Gram,
    /// Kilograms.
    #[strum(to_string = "kg")]
    Kilogram,
    /// Pounds.
    #[strum(to_string = "lb")]
    Pound,
    /// Ounces.
    #[strum(to_string = "oz")]
    Ounce,
    // Areas
    /// Square meters.
    #[strum(to_string = "m²", serialize = "m2")]
    Meter2,
    /// Square centimeters.
    #[strum(to_string = "cm²", serialize = "cm2")]
    Centimeter2,
    /// Square millimeters, the base unit of areas.
    #[strum(to_string = "mm²", serialize = "mm2")]
    Millimeter2,
    /// Square micrometers.
    #[strum(to_string = "µm²", serialize = "µm2")]
    Micrometer2,
    /// Square inches.
    #[strum(to_string = "in²", serialize = "in2")]
    Inch2,
    /// Square feet.
    #[strum(to_string = "ft²", serialize = "ft2")]
    Foot2,
    /// Square yards.
    #[strum(to_string = "yd²", serialize = "yd2")]
    Yard2,
    // Volumes
    /// Cubic meters.
    #[strum(to_string = "m³", serialize = "m3")]
    Meter3,
    /// Cubic centimeters.
    #[strum(to_string = "cm³", serialize = "cm3")]
    Centimeter3,
    /// Cubic millimeters, the base unit of volumes.
    #[strum(to_string = "mm³", serialize = "mm3")]
    Millimeter3,
    /// Cubic micrometers.
    #[strum(to_string = "µm³", serialize = "µm3")]
    Micrometer3,
    /// Cubic inches.
    #[strum(to_string = "in³", serialize = "in3")]
    Inch3,
    /// Cubic feet.
    #[strum(to_string = "ft³", serialize = "ft3")]
    Foot3,
    /// Cubic yards.
    #[strum(to_string = "yd³", serialize = "yd3")]
    Yard3,
    /// Liters.
    #[strum(to_string = "l")]
    Liter,
    /// Centiliters.
    #[strum(to_string = "cl")]
    Centiliter,
    /// Milliliters.
    #[strum(to_string = "ml")]
    Milliliter,
    /// Microliters.
    #[strum(to_string = "µl")]
    Microliter,
    // Density
    /// Grams per cubic meter.
    #[strum(to_string = "g/m³")]
    GramPerMeter3,
    /// Grams per cubic millimeter.
    #[strum(to_string = "g/mm³")]
    GramPerMillimeter3,
}

impl Ty for Unit {
    /// Return type to use with this unit.
    fn ty(&self) -> Type {
        Type::Quantity(self.quantity_type())
    }
}

impl Unit {
    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    pub fn quantity_type(&self) -> QuantityType {
        match self {
            Self::None | Self::Percent => QuantityType::Scalar,
            Self::Meter
            | Self::Centimeter
            | Self::Millimeter
            | Self::Micrometer
            | Self::Inch
            | Self::Foot
            | Self::Yard => QuantityType::Length,
            Self::Deg | Self::DegS | Self::Grad | Self::Turns | Self::Rad => QuantityType::Angle,
            Self::Gram | Self::Kilogram | Self::Pound | Self::Ounce => QuantityType::Weight,
            Self::Meter2
            | Self::Centimeter2
            | Self::Millimeter2
            | Self::Micrometer2
            | Self::Inch2
            | Self::Foot2
            | Self::Yard2 => QuantityType::Area,
            Self::Meter3
            | Self::Centimeter3
            | Self::Millimeter3
            | Self::Micrometer3
            | Self::Inch3
            | Self::Foot3
            | Self::Yard3
            | Self::Liter
            | Self::Centiliter
            | Self::Milliliter
            | Self::Microliter => QuantityType::Volume,
            Self::GramPerMeter3 | Self::GramPerMillimeter3 => QuantityType::Density,
        }
    }

    /// The factor to the base unit, e.g. `1000` from `m` to `mm`.
    ///
    /// The factor has more fractional bits than a [`Scalar`], e.g. for `µm` or `°`.
    fn factor(&self) -> Factor {
        match &self {
            // Scalar
            Self::None => Factor::ONE,
            Self::Percent => Factor::lit("0.01"),

            // Lengths
            Self::Meter => Factor::lit("1000"),
            Self::Centimeter => Factor::lit("10"),
            Self::Millimeter => Factor::ONE,
            Self::Micrometer => Factor::lit("0.001"),
            Self::Inch => Factor::lit("25.4"),
            Self::Foot => Factor::lit("304.8"),
            Self::Yard => Factor::lit("914.4"),

            // Angles
            Self::Deg | Self::DegS => Factor::PI / 180,
            Self::Grad => Factor::PI / 200,
            Self::Turns => Factor::TAU,
            Self::Rad => Factor::ONE,

            // Weights
            Self::Gram => Factor::ONE,
            Self::Kilogram => Factor::lit("1000"),
            Self::Pound => Factor::lit("453.59237"),
            Self::Ounce => Factor::lit("28.349523125"),

            // Areas
            Self::Meter2 => Factor::lit("1000000"),
            Self::Centimeter2 => Factor::lit("100"),
            Self::Millimeter2 => Factor::ONE,
            Self::Micrometer2 => Factor::lit("0.000001"),
            Self::Inch2 => Factor::lit("645.16"),
            Self::Foot2 => Factor::lit("92903.04"),
            Self::Yard2 => Factor::lit("836127.36"),

            // Volumes
            Self::Meter3 => Factor::lit("1000000000"),
            Self::Centimeter3 => Factor::lit("1000"),
            Self::Millimeter3 => Factor::ONE,
            Self::Micrometer3 => Factor::lit("0.000000001"),
            Self::Inch3 => Factor::lit("16387.064"),
            Self::Foot3 => Factor::lit("28316846.592"),
            Self::Yard3 => Factor::lit("764554857.984"),
            Self::Liter => Factor::lit("1000000"),
            Self::Centiliter => Factor::lit("10000"),
            Self::Milliliter => Factor::lit("1000"),
            Self::Microliter => Factor::ONE,

            // Densities
            Self::GramPerMeter3 => Factor::lit("0.000000001"),
            Self::GramPerMillimeter3 => Factor::ONE,
        }
    }

    /// Normalize value to base unit.
    ///
    /// The product with the precise factor is rounded only once, e.g. `1000µm` is `1mm`.
    pub fn normalize(self, x: Scalar) -> Scalar {
        Scalar::ZERO.add_prod(x, self.factor())
    }

    /// Denormalize value to unit, the inverse of [`Unit::normalize`].
    pub fn denormalize(self, x: Scalar) -> Scalar {
        Scalar::ZERO.add_prod(x, Factor::ONE / self.factor())
    }
}

#[cfg(test)]
mod tests {
    use super::Unit;
    use strum::{EnumMessage, IntoEnumIterator};

    /// Every spelling of a unit is parsed into it, a unit is written in its first spelling.
    #[test]
    fn unit_texts() {
        for unit in Unit::iter() {
            for text in unit.get_serializations() {
                assert_eq!(text.parse(), Ok(unit), "{text}");
            }
            assert_eq!(unit.to_string(), <&str>::from(unit));
        }
        assert_eq!(Unit::Meter2.to_string(), "m²");
        assert_eq!("m2".parse(), Ok(Unit::Meter2));
        assert_eq!("\"".parse(), Ok(Unit::Inch));
        assert!("parsec".parse::<Unit>().is_err());
    }
}
