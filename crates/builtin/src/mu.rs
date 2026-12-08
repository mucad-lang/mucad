// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! µcad compiler built-in library.
//!
//! Every compiler built-in starts with `__mu` prefix.
//!
//! The built-ins are grouped into several submodules.

use mucad_lang_types::{
    Arguments, BinaryOperator, Identifier, Integer, List, Ty, TypeError, Value,
};
use mucad_macros::{builtin_constant, builtin_fn, builtin_mod, include_inner_docs};

use crate::{BuiltinError, BuiltinEvalContext, BuiltinItem, BuiltinResult, builtin_item};

use serde::{Deserialize, Serialize};

/// The built-in core functions.
#[builtin_mod]
pub mod core {
    use super::*;

    /// Calculate the sum of two values
    ///
    /// ```mu,add
    /// __mu::debug::assert_eq(__mu::core::add(1mm, 2mm), 3mm);
    /// ```
    #[builtin_fn(core::add(lhs: Any, rhs: Any) -> Any)]
    pub fn add(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok((lhs + rhs)?)
    }

    /// Calculate the difference of two values.
    ///
    /// ```mu,sub
    /// __mu::debug::assert_eq(__mu::core::sub(3mm, 1mm), 2mm);
    /// ```
    #[builtin_fn(core::sub(lhs: Any, rhs: Any) -> Any)]
    pub fn sub(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok((lhs - rhs)?)
    }

    /// Calculate the product of two values.
    ///
    /// ```mu,mul
    /// __mu::debug::assert_eq(__mu::core::mul(2, 3mm), 6mm);
    /// ```
    #[builtin_fn(core::mul(lhs: Any, rhs: Any) -> Any)]
    pub fn mul(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok((lhs * rhs)?)
    }

    /// Division of two values.
    ///
    /// ```mu,div
    /// __mu::debug::assert_eq(__mu::core::div(6mm, 2), 3mm);
    /// ```
    #[builtin_fn(core::div(lhs: Any, rhs: Any) -> Any)]
    pub fn div(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok((lhs / rhs)?)
    }

    /// Remainder of two values.
    ///
    /// ```mu,rem
    /// __mu::debug::assert_eq(__mu::core::rem(6, 2), 0);
    /// ```
    #[builtin_fn(core::rem(lhs: Number, rhs: Number) -> Any)]
    pub fn rem(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok((lhs % rhs)?)
    }

    /// Union of two values.
    ///
    /// ```mu,union
    /// __mu::core::union(__mu::geo2d::Circle(radius = 5mm), __mu::geo2d::Rect(width = 8mm, height = 8mm, x = 0mm, y = 0mm));
    /// ```
    #[builtin_fn(core::union(lhs: Any, rhs: Any) -> Any)]
    pub fn union(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok((lhs | rhs)?)
    }

    /// Intersection of two values.
    ///
    /// ```mu,intersect
    /// __mu::core::intersect(__mu::geo2d::Circle(radius = 5mm), __mu::geo2d::Rect(width = 8mm, height = 8mm, x = 0mm, y = 0mm));
    /// ```
    #[builtin_fn(core::intersect(lhs: Any, rhs: Any) -> Any)]
    pub fn intersect(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok((lhs & rhs)?)
    }

    /// Returns `true` if `lhs` is strictly greater than `rhs`.
    ///
    /// ```mu,gt
    /// __mu::debug::assert(__mu::core::gt(2, 1));
    /// ```
    #[builtin_fn(core::gt(lhs: Any, rhs: Any) -> Bool)]
    pub fn gt(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok(lhs.cmp(BinaryOperator::GreaterThan, &rhs)?)
    }

    /// Returns `true` if `lhs` is strictly less than `rhs`.
    ///
    /// ```mu,lt
    /// __mu::debug::assert(__mu::core::lt(1, 2));
    /// ```
    #[builtin_fn(core::lt(lhs: Any, rhs: Any) -> Bool)]
    pub fn lt(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok(lhs.cmp(BinaryOperator::LessThan, &rhs)?)
    }

    /// Returns `true` if `lhs` is greater than or equal to `rhs`.
    ///
    /// ```mu,ge
    /// __mu::debug::assert(__mu::core::ge(2, 2));
    /// ```
    #[builtin_fn(core::ge(lhs: Any, rhs: Any) -> Bool)]
    pub fn ge(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok(lhs.cmp(BinaryOperator::GreaterEqual, &rhs)?)
    }

    /// Returns `true` if `lhs` is less than or equal to `rhs`.
    ///
    /// ```mu,le
    /// __mu::debug::assert(__mu::core::le(1, 2));
    /// ```
    #[builtin_fn(core::le(lhs: Any, rhs: Any) -> Bool)]
    pub fn le(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok(lhs.cmp(BinaryOperator::LessEqual, &rhs)?)
    }

    /// Returns `true` if `lhs` and `rhs` are strictly equal.
    ///
    /// ```mu,eq
    /// __mu::debug::assert(__mu::core::eq(2mm, 2mm));
    /// ```
    #[builtin_fn(core::eq(lhs: Any, rhs: Any) -> Bool)]
    pub fn eq(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok(lhs.cmp(BinaryOperator::Equal, &rhs)?)
    }

    /// Returns `true` if `lhs` and `rhs` are equal within a floating-point tolerance threshold.
    ///
    /// ```mu,near
    /// __mu::debug::assert(__mu::core::near(1.0, 1.0));
    /// ```
    #[builtin_fn(core::near(lhs: Any, rhs: Any) -> Bool)]
    pub fn near(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok(lhs.cmp(BinaryOperator::Near, &rhs)?)
    }

    /// Returns `true` if `lhs` and `rhs` are not equal.
    ///
    /// ```mu,not_equal
    /// __mu::debug::assert(__mu::core::not_equal(1, 2));
    /// ```
    #[builtin_fn(core::not_equal(lhs: Any, rhs: Any) -> Bool)]
    pub fn not_equal(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok(lhs.cmp(BinaryOperator::NotEqual, &rhs)?)
    }

    /// Logical AND, the operator `and`.
    ///
    /// ```mu,logical_and
    /// __mu::debug::assert(__mu::core::logical_and(true, true));
    /// __mu::debug::assert(true and true); // The operator.
    /// ```
    #[builtin_fn(core::logical_and(lhs: Bool, rhs: Bool) -> Bool)]
    pub fn logical_and(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok((lhs & rhs)?)
    }

    /// Logical OR, the operator `or`.
    ///
    /// ```mu,logical_or
    /// __mu::debug::assert(__mu::core::logical_or(false, true));
    /// __mu::debug::assert(false or true); // The operator.
    /// ```
    #[builtin_fn(core::logical_or(lhs: Bool, rhs: Bool) -> Bool)]
    pub fn logical_or(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        Ok((lhs | rhs)?)
    }

    /// Logical exclusive OR, the operator `xor`: `true` if exactly one of the values is `true`.
    ///
    /// The operator `^` calls it, too.
    ///
    /// ```mu,logical_xor
    /// __mu::debug::assert(__mu::core::logical_xor(false, true));
    /// __mu::debug::assert(true xor false); // The operator.
    /// __mu::debug::assert(!(true xor true));
    /// __mu::debug::assert(!(false xor false));
    /// ```
    #[builtin_fn(core::logical_xor(lhs: Any, rhs: Any) -> Bool)]
    pub fn logical_xor(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let (lhs, rhs) = args.get_binary();
        match (lhs, rhs) {
            (Value::Bool(lhs), Value::Bool(rhs)) => Ok(Value::Bool(lhs ^ rhs)),
            // The power of other values, e.g. of quantities with the operator `^`.
            (lhs, rhs) => Ok(lhs.pow(&rhs)?),
        }
    }

