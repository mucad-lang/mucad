// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! µcad language types and values.

use mucad_lang_base::element::BinaryOperator;

use crate::{
    List, ModelTree, Number, Quantity, QuantityType, Scalar, Ty, Type, Unit, Value, ValueError,
    ValueResult, model::BooleanOp,
};

/// Combine two models with a boolean operation, see [`ModelTree::apply_boolean_op`].
fn boolean_op(lhs: std::rc::Rc<ModelTree>, op: BooleanOp, rhs: std::rc::Rc<ModelTree>) -> Value {
    std::rc::Rc::unwrap_or_clone(lhs)
        .apply_boolean_op(op, std::rc::Rc::unwrap_or_clone(rhs))
        .into()
}

impl Value {
    pub fn cmp(&self, op: BinaryOperator, rhs: &Self) -> ValueResult {
        match (self, rhs) {
            (Value::Number(lhs), Value::Number(rhs)) => lhs.cmp(op, rhs),
            (lhs, rhs) => match op {
                BinaryOperator::Equal => Ok((lhs == rhs).into()),
                BinaryOperator::NotEqual => Ok((lhs != rhs).into()),
                _ => unimplemented!(),
            },
        }
    }

    /// Helper method to perform unary negation on a single Value.
    pub fn neg_value(&self) -> Result<Value, ValueError> {
        match self {
            Value::Number(n) => Ok(Value::Number(-n.clone())),
            Value::List(a) => {
                let mut mutated = a.clone();
                std::rc::Rc::make_mut(&mut mutated).neg_in_place()?;
                Ok(Value::List(mutated))
            }
            Value::Tuple(t) => {
                let mut mutated = t.clone();
                std::rc::Rc::make_mut(&mut mutated).neg_in_place()?;
                Ok(Value::Tuple(mutated))
            }
            _ => Err(ValueError::InvalidOperator("-".into())),
        }
    }
}

impl std::ops::Neg for Value {
    type Output = ValueResult;

    fn neg(self) -> Self::Output {
        match self {
            Value::Number(n) => Ok(Value::Number(-n)),
            Value::List(mut a) => {
                // Mutates in-place if refcount == 1; clones container only if shared.
                std::rc::Rc::make_mut(&mut a).neg_in_place()?;

                // `a` is already the mutated Rc<List>!
                Ok(Value::List(a))
            }
            Value::Tuple(mut t) => {
                std::rc::Rc::make_mut(&mut t).neg_in_place()?;
                Ok(Value::Tuple(t))
            }
            _ => Err(ValueError::InvalidOperator("-".into())),
        }
    }
}

impl std::ops::Not for Value {
    type Output = ValueResult;

    fn not(self) -> Self::Output {
        match self {
            Value::Bool(b) => Ok(Value::Bool(!b)),
            Value::List(a) => !a.as_ref().clone(), // TODO This could be optimized via applying `not` in-place
            Value::Tuple(t) => !t.as_ref().clone(), // TODO This could be optimized via applying `not` in-place
            _ => Err(ValueError::InvalidOperator("!".into())),
        }
    }
}

/// Rules for operator `+`.
impl std::ops::Add for Value {
    type Output = ValueResult;

    fn add(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            // Add two numbers
            (Value::Number(lhs), Value::Number(rhs)) => lhs + rhs,
            // Concatenate two strings
            (Value::String(lhs), Value::String(rhs)) => Ok(Value::String(lhs + &rhs)),
            // Concatenate two lists
            (Value::List(lhs), Value::List(rhs)) => {
                if lhs.ty() != rhs.ty() {
                    return Err(ValueError::CannotCombineVecOfDifferentType(
                        lhs.ty(),
                        rhs.ty(),
                    ));
                }

                Ok(List::from_iter(lhs.iter().chain(rhs.iter()).cloned()).into())
            }
            // Add a value to an list.
            (Value::List(lhs), rhs) => Ok((lhs.as_ref().clone() + rhs)?), // TODO This could be optimized via applying `not` in-place
            // Add two tuples of the same type: (x = 1., y = 2.) + (x = 3., y = 4.)
            (Value::Tuple(lhs), Value::Tuple(rhs)) => {
                Ok((lhs.as_ref().clone() + rhs.as_ref().clone())?.into()) // TODO This could be optimized via applying `not` in-place
            } // TODO This could be optimized via applying `not` in-place
            (lhs, rhs) => Err(ValueError::InvalidOperator(format!("{lhs} + {rhs}"))),
        }
    }
}

/// Rules for operator `-`.
impl std::ops::Sub for Value {
    type Output = ValueResult;

