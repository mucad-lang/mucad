// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Evaluation of symbols.

mod argument_match;

mod attribute;
mod builtin;
mod context;
mod function;
mod issue;
mod output;
mod source;
mod symbol;
mod workbench;

pub use argument_match::*;
pub use issue::*;

pub use context::{EvalContext, EvalContextBuilder};
pub use output::Output;

use mucad_lang_base::{IssueResult, PushIssue};
use mucad_lang_resolve::SymbolNodeId;
use mucad_lang_types::{ArgumentValueList, ModelTree, Value};

/// The eval compiler stage: evaluate the library of the context into a model tree.
///
/// Recoverable errors are returned with the model, see [`IssueResult`].
pub fn eval(mut context: EvalContext) -> IssueResult<ModelTree, EvalIssue> {
    let result = context.eval_library();
    into_model_tree(context, result)
}

/// Call the symbol `id` of the library of the context with `args` into a model tree,
/// e.g. a workbench with its arguments.
///
/// Recoverable errors are returned with the model, see [`IssueResult`].
pub fn call(
    mut context: EvalContext,
    id: SymbolNodeId,
    args: &ArgumentValueList,
) -> IssueResult<ModelTree, EvalIssue> {
    let result = context.call_library_symbol(id, args);
    into_model_tree(context, result)
}

/// The model tree of the value of an evaluation with the issues of the context.
fn into_model_tree(context: EvalContext, result: EvalResult) -> IssueResult<ModelTree, EvalIssue> {
    match result {
        Ok(value) => {
            let mut model_tree = ModelTree::from(value);
            model_tree.compute_hashes();
            Ok((model_tree, context.issues()))
        }
        Err(err) => {
            let mut issues = context.issues();
            issues.push_err(err);
            Err(issues)
        }
    }
}

/// Evaluation trait.
///
/// The return type `T` defines to which output type the type is evaluated.
pub trait Eval<T = Value> {
    /// Evaluate a syntax element into a type `T`.
    fn eval(&self, context: &mut EvalContext) -> EvalResult<T>;
}

impl<T> Eval<ModelTree> for T
where
    T: Eval,
{
    fn eval(&self, context: &mut EvalContext) -> EvalResult<ModelTree> {
        let value: Value = self.eval(context)?;
        Ok(value.into())
    }
}

/// Trait for calls with argument list.
pub trait Callable<T = Value> {
    /// Evaluate call into value (if possible).
    fn call(&self, args: &ArgumentValueList, context: &mut EvalContext) -> EvalResult<T>;
}

impl<T> Callable<ModelTree> for T
where
    T: Callable,
{
    fn call(&self, args: &ArgumentValueList, context: &mut EvalContext) -> EvalResult<ModelTree> {
        let value: Value = self.call(args, context)?;
        Ok(value.into())
    }
}