    /// Negative value.
    ///
    /// ```mu,neg
    /// __mu::debug::assert_eq(__mu::core::neg(2mm), -2mm);
    /// ```
    #[builtin_fn(core::neg(rhs: Any) -> Any)]
    pub fn neg(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let rhs = args.get_unary();
        Ok((-rhs)?)
    }

    /// Positive value.
    ///
    /// ```mu,plus
    /// __mu::debug::assert_eq(__mu::core::plus(2mm), 2mm);
    /// ```
    #[builtin_fn(core::plus(rhs: Any) -> Any)]
    pub fn plus(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let rhs = args.get_unary();
        Ok(rhs)
    }

    /// Logical NOT.
    ///
    /// ```mu,not
    /// __mu::debug::assert(__mu::core::not(false));
    /// ```
    #[builtin_fn(core::not(rhs: Any) -> Any)]
    pub fn not(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let rhs = args.get_unary();
        Ok((!rhs)?)
    }

    /// Access the element of a list at an index, which starts at 0.
    ///
    /// ```mu,list_access
    /// __mu::debug::assert_eq(__mu::core::list_access([1, 2, 3], 1), 2);
    /// ```
    #[builtin_fn(core::list_access(lhs: List, index: Integer) -> Any)]
    pub fn list_access(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let lhs: std::rc::Rc<List> = args.try_get("lhs")?;
        let index: Integer = args.try_get("index")?;
        let index = index.to_num::<usize>();

        match lhs.get(index) {
            Some(value) => Ok(value.clone()),
            None => Err(BuiltinError::BadListIndex {
                index,
                len: lhs.len(),
            }),
        }
    }

    /// Access a field in a tuple or a property of a model.
    ///
    /// ```mu,member_access
    /// __mu::debug::assert_eq(__mu::core::member_access((x = 1mm, y = 2mm), "y"), 2mm);
    /// ```
    #[builtin_fn(core::member_access(lhs: Any, name: String) -> Any)]
    pub fn member_access(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let lhs = args.get("lhs");
        let name: String = args.try_get("name")?;

        match lhs {
            // Get field of a Tuple
            Value::Tuple(tuple) => match tuple.get_field(&Identifier::from(name.as_str())) {
                Some(value) => Ok(value.clone()),
                None => Err(TypeError::TupleHasNoField {
                    field: name,
                    ty: tuple.ty(),
                }
                .into()),
            },
            // Get an input or output property of a model tree.
            Value::Model(model) => {
                let value = model.get_property_value(&name);
                if value.is_none() {
                    Err(BuiltinError::PropertyNotFound { name: name.clone() })
                } else {
                    Ok(value)
                }
            }
            value => Err(BuiltinError::TypeError(TypeError::NoListType(value.ty()))),
        }
    }

    /// Format the values of the arguments as a string, one after the other.
    ///
    /// ```mu,format
    /// __mu::debug::assert_eq(__mu::core::format("r = ", 2mm), "r = 2mm");
    /// ```
    #[builtin_fn(core::format(*) -> String)]
    pub fn format(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        Ok(Value::from(
            args.positional_iter()
                .map(|arg| arg.to_string())
                .collect::<Vec<_>>()
                .join(""),
        ))
    }

    /// Formats an expression as a `String` using optional field width and decimal precision specifiers.
    ///
    /// Accepts a `width` (minimum character output width, right-aligned) and a `precision`
    /// (number of decimal places for floating-point values/lengths or maximum characters for strings).
    /// Passing a negative integer for `width` or `precision` disables that specifier.
    ///
    /// ## Parameters
    /// - `expr`: The value to format into a string.
    /// - `width`: Minimum total character width (padded with spaces on the left if positive).
    /// - `precision`: Maximum decimal places or string character limit.
    ///
    /// ```mu,format_spec
    /// __mu::debug::assert_eq(__mu::core::format_spec(1.5, 6, 2), "  1.50");
    /// ```
    #[builtin_fn(core::format_spec(expr: Any, width: Integer, precision: Integer) -> String)]
    pub fn format_spec(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        use std::fmt::Write;

        let expr = args.get("expr");
        let width: i64 = args.try_get("width")?;
        let precision: i64 = args.try_get("precision")?;

        let mut formatted = String::new();

        // Dynamically apply precision and width using standard format specifiers
        match (width, precision) {
            (w, p) if w >= 0 && p >= 0 => {
                write!(
                    formatted,
                    "{:width$.precision$}",
                    expr,
                    width = w as usize,
                    precision = p as usize
                )?;
            }
            (w, _) if w >= 0 => {
                write!(formatted, "{:width$}", expr, width = w as usize)?;
            }
            (_, p) if p >= 0 => {
                write!(formatted, "{:.precision$}", expr, precision = p as usize)?;
            }
            _ => {
                write!(formatted, "{}", expr)?;
            }
        }

        Ok(formatted.into())
    }

    /// Generates a list containing a sequence of integers from `start` to `end` (inclusive).
    ///
    /// If `start` is greater than `end`, an empty array is returned.
    ///
    /// ## Parameters
    /// - `start`: The beginning integer value of the sequence.
    /// - `end`: The ending integer value of the sequence (included in output).
    ///
    /// ```mu,range
    /// __mu::debug::assert_eq(__mu::core::range(1, 5), [1, 2, 3, 4, 5]);
    /// __mu::debug::assert_eq(__mu::core::range(0, 0), [0]);
    /// __mu::debug::assert_eq(__mu::core::range(5, 1), []);
    /// ```
    #[builtin_fn(core::range(start: Integer, end: Integer) -> Any)] // TODO: Return [Integer]
    pub fn range(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let start: i64 = args.try_get("start")?;
        let end: i64 = args.try_get("end")?;
        let list = List::from_iter((start..=end).map(Value::from));
        Ok(list.into())
    }

    /// Construct a list.
    ///
    /// ```mu,list
    /// __mu::debug::assert_eq(__mu::core::list(1, 2, 3), [1, 2, 3]);
    /// ```
    #[builtin_fn(core::list(*) -> Any)]
    pub fn list(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        Ok(List::from_iter(args.positional_iter().cloned()).into())
    }

    /// Construct a tuple.
    ///
    /// ```mu,tuple
    /// __mu::debug::assert_eq(__mu::core::tuple(x = 1mm, y = 2mm), (x = 1mm, y = 2mm));
    /// ```
    #[builtin_fn(core::tuple(*) -> Any)]
    pub fn tuple(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        Ok(args.0.into())
    }

    /// Access the attributes in a model tree.
    ///
    /// ```mu,attribute_access
    /// #[color = "red"]
    /// disc = __mu::geo2d::Circle(radius = 5mm);
    /// __mu::debug::print(__mu::core::attribute_access(disc, "color"));
    /// ```
    #[builtin_fn(core::attribute_access(lhs: Any, name: String) -> Any)]
    pub fn attribute_access(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        use mucad_lang_types::model::AttributeAccess;

        let lhs = args.get("lhs");
        let name: String = args.try_get("name")?;

        match lhs {
            // Get an input or output property of a model tree.
            Value::Model(model) => match model.get_attribute(&name) {
                Some(attr) => Ok(attr.clone()),
                None => Err(BuiltinError::AttributeNotFound { name: name.clone() }),
            },
            value => Err(BuiltinError::TypeError(TypeError::NoListType(value.ty()))),
        }
    }
}