    fn sub(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            // Subtract two numbers
            (Value::Number(lhs), Value::Number(rhs)) => lhs - rhs,
            // Subtract value to an list: `[1,2,3] - 1 = [0,1,2]`.
            (Value::List(lhs), rhs) => lhs.as_ref().clone() - rhs,
            // Subtract two tuples of the same type: (x = 1., y = 2.) - (x = 3., y = 4.)
            (Value::Tuple(lhs), Value::Tuple(rhs)) => {
                Ok((lhs.as_ref().clone() - rhs.as_ref().clone())?.into())
            } // TODO This could be optimized via applying `not` in-place

            // Boolean difference operator for models
            (Value::Model(lhs), Value::Model(rhs)) => {
                Ok(boolean_op(lhs, BooleanOp::Difference, rhs))
            }
            (lhs, rhs) => Err(ValueError::InvalidOperator(format!("{lhs} - {rhs}"))),
        }
    }
}

/// Rules for operator `*`.
impl std::ops::Mul for Value {
    type Output = ValueResult;

    fn mul(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            // Multiply two numbers
            (Value::Number(lhs), Value::Number(rhs)) => lhs * rhs,
            (Value::List(list), value) | (value, Value::List(list)) => {
                Ok((list.as_ref().clone() * value)?)
            }

            (Value::Tuple(tuple), value) | (value, Value::Tuple(tuple)) => {
                Ok((tuple.as_ref().clone() * value)?.into())
            }
            (lhs, rhs) => Err(ValueError::InvalidOperator(format!("{lhs} * {rhs}"))),
        }
    }
}

/// Multiply a Unit with a value. Used for unit bundling: `[1,2,3]mm`.
///
/// `[1,2,3]mm` is a shortcut for `[1,2,3] * 1mm`.
impl std::ops::Mul<Unit> for Value {
    type Output = ValueResult;

    fn mul(self, unit: Unit) -> Self::Output {
        match (self, unit.ty()) {
            (value, Type::Quantity(QuantityType::Scalar)) | (value, Type::Integer) => Ok(value),
            (Value::Number(Number::Integer(i)), Type::Quantity(quantity_type)) => {
                Ok(Quantity::new(unit.normalize(Scalar::from(i)), quantity_type).into())
            }
            (Value::Number(Number::Quantity(quantity)), Type::Quantity(quantity_type)) => {
                quantity * Quantity::new(unit.normalize(Scalar::ONE), quantity_type)
            }
            (Value::List(list), Type::Quantity(quantity_type)) => Ok((list.as_ref().clone()
                * Value::from(Quantity::new(unit.normalize(Scalar::ONE), quantity_type)))?),
            (value, _) => Err(ValueError::CannotAddUnitToValueWithUnit(value.to_string())),
        }
    }
}

/// Rules for operator `/`.
impl std::ops::Div for Value {
    type Output = ValueResult;

    fn div(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            // Divide two numbers, the result of two integers is a scalar
            (Value::Number(lhs), Value::Number(rhs)) => lhs / rhs,
            (Value::List(list), value) => Ok((list.as_ref().clone() / value)?),
            (Value::Tuple(tuple), value) => Ok((tuple.as_ref().clone() / value)?.into()),
            (lhs, rhs) => Err(ValueError::InvalidOperator(format!("{lhs} / {rhs}"))),
        }
    }
}

/// Rules for %% operator.
impl std::ops::Rem for Value {
    type Output = ValueResult;

    fn rem(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            // Remainder with integer result
            (Value::Number(lhs), Value::Number(rhs)) => lhs % rhs,
            (Value::List(list), value) => Ok((list.as_ref().clone() % value)?),
            (Value::Tuple(tuple), value) => Ok((tuple.as_ref().clone() % value)?.into()),
            (lhs, rhs) => Err(ValueError::InvalidOperator(format!("{lhs} % {rhs}"))),
        }
    }
}

/// Rules for operator `|`` (union).
impl std::ops::BitOr for Value {
    type Output = ValueResult;

    fn bitor(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Value::Bool(lhs), Value::Bool(rhs)) => Ok(Value::Bool(lhs | rhs)),
            // Boolean union operator for models
            (Value::Model(lhs), Value::Model(rhs)) => Ok(boolean_op(lhs, BooleanOp::Union, rhs)),
            (lhs, rhs) => Err(ValueError::InvalidOperator(format!("{lhs} | {rhs}"))),
        }
    }
}

/// Rules for operator `&` (intersection).
impl std::ops::BitAnd for Value {
    type Output = ValueResult;

    fn bitand(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Value::Bool(lhs), Value::Bool(rhs)) => Ok(Value::Bool(lhs & rhs)),
            // Boolean intersection operator for models
            (Value::Model(lhs), Value::Model(rhs)) => {
                Ok(boolean_op(lhs, BooleanOp::Intersect, rhs))
            }
            (lhs, rhs) => Err(ValueError::InvalidOperator(format!("{lhs} & {rhs}"))),
        }
    }
}