/// Built-in functions to check values, to report diagnostics and to print.
#[builtin_mod]
pub mod debug {
    use mucad_lang_base::PushIssue;

    use crate::{BuiltinAdvice, diag::BuiltinWarning};

    use super::*;

    /// Check that a condition holds, otherwise stop with an error message.
    ///
    /// ```mu,assert
    /// __mu::debug::assert(1 < 2, "One is less than two");
    /// ```
    #[builtin_fn(impure debug::assert(cond: Bool, message: String = "condition is false"))]
    pub fn assert(args: Arguments, ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let cond = args.get_cond()?;
        let message: String = args.try_get("message")?;

        if cond {
            // assertion ok: return None.
            Ok(Value::None)
        } else {
            // assertion failed: stop eval and return Err.
            Err(BuiltinError::AssertionFailed {
                message,
                src_ref: ctx.src_ref,
            })
        }
    }

    /// Check that two values are equal like with `==`, otherwise stop with an error message.
    ///
    /// ```mu,assert_eq
    /// __mu::debug::assert_eq(1 + 1, 2, "One and one is two");
    /// ```
    #[builtin_fn(impure debug::assert_eq(a: Any, b: Any, message: String = "not equal"))]
    pub fn assert_eq(args: Arguments, ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let a = args.get("a");
        let b = args.get("b");
        let message: String = args.try_get("message")?;

        // Equal like the operator `==`, e.g. with the tolerance of the number representation.
        if matches!(a.cmp(BinaryOperator::Equal, &b)?, Value::Bool(true)) {
            // assertion ok: return None.
            Ok(Value::None)
        } else {
            // assertion failed: stop eval and return Err.
            Err(BuiltinError::AssertionFailed {
                message: format!("`{a} != {b}`: {message}"),
                src_ref: ctx.src_ref,
            })
        }
    }

    /// Check that a condition holds, otherwise report an error with a message, without stopping.
    ///
    /// ```mu,expect
    /// __mu::debug::expect(1 < 2, "One is less than two");
    /// ```
    #[builtin_fn(impure debug::expect(cond: Bool, message: String))]
    pub fn expect(args: Arguments, ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let cond = args.get_cond()?;
        let message: String = args.try_get("message")?;
        if !cond {
            let src_ref = ctx.src_ref;
            ctx.push_err(BuiltinError::Expected { message, src_ref });
        }
        Ok(Value::None)
    }

    /// Stop with an error message.
    ///
    /// ```mu,panic?result=fail
    /// __mu::debug::panic("Not possible");
    /// ```
    #[builtin_fn(impure debug::panic(message: String))]
    pub fn panic(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let message: String = args.try_get("message")?;
        Err(BuiltinError::Panic(message))
    }

    /// Report an error with a message, without stopping.
    ///
    /// ```mu,error?result=fail
    /// __mu::debug::error("Too small");
    /// ```
    #[builtin_fn(impure debug::error(message: String))]
    pub fn error(args: Arguments, ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let message: String = args.try_get("message")?;
        ctx.push_err(BuiltinError::Custom(message));
        Ok(Value::None)
    }

    /// Report a warning with a message.
    ///
    /// ```mu,warning
    /// __mu::debug::warning("Very small");
    /// ```
    #[builtin_fn(impure debug::warning(message: String))]
    pub fn warning(args: Arguments, ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let message: String = args.try_get("message")?;
        ctx.push_warn(BuiltinWarning::Custom(message));
        Ok(Value::None)
    }

    /// Report an information with a message.
    ///
    /// ```mu,info
    /// __mu::debug::info("Small");
    /// ```
    #[builtin_fn(impure debug::info(message: String))]
    pub fn info(args: Arguments, ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let message: String = args.try_get("message")?;
        ctx.push_advice(BuiltinAdvice::Custom(message));
        Ok(Value::None)
    }

    /// Print the values of the arguments in a line, one after the other.
    ///
    /// ```mu,print
    /// __mu::debug::print("r = ", 2mm);
    /// ```
    #[builtin_fn(impure debug::print(*))]
    pub fn print(args: Arguments, ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        ctx.output.push(
            args.positional_iter()
                .map(|arg| arg.to_string())
                .chain(args.named_iter().map(|(id, arg)| format!("{id} = {arg}")))
                .collect::<Vec<_>>()
                .join(", "),
        );
        Ok(Value::None)
    }
}

/// Built-in math functions.
#[builtin_mod]
pub mod math {
    use super::*;
    use mucad_lang_types::{Angle, MathOps, Scalar, tuple};

    /// The number π, the ratio of the circumference of a circle to its diameter.
    ///
    /// ```mu,pi
    /// __mu::debug::assert(__mu::math::PI > 3.14);
    /// __mu::debug::assert(__mu::math::PI < 3.15);
    /// ```
    #[builtin_constant(math::PI)]
    pub static PI: BuiltinItem = std::f64::consts::PI;

    /// The unit vector in X direction.
    ///
    /// ```mu,x
    /// __mu::debug::assert_eq(__mu::math::X, (x = 1.0, y = 0.0, z = 0.0));
    /// ```
    #[builtin_constant(math::X)]
    pub static X: BuiltinItem = tuple!(x = 1.0, y = 0.0, z = 0.0);

    /// The unit vector in Y direction.
    ///
    /// ```mu,y
    /// __mu::debug::assert_eq(__mu::math::Y, (x = 0.0, y = 1.0, z = 0.0));
    /// ```
    #[builtin_constant(math::Y)]
    pub static Y: BuiltinItem = tuple!(x = 0.0, y = 1.0, z = 0.0);

    /// The unit vector in Z direction.
    ///
    /// ```mu,z
    /// __mu::debug::assert_eq(__mu::math::Z, (x = 0.0, y = 0.0, z = 1.0));
    /// ```
    #[builtin_constant(math::Z)]
    pub static Z: BuiltinItem = tuple!(x = 0.0, y = 0.0, z = 1.0);

    /// The absolute value.
    ///
    /// ```mu,abs
    /// __mu::debug::assert_eq(__mu::math::abs(-2mm), 2mm);
    /// ```
    #[builtin_fn(math::abs(x: Number) -> Number)]
    pub fn abs(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let x = args.get("x");
        Ok(x.abs()?)
    }

    /// The square root.
    ///
    /// ```mu,sqrt
    /// __mu::debug::assert_eq(__mu::math::sqrt(9.0), 3.0);
    /// ```
    #[builtin_fn(math::sqrt(x: Number) -> Number)]
    pub fn sqrt(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let x = args.get("x");
        Ok(x.sqrt()?)
    }

    /// The sine of an angle.
    ///
    /// ```mu,sin
    /// __mu::debug::assert_eq(__mu::math::sin(90°), 1.0);
    /// ```
    #[builtin_fn(math::sin(x: Angle) -> Scalar)]
    pub fn sin(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let x = args.get("x");
        Ok(x.sin()?)
    }

    /// The cosine of an angle.
    ///
    /// ```mu,cos
    /// __mu::debug::assert_eq(__mu::math::cos(0°), 1.0);
    /// ```
    #[builtin_fn(math::cos(x: Angle) -> Scalar)]
    pub fn cos(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let x = args.get("x");
        Ok(x.cos()?)
    }

    /// The integer part of a value, rounded towards zero.
    ///
    /// ```mu,int
    /// __mu::debug::assert_eq(__mu::math::int(2.7), 2);
    /// ```
    #[builtin_fn(math::int(x: Number) -> Number)]
    pub fn int(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let x = args.get("x");
        Ok(x.int()?)
    }

    /// The largest integer value, which is not greater than the value.
    ///
    /// ```mu,floor
    /// __mu::debug::assert_eq(__mu::math::floor(2.7), 2.0);
    /// ```
    #[builtin_fn(math::floor(x: Number) -> Number)]
    pub fn floor(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let x = args.get("x");
        Ok(x.floor()?)
    }

    /// The smallest integer value, which is not less than the value.
    ///
    /// ```mu,ceil
    /// __mu::debug::assert_eq(__mu::math::ceil(2.2), 3.0);
    /// ```
    #[builtin_fn(math::ceil(x: Number) -> Number)]
    pub fn ceil(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let x = args.get("x");
        Ok(x.ceil()?)
    }

    /// The value rounded to the nearest integer value.
    ///
    /// ```mu,round
    /// __mu::debug::assert_eq(__mu::math::round(2.5), 3.0);
    /// ```
    #[builtin_fn(math::round(x: Number) -> Number)]
    pub fn round(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let x = args.get("x");
        Ok(x.round()?)
    }

    /// The fractional part of a value, without its integer part.
    ///
    /// ```mu,fract
    /// __mu::debug::assert_eq(__mu::math::fract(2.25), 0.25);
    /// ```
    #[builtin_fn(math::fract(x: Number) -> Number)]
    pub fn fract(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let x = args.get("x");
        Ok(x.fract()?)
    }

    /// A rotation matrix of an angle about the axis `(x, y, z)`.
    ///
    /// ```mu,rotate_around_axis
    /// __mu::geo2d::Rect(width = 8mm, height = 2mm, x = 0mm, y = 0mm)
    ///     .__mu::ops::rotate(__mu::math::rotate_around_axis(45°, x = 0.0, y = 0.0, z = 1.0));
    /// ```
    #[builtin_fn(math::rotate_around_axis(angle: Angle, x: Scalar, y: Scalar, z: Scalar) -> Mat3)]
    pub fn rotate_around_axis(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let angle: Angle = args.try_get("angle")?;
        let x: Scalar = args.try_get("x")?;
        let y: Scalar = args.try_get("y")?;
        let z: Scalar = args.try_get("z")?;
        Ok(mucad_lang_types::math::rotate_around_axis(angle, x, y, z).into())
    }

    /// Rotation about the X, then the Y, then the Z axis, like roll, pitch and yaw.
    ///
    /// ```mu,rotate_xyz
    /// __mu::geo2d::Rect(width = 8mm, height = 2mm, x = 0mm, y = 0mm)
    ///     .__mu::ops::rotate(__mu::math::rotate_xyz(x = 0°, y = 0°, z = 45°));
    /// ```
    #[builtin_fn(math::rotate_xyz(x: Angle, y: Angle, z: Angle) -> Mat3)]
    pub fn rotate_xyz(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let x: Angle = args.try_get("x")?;
        let y: Angle = args.try_get("y")?;
        let z: Angle = args.try_get("z")?;
        Ok(mucad_lang_types::math::rotate_xyz(x, y, z).into())
    }

    /// Rotation about the Z, then the Y, then the X axis.
    ///
    /// ```mu,rotate_zyx
    /// __mu::geo2d::Rect(width = 8mm, height = 2mm, x = 0mm, y = 0mm)
    ///     .__mu::ops::rotate(__mu::math::rotate_zyx(x = 0°, y = 0°, z = 45°));
    /// ```
    #[builtin_fn(math::rotate_zyx(x: Angle, y: Angle, z: Angle) -> Mat3)]
    pub fn rotate_zyx(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let x: Angle = args.try_get("x")?;
        let y: Angle = args.try_get("y")?;
        let z: Angle = args.try_get("z")?;
        Ok(mucad_lang_types::math::rotate_zyx(x, y, z).into())
    }

    /// Deterministic hash of `seed` and the `(x, y, z)` coordinates as a scalar in `[0.0, 1.0)`.
    ///
    /// The same inputs always produce the same result.
    ///
    /// ## Parameters
    /// - `seed`: Integer seed for the hash.
    /// - `x`: Integer X coordinate.
    /// - `y`: Integer Y coordinate.
    /// - `z`: Integer Z coordinate.
    ///
    /// ```mu,rand
    /// __mu::debug::assert_eq(__mu::math::rand(0, 0, 0, 0), 0.0);
    /// __mu::debug::assert(__mu::math::rand(1, 2, 3, 4) == __mu::math::rand(1, 2, 3, 4));
    /// ```
    #[builtin_fn(math::rand(seed: Integer, x: Integer, y: Integer, z: Integer) -> Scalar)]
    pub fn rand(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let seed: Integer = args.try_get("seed")?;
        let x: Integer = args.try_get("x")?;
        let y: Integer = args.try_get("y")?;
        let z: Integer = args.try_get("z")?;
        #[inline]
        const fn mix64(mut x: u64) -> u64 {
            x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
            x ^ (x >> 31)
        }
        let mut h = mix64(seed.to_num::<u64>());
        h = mix64(h ^ x.to_num::<u64>());
        h = mix64(h ^ y.to_num::<u64>());
        h = mix64(h ^ z.to_num::<u64>());
        let bits = h >> 11;
        Ok(Scalar::from_num((bits as f64) * (1.0 / ((1u64 << 53) as f64))).into())
    }

    /// Return the smaller of two values.
    ///
    /// Both values must have the same type (both integers, both unitless scalars,
    /// or both quantities with matching units). The return type matches the input type.
    ///
    /// ## Parameters
    /// - `a`: First value.
    /// - `b`: Second value.
    ///
    /// ## Examples
    /// ```mu,min_int
    /// assert_eq(__mu::math::min(3, 7), 3);
    /// assert_eq(__mu::math::min(-5, 2), -5);
    /// ```
    ///
    /// ```mu,min_scalar
    /// assert_eq(__mu::math::min(1.5, 0.5), 0.5);
    /// ```
    ///
    /// ```mu,min_length
    /// assert_eq(__mu::math::min(2mm, 5mm), 2mm);
    /// ```
    #[builtin_fn(math::min(a: Any, b: Any) -> Any)]
    pub fn min(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        use mucad_lang_base::element::BinaryOperator;
        let a = args.get("a");
        let b = args.get("b");
        // Returns `a` when `a <= b`, else `b`.
        match a.cmp(BinaryOperator::LessEqual, &b)? {
            Value::Bool(true) => Ok(a),
            _ => Ok(b),
        }
    }

    /// Return the larger of two values.
    ///
    /// Both values must have the same type (both integers, both unitless scalars,
    /// or both quantities with matching units). The return type matches the input type.
    ///
    /// ## Parameters
    /// - `a`: First value.
    /// - `b`: Second value.
    ///
    /// ## Examples
    /// ```mu,max_int
    /// assert_eq(__mu::math::max(3, 7), 7);
    /// assert_eq(__mu::math::max(-5, 2), 2);
    /// ```
    ///
    /// ```mu,max_scalar
    /// assert_eq(__mu::math::max(1.5, 0.5), 1.5);
    /// ```
    ///
    /// ```mu,max_length
    /// assert_eq(__mu::math::max(2mm, 5mm), 5mm);
    /// ```
    #[builtin_fn(math::max(a: Any, b: Any) -> Any)]
    pub fn max(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        use mucad_lang_base::element::BinaryOperator;
        let a = args.get("a");
        let b = args.get("b");
        // Returns `a` when `a >= b`, else `b`.
        match a.cmp(BinaryOperator::GreaterEqual, &b)? {
            Value::Bool(true) => Ok(a),
            _ => Ok(b),
        }
    }

    /// Clamp a value to the range `[lo, hi]`.
    ///
    /// Returns `lo` if `x < lo`, `hi` if `x > hi`, and `x` otherwise.
    /// All three arguments must have the same type (integers, unitless scalars,
    /// or quantities with matching units).
    ///
    /// ## Parameters
    /// - `x`: The value to clamp.
    /// - `lo`: The inclusive lower bound.
    /// - `hi`: The inclusive upper bound.
    ///
    /// ## Examples
    /// ```mu,clamp_below
    /// assert_eq(__mu::math::clamp(-1.0, 0.0, 1.0), 0.0);
    /// ```
    ///
    /// ```mu,clamp_above
    /// assert_eq(__mu::math::clamp(2.0, 0.0, 1.0), 1.0);
    /// ```
    ///
    /// ```mu,clamp_inside
    /// assert_eq(__mu::math::clamp(0.5, 0.0, 1.0), 0.5);
    /// ```
    ///
    /// ```mu,clamp_int
    /// assert_eq(__mu::math::clamp(5, 1, 3), 3);
    /// ```
    ///
    /// ```mu,clamp_length
    /// assert_eq(__mu::math::clamp(0mm, 1mm, 5mm), 1mm);
    /// ```
    #[builtin_fn(math::clamp(x: Any, lo: Any, hi: Any) -> Any)]
    pub fn clamp(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        use mucad_lang_base::element::BinaryOperator;
        let x = args.get("x");
        let lo = args.get("lo");
        let hi = args.get("hi");
        // clamp(x, lo, hi) = max(lo, min(x, hi))
        let below_hi = match x.cmp(BinaryOperator::LessEqual, &hi)? {
            Value::Bool(true) => x,
            _ => hi,
        };
        match below_hi.cmp(BinaryOperator::GreaterEqual, &lo)? {
            Value::Bool(true) => Ok(below_hi),
            _ => Ok(lo),
        }
    }
}

/// Built-in string functions.
#[builtin_mod]
pub mod string {
    use super::*;

    /// The number of characters of a string.
    ///
    /// ```mu,len
    /// __mu::debug::assert_eq(__mu::string::len("µcad"), 4);
    /// ```
    #[builtin_fn(string::len(s: String) -> Integer)]
    pub fn len(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let s: String = args.try_get("s")?;
        Ok(s.chars().count().into())
    }
}

/// Built-in list functions.
#[builtin_mod]
pub mod list {
    use std::rc::Rc;

    use super::*;

    /// The number of elements of a list.
    ///
    /// ```mu,count
    /// __mu::debug::assert_eq(__mu::list::count([1, 2, 3]), 3);
    /// ```
    #[builtin_fn(list::count(a: List) -> Integer)]
    pub fn count(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let a: Rc<List> = args.try_get("a")?;
        Ok(a.len().into())
    }

    /// The first element of a list.
    ///
    /// ```mu,first
    /// __mu::debug::assert_eq(__mu::list::first([1, 2, 3]), 1);
    /// ```
    #[builtin_fn(list::first(a: List) -> Any)]
    pub fn first(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let a: Rc<List> = args.try_get("a")?;
        Ok(a.first())
    }

    /// The last element of a list.
    ///
    /// ```mu,last
    /// __mu::debug::assert_eq(__mu::list::last([1, 2, 3]), 3);
    /// ```
    #[builtin_fn(list::last(a: List) -> Any)]
    pub fn last(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let a: Rc<List> = args.try_get("a")?;
        Ok(a.last())
    }

    /// The elements of a list in reverse order.
    ///
    /// ```mu,rev
    /// __mu::debug::assert_eq(__mu::list::rev([1, 2, 3]), [3, 2, 1]);
    /// ```
    #[builtin_fn(list::rev(a: List) -> List)]
    pub fn rev(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let a: Rc<List> = args.try_get("a")?;
        Ok(a.rev().into())
    }

    /// The elements of a list in ascending order.
    ///
    /// ```mu,sorted
    /// __mu::debug::assert_eq(__mu::list::sorted([3, 1, 2]), [1, 2, 3]);
    /// ```
    #[builtin_fn(list::sorted(a: List) -> List)]
    pub fn sorted(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let a: Rc<List> = args.try_get("a")?;
        Ok(a.sorted().into())
    }

    /// The first `n` elements of a list.
    ///
    /// ```mu,head
    /// __mu::debug::assert_eq(__mu::list::head([1, 2, 3], 2), [1, 2]);
    /// ```
    #[builtin_fn(list::head(a: List, n: Integer) -> List)]
    pub fn head(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let a: Rc<List> = args.try_get("a")?;
        let n: Integer = args.try_get("n")?;
        Ok(a.head(n).into())
    }

    /// All elements of a list but the first `n`.
    ///
    /// ```mu,tail
    /// __mu::debug::assert_eq(__mu::list::tail([1, 2, 3], 1), [2, 3]);
    /// ```
    #[builtin_fn(list::tail(a: List, n: Integer) -> List)]
    pub fn tail(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let a: Rc<List> = args.try_get("a")?;
        let n: Integer = args.try_get("n")?;
        Ok(a.tail(n).into())
    }

    /// Whether a list contains a value.
    ///
    /// ```mu,contains
    /// __mu::debug::assert(__mu::list::contains([1, 2, 3], 2));
    /// ```
    #[builtin_fn(list::contains(a: List, v: Any) -> Bool)]
    pub fn contains(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let a: Rc<List> = args.try_get("a")?;
        let v = args.get("v");
        Ok(a.contains(&v).into())
    }

    /// Whether all elements of a list are equal.
    ///
    /// ```mu,all_equal
    /// __mu::debug::assert(__mu::list::all_equal([2mm, 2mm, 2mm]));
    /// ```
    #[builtin_fn(list::all_equal(a: List) -> Bool)]
    pub fn all_equal(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let a: Rc<List> = args.try_get("a")?;
        Ok(a.all_equal().into())
    }

    /// Whether the elements of a list are in ascending order.
    ///
    /// ```mu,is_ascending
    /// __mu::debug::assert(__mu::list::is_ascending([1, 2, 3]));
    /// ```
    #[builtin_fn(list::is_ascending(a: List) -> Bool)]
    pub fn is_ascending(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let a: Rc<List> = args.try_get("a")?;
        Ok(a.is_ascending().into())
    }

    /// Whether the elements of a list are in descending order.
    ///
    /// ```mu,is_descending
    /// __mu::debug::assert(__mu::list::is_descending([3, 2, 1]));
    /// ```
    #[builtin_fn(list::is_descending(a: List) -> Bool)]
    pub fn is_descending(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let a: Rc<List> = args.try_get("a")?;
        Ok(a.is_descending().into())
    }
}

/// Built-in color functions.
#[builtin_mod]
pub mod color {
    use super::*;

    use mucad_lang_types::{Scalar, tuple};

    /// A color of its red, green and blue parts, each from `0.0` to `1.0`.
    ///
    /// ```mu,rgb
    /// __mu::debug::assert_eq(__mu::color::rgb(1.0, 0.5, 0.0), (r = 1.0, g = 0.5, b = 0.0));
    /// ```
    #[builtin_fn(color::rgb(r: Scalar, g: Scalar, b: Scalar) -> Color)]
    pub fn rgb(args: Arguments, _ctx: &mut BuiltinEvalContext) -> BuiltinResult {
        let r: Scalar = args.try_get("r")?;
        let g: Scalar = args.try_get("g")?;
        let b: Scalar = args.try_get("b")?;
        Ok(tuple!(r = r, g = g, b = b).into())
    }
}

/// Built-in 2D primitives.
#[builtin_mod]
pub mod geo2d {
    use mucad_lang_types::{Angle, Integer, Length, Scalar};
    use mucad_macros::builtin_primitive;

    use super::*;

    /// A circle with a radius.
    ///
    /// ```mu,circle
    /// __mu::geo2d::Circle(radius = 5mm);
    /// ```
    #[derive(Serialize, Deserialize, Debug)]
    #[builtin_primitive(Geometry2D)]
    pub struct Circle {
        /// Radius in mm.
        pub radius: Length,
    }

    /// A rectangle.
    ///
    /// ```mu,rect
    /// __mu::geo2d::Rect(width = 8mm, height = 8mm, x = 0mm, y = 0mm);
    /// ```
    #[derive(Serialize, Deserialize, Debug)]
    #[builtin_primitive(Geometry2D)]
    pub struct Rect {
        /// Width of the rectangle.
        pub width: Length,
        /// Height of the rectangle.
        pub height: Length,
        /// X position (left side) of the rectangle.
        pub x: Length,
        /// Y position (bottom side) of the rectangle.
        pub y: Length,
    }

    /// A regular convex polygon with `n` corners.
    ///
    /// ```mu,ngon
    /// __mu::geo2d::Ngon(n = 5, radius = 5mm);
    /// ```
    #[derive(Serialize, Deserialize, Debug)]
    #[builtin_primitive(Geometry2D)]
    pub struct Ngon {
        /// Number of corners.
        pub n: Integer,
        /// Radius of the circumscribed circle.
        pub radius: Length,
    }

    /// A circle sector (a pie shape) between a start and an end angle.
    ///
    /// ```mu,sector
    /// __mu::geo2d::Sector(radius = 5mm, start = 0°, end = 90°);
    /// ```
    #[derive(Serialize, Deserialize, Debug)]
    #[builtin_primitive(Geometry2D)]
    pub struct Sector {
        /// Radius of the circle.
        pub radius: Length,
        /// Start angle.
        pub start: Angle,
        /// End angle.
        pub end: Angle,
    }

    /// A line between two points.
    ///
    /// ```mu,line?mode=todo
    /// __mu::geo2d::Line(x0 = 0.0, y0 = 0.0, x1 = 10.0, y1 = 5.0);
    /// ```
    #[derive(Serialize, Deserialize, Debug)]
    #[builtin_primitive(Geometry2D)]
    pub struct Line {
        /// X coordinate of the start point (in mm).
        pub x0: Scalar,
        /// Y coordinate of the start point (in mm).
        pub y0: Scalar,
        /// X coordinate of the end point (in mm).
        pub x1: Scalar,
        /// Y coordinate of the end point (in mm).
        pub y1: Scalar,
    }

    /// The profile of an involute gear.
    ///
    /// ```mu,involute_gear_profile
    /// __mu::geo2d::InvoluteGearProfile(
    ///     module = 2mm,
    ///     teeth = 20,
    ///     pressure_angle = 20°,
    ///     backlash = 0mm,
    ///     clearance = 0.5mm,
    /// );
    /// ```
    #[derive(Serialize, Deserialize, Debug)]
    #[builtin_primitive(Geometry2D)]
    pub struct InvoluteGearProfile {
        /// Module of the gear (pitch diameter / number of teeth).
        pub module: Length,
        /// Number of teeth.
        pub teeth: Integer,
        /// Pressure angle, typically `20°`.
        pub pressure_angle: Angle,
        /// Play between the teeth of two gears at the pitch circle, by which a tooth is
        /// thinner, e.g. `0mm`.
        pub backlash: Length,
        /// Gap between the tips of the teeth of the other gear and the root circle, which the
        /// dedendum is longer than the addendum, e.g. a quarter of the module.
        pub clearance: Length,
    }

    /// The profile of a gear with sinusoidal teeth.
    ///
    /// ```mu,sinusoidal_gear_profile
    /// __mu::geo2d::SinusoidalGearProfile(module = 1mm, teeth = 12, roundness = 0.5, stretch = 0.5);
    /// ```
    #[derive(Serialize, Deserialize, Debug)]
    #[builtin_primitive(Geometry2D)]
    pub struct SinusoidalGearProfile {
        /// Module of the gear (pitch diameter / number of teeth).
        pub module: Length,
        /// Number of teeth.
        pub teeth: Integer,
        /// Roundness of the teeth (`0.0..1.0`).
        pub roundness: Scalar,
        /// Stretch of the teeth (`0.0..1.0`).
        pub stretch: Scalar,
    }

    /// A text with a height.
    ///
    /// ```mu,text?mode=todo
    /// __mu::geo2d::Text(height = 10mm, text = "µcad", font_name = "");
    /// ```
    #[derive(Serialize, Deserialize, Debug)]
    #[builtin_primitive(Geometry2D)]
    pub struct Text {
        /// Height of the text.
        pub height: Length,
        /// The text.
        pub text: String,
        /// Font file (`*.ttf` or `*.otf`), a built-in font if empty.
        pub font_name: String,
    }

    /// A path like the `d` attribute of an SVG path, e.g. `M 0 0 L 10 0 L 10 10 Z`, with
    /// coordinates in millimeters.
    ///
    /// ```mu,svg_path
    /// __mu::geo2d::SvgPath(d = "M 0 0 L 10 0 L 10 10 Z", closed = true, flip = true);
    /// ```
    #[derive(Serialize, Deserialize, Debug)]
    #[builtin_primitive(Geometry2D)]
    pub struct SvgPath {
        /// The path data, the `d` attribute of an SVG path.
        pub d: String,
        /// Whether the path is closed into polygons, otherwise it is rendered as lines.
        pub closed: bool,
        /// Whether the y axis is flipped, because it points down in SVG and up in µcad.
        pub flip: bool,
    }
}

/// Built-in 3D primitives.
#[builtin_mod]
pub mod geo3d {
    use mucad_lang_types::Length;
    use mucad_macros::builtin_primitive;

    use super::*;

    /// A sphere with a radius.
    ///
    /// ```mu,sphere
    /// __mu::geo3d::Sphere(radius = 5mm);
    /// ```
    #[derive(Serialize, Deserialize, Debug)]
    #[builtin_primitive(Geometry3D)]
    pub struct Sphere {
        /// Radius of the sphere.
        pub radius: Length,
    }
}

/// Built-in operations.
#[builtin_mod]
pub mod ops {
    use mucad_lang_types::{
        Angle, Integer, Length, Mat3, ModelTree, Scalar, Vec3, math::AffineTransform,
        model::BooleanOp,
    };
    use mucad_macros::{builtin_boolean_op, builtin_op, builtin_transform};

    use super::*;

    /// Translate a model.
    ///
    /// ```mu,translate
    /// __mu::geo2d::Circle(radius = 5mm).__mu::ops::translate(x = 10mm, y = 0mm, z = 0mm);
    /// ```
    #[builtin_transform]
    pub struct Translate {
        /// Translation in X direction.
        pub x: Length,
        /// Translation in Y direction.
        pub y: Length,
        /// Translation in Z direction.
        pub z: Length,
    }

    impl From<Translate> for AffineTransform {
        fn from(Translate { x, y, z }: Translate) -> Self {
            AffineTransform::Translation { x, y, z }
        }
    }

    /// Translate a model by `x`, `y` and `z`.
    #[builtin_transform]
    pub fn translate(
        args: Arguments,
        ctx: &mut BuiltinEvalContext,
    ) -> Result<ModelTree, BuiltinError>;

    /// Rotate a model by a rotation matrix.
    ///
    /// ```mu,rotate
    /// __mu::geo2d::Rect(width = 8mm, height = 8mm, x = 0mm, y = 0mm)
    ///     .__mu::ops::rotate(__mu::math::rotate_xyz(x = 0°, y = 0°, z = 45°));
    /// ```
    #[builtin_transform]
    pub struct Rotate {
        /// Rotation matrix.
        pub matrix: Mat3,
    }

    impl From<Rotate> for AffineTransform {
        fn from(Rotate { matrix }: Rotate) -> Self {
            AffineTransform::RotateMatrix { m: matrix }
        }
    }

    /// Rotate a model by a rotation matrix.
    #[builtin_transform]
    pub fn rotate(args: Arguments, ctx: &mut BuiltinEvalContext)
    -> Result<ModelTree, BuiltinError>;

    /// Linear extrusion of a 2D model.
    ///
    /// ```mu,extrude
    /// __mu::geo2d::Rect(width = 8mm, height = 8mm, x = 0mm, y = 0mm).__mu::ops::extrude(height = 5mm, scale_x = 1.0, scale_y = 1.0, twist = 0°);
    /// ```
    #[builtin_op(Geometry2D -> Geometry3D)]
    pub struct Extrude {
        /// Height in mm.
        pub height: Length,
        /// Scale of the top in X direction.
        pub scale_x: Scalar,
        /// Scale of the top in Y direction.
        pub scale_y: Scalar,
        /// Twist angle of the top.
        pub twist: Angle,
    }

    /// Linear extrusion of a 2D model.
    #[builtin_op]
    pub fn extrude(
        args: Arguments,
        ctx: &mut BuiltinEvalContext,
    ) -> Result<ModelTree, BuiltinError>;

    /// Scale a model.
    ///
    /// ```mu,scale
    /// __mu::geo2d::Circle(radius = 5mm).__mu::ops::scale(x = 2.0, y = 1.0, z = 1.0);
    /// ```
    #[builtin_transform]
    pub struct Scale {
        /// Scale factor in X direction.
        pub x: Scalar,
        /// Scale factor in Y direction.
        pub y: Scalar,
        /// Scale factor in Z direction.
        pub z: Scalar,
    }

    impl From<Scale> for AffineTransform {
        fn from(Scale { x, y, z }: Scale) -> Self {
            AffineTransform::Scale(Vec3::new(x, y, z))
        }
    }

    /// Scale a model by `x`, `y` and `z`.
    #[builtin_transform]
    pub fn scale(args: Arguments, ctx: &mut BuiltinEvalContext) -> Result<ModelTree, BuiltinError>;

    /// Orient a model, so that its Z axis points towards a vector.
    ///
    /// ```mu,orient
    /// __mu::geo3d::Sphere(radius = 5mm).__mu::ops::orient(x = 1.0, y = 0.0, z = 0.0);
    /// ```
    #[builtin_transform]
    pub struct Orient {
        /// X component of the vector.
        pub x: Scalar,
        /// Y component of the vector.
        pub y: Scalar,
        /// Z component of the vector.
        pub z: Scalar,
    }

    impl From<Orient> for AffineTransform {
        fn from(Orient { x, y, z }: Orient) -> Self {
            AffineTransform::RotateMatrix {
                m: mucad_lang_types::math::orient_to_z(Vec3::new(x, y, z)),
            }
        }
    }

    /// Orient a model, so that its Z axis points towards the vector `(x, y, z)`.
    #[builtin_transform]
    pub fn orient(args: Arguments, ctx: &mut BuiltinEvalContext)
    -> Result<ModelTree, BuiltinError>;

    /// Union of all child models.
    ///
    /// ```mu,union
    /// {
    ///     __mu::geo2d::Circle(radius = 5mm);
    ///     __mu::geo2d::Rect(width = 8mm, height = 8mm, x = 0mm, y = 0mm);
    /// }.__mu::ops::union();
    /// ```
    #[builtin_boolean_op]
    pub struct Union;

    impl From<Union> for BooleanOp {
        fn from(_: Union) -> Self {
            BooleanOp::Union
        }
    }

    /// Union of all child models.
    #[builtin_boolean_op]
    pub fn union(args: Arguments, ctx: &mut BuiltinEvalContext) -> Result<ModelTree, BuiltinError>;

    /// Subtract all following child models from the first one.
    ///
    /// ```mu,subtract
    /// {
    ///     __mu::geo2d::Circle(radius = 5mm);
    ///     __mu::geo2d::Rect(width = 8mm, height = 8mm, x = 0mm, y = 0mm);
    /// }.__mu::ops::subtract();
    /// ```
    #[builtin_boolean_op]
    pub struct Subtract;

    impl From<Subtract> for BooleanOp {
        fn from(_: Subtract) -> Self {
            BooleanOp::Difference
        }
    }

    /// Subtract all following child models from the first one.
    #[builtin_boolean_op]
    pub fn subtract(
        args: Arguments,
        ctx: &mut BuiltinEvalContext,
    ) -> Result<ModelTree, BuiltinError>;

    /// Intersection of all child models.
    ///
    /// ```mu,intersect
    /// {
    ///     __mu::geo2d::Circle(radius = 5mm);
    ///     __mu::geo2d::Rect(width = 8mm, height = 8mm, x = 0mm, y = 0mm);
    /// }.__mu::ops::intersect();
    /// ```
    #[builtin_boolean_op]
    pub struct Intersect;

    impl From<Intersect> for BooleanOp {
        fn from(_: Intersect) -> Self {
            BooleanOp::Intersect
        }
    }

    /// Intersection of all child models.
    #[builtin_boolean_op]
    pub fn intersect(
        args: Arguments,
        ctx: &mut BuiltinEvalContext,
    ) -> Result<ModelTree, BuiltinError>;

    /// Repeat a model `n` times, e.g. to distribute the copies with `distribute_grid`.
    ///
    /// ```mu,multiply
    /// __mu::geo2d::Circle(radius = 2mm)
    ///     .__mu::ops::multiply(n = 4)
    ///     .__mu::ops::distribute_grid(x = -10mm, y = -10mm, width = 20mm, height = 20mm, rows = 2, columns = 2);
    /// ```
    #[builtin_op(Any -> Any)]
    pub struct Multiply {
        /// Number of copies.
        pub n: Integer,
    }

    /// Repeat a model `n` times, e.g. to distribute the copies with `distribute_grid`.
    #[builtin_op]
    pub fn multiply(
        args: Arguments,
        ctx: &mut BuiltinEvalContext,
    ) -> Result<ModelTree, BuiltinError>;

    /// Mirror a model at a plane (3D) or line (2D), keeping the original.
    ///
    /// ```mu,mirror
    /// __mu::geo2d::Circle(radius = 5mm)
    ///     .__mu::ops::translate(x = 10mm, y = 0mm, z = 0mm)
    ///     .__mu::ops::mirror(x = 0mm, y = 0mm, z = 0mm, nx = 1.0, ny = 0.0, nz = 0.0);
    /// ```
    #[builtin_op(Any -> Any)]
    pub struct Mirror {
        /// X position of a point on the mirror plane.
        pub x: Length,
        /// Y position of a point on the mirror plane.
        pub y: Length,
        /// Z position of a point on the mirror plane.
        pub z: Length,
        /// X component of the plane's normal.
        pub nx: Scalar,
        /// Y component of the plane's normal.
        pub ny: Scalar,
        /// Z component of the plane's normal.
        pub nz: Scalar,
    }

    /// Mirror a model at a plane (3D) or line (2D), keeping the original.
    #[builtin_op]
    pub fn mirror(args: Arguments, ctx: &mut BuiltinEvalContext)
    -> Result<ModelTree, BuiltinError>;

    /// Reflect a model at a plane (3D) or line (2D).
    ///
    /// ```mu,reflect
    /// __mu::geo2d::Circle(radius = 5mm)
    ///     .__mu::ops::translate(x = 10mm, y = 0mm, z = 0mm)
    ///     .__mu::ops::reflect(x = 0mm, y = 0mm, z = 0mm, nx = 1.0, ny = 0.0, nz = 0.0);
    /// ```
    #[builtin_op(Any -> Any)]
    pub struct Reflect {
        /// X position of a point on the reflection plane.
        pub x: Length,
        /// Y position of a point on the reflection plane.
        pub y: Length,
        /// Z position of a point on the reflection plane.
        pub z: Length,
        /// X component of the plane's normal.
        pub nx: Scalar,
        /// Y component of the plane's normal.
        pub ny: Scalar,
        /// Z component of the plane's normal.
        pub nz: Scalar,
    }

    /// Reflect a model at a plane (3D) or line (2D).
    #[builtin_op]
    pub fn reflect(
        args: Arguments,
        ctx: &mut BuiltinEvalContext,
    ) -> Result<ModelTree, BuiltinError>;

    /// Revolve a 2D model counter-clockwise about the Z axis, its Y axis becomes the Z axis.
    ///
    /// ```mu,revolve
    /// __mu::geo2d::Circle(radius = 2mm)
    ///     .__mu::ops::translate(x = 10mm, y = 0mm, z = 0mm)
    ///     .__mu::ops::revolve(angle = 360°);
    /// ```
    #[builtin_op(Geometry2D -> Geometry3D)]
    pub struct Revolve {
        /// Revolve angle.
        pub angle: Angle,
    }

    /// Revolve a 2D model counter-clockwise about the Z axis, its Y axis becomes the Z axis.
    #[builtin_op]
    pub fn revolve(
        args: Arguments,
        ctx: &mut BuiltinEvalContext,
    ) -> Result<ModelTree, BuiltinError>;

    /// Create a right-handed spiral about the Z axis from a 2D model, its Y axis becomes the Z axis.
    ///
    /// ```mu,spiralize
    /// __mu::geo2d::Circle(radius = 1mm)
    ///     .__mu::ops::spiralize(height = 0mm, inner_radius = 5mm, outer_radius = 10mm, angle = 720°);
    /// ```
    #[builtin_op(Geometry2D -> Geometry3D)]
    pub struct Spiralize {
        /// Height of the spiral.
        pub height: Length,
        /// Inner radius of the spiral.
        pub inner_radius: Length,
        /// Outer radius of the spiral.
        pub outer_radius: Length,
        /// Angle of the spiral.
        pub angle: Angle,
    }

    /// Create a right-handed spiral about the Z axis from a 2D model, its Y axis becomes the Z axis.
    #[builtin_op]
    pub fn spiralize(
        args: Arguments,
        ctx: &mut BuiltinEvalContext,
    ) -> Result<ModelTree, BuiltinError>;

    /// Move a model to the origin.
    ///
    /// ```mu,center
    /// __mu::geo2d::Rect(width = 8mm, height = 8mm, x = 0mm, y = 0mm).__mu::ops::center();
    /// ```
    #[builtin_op(Any -> Any)]
    pub struct Center;

    /// Move a model to the origin.
    #[builtin_op]
    pub fn center(args: Arguments, ctx: &mut BuiltinEvalContext)
    -> Result<ModelTree, BuiltinError>;

    /// Align a collection of models along a direction with spacing.
    ///
    /// ```mu,align
    /// {
    ///     __mu::geo2d::Circle(radius = 5mm);
    ///     __mu::geo2d::Rect(width = 8mm, height = 8mm, x = 0mm, y = 0mm);
    /// }.__mu::ops::align(x = 1.0, y = 0.0, z = 0.0, spacing = 2mm);
    /// ```
    #[builtin_op(Any -> Any)]
    pub struct Align {
        /// X component of the direction.
        pub x: Scalar,
        /// Y component of the direction.
        pub y: Scalar,
        /// Z component of the direction.
        pub z: Scalar,
        /// Spacing between the models.
        pub spacing: Length,
    }

    /// Align a collection of models along a direction with spacing.
    #[builtin_op]
    pub fn align(args: Arguments, ctx: &mut BuiltinEvalContext) -> Result<ModelTree, BuiltinError>;

    /// Distribute models in a rectangular grid.
    ///
    /// ```mu,distribute_grid
    /// __mu::geo2d::Circle(radius = [1mm, 2mm, 3mm, 4mm])
    ///     .__mu::ops::distribute_grid(x = -10mm, y = -10mm, width = 20mm, height = 20mm, rows = 2, columns = 2);
    /// ```
    #[builtin_op(Any -> Any)]
    pub struct DistributeGrid {
        /// X position of the grid.
        pub x: Length,
        /// Y position of the grid.
        pub y: Length,
        /// Width of the grid.
        pub width: Length,
        /// Height of the grid.
        pub height: Length,
        /// Number of rows.
        pub rows: Integer,
        /// Number of columns.
        pub columns: Integer,
    }

    /// Distribute models in a rectangular grid.
    #[builtin_op]
    pub fn distribute_grid(
        args: Arguments,
        ctx: &mut BuiltinEvalContext,
    ) -> Result<ModelTree, BuiltinError>;

    /// Convex hull of a model.
    ///
    /// ```mu,hull
    /// {
    ///     __mu::geo2d::Circle(radius = 5mm);
    ///     __mu::geo2d::Rect(width = 8mm, height = 8mm, x = 0mm, y = 0mm).__mu::ops::translate(x = 10mm, y = 0mm, z = 0mm);
    /// }.__mu::ops::hull();
    /// ```
    #[builtin_op(Any -> Any)]
    pub struct Hull;

    /// Convex hull of a model.
    #[builtin_op]
    pub fn hull(args: Arguments, ctx: &mut BuiltinEvalContext) -> Result<ModelTree, BuiltinError>;

    /// Offset the boundary of a 2D model by a distance.
    ///
    /// ```mu,buffer
    /// __mu::geo2d::Rect(width = 8mm, height = 8mm, x = 0mm, y = 0mm).__mu::ops::buffer(distance = 2mm);
    /// ```
    #[builtin_op(Geometry2D -> Geometry2D)]
    pub struct Buffer {
        /// Offset distance, negative values shrink the model.
        pub distance: Length,
    }

    /// Offset the boundary of a 2D model by a distance.
    #[builtin_op]
    pub fn buffer(args: Arguments, ctx: &mut BuiltinEvalContext)
    -> Result<ModelTree, BuiltinError>;
}

pub static __MU: &str = include_inner_docs!("src/mu.rs");
