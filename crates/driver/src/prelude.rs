// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! µcad driver prelude
//!
//! Preferably include with: `use mucad_driver::prelude as mu;`
//! To use the traits: `use mu::traits::*;`

// =========================================================================
// --- Core & Geometry ---
// =========================================================================

/// Symbols from `mucad_core`
pub mod core {
    pub use mucad_core::*;
}

pub use core::{Color, Scalar};

/// Symbols from `mucad_viewer_utils`, the utilities of the viewers, with the feature `viewer`.
#[cfg(feature = "viewer")]
pub mod viewer {
    pub use mucad_viewer_utils::*;
}

// =========================================================================
// --- Language Infrastructure & Pipeline ---
// =========================================================================

/// Symbols from `mucad_base`
pub mod base {
    pub use mucad_lang_base::*;
}

pub use base::{
    Artifact, ArtifactKind, Diagnostic, Diagnostics, HashId, HashMap, HashSet, Hashed, Identifier,
    IssueResult, MUCAD_EXTENSION, MUCAD_EXTENSIONS, MUCAD_VERSION, Refer, Shared, SharedMut,
    Source, SourceKind, SourceLocation, SrcRef, StageResult, TextEdit, Url,
};

/// Symbols from `mucad_lang_parse`
pub mod parse {
    pub use mucad_lang_parse::*;
}

pub use parse::{Ast, ast, parse};

/// Symbols from `mucad_lang_lower`
pub mod lower {
    pub use mucad_lang_lower::*;
}

pub use lower::{Ir, ir, lower};

/// Symbols from `mucad_lang_resolve`
pub mod resolve {
    pub use mucad_lang_resolve::*;
}

pub use resolve::{Library, ResolveContext, ResolveLibraryContext, locate};

/// Symbols from `mucad_lang_eval`
pub mod eval {
    pub use mucad_lang_eval::*;
}

pub use eval::{EvalContext, Output};

/// Symbols from `mucad_lang_types`
pub mod types {
    pub use mucad_lang_types::*;
}

pub use types::{ArgumentValue, ArgumentValueList, Arguments, ModelTree, Value};

// =========================================================================
// --- Built-in and standard library & Documentation Generation ---
// =========================================================================

/// Symbols from `mucad_builtin`
pub mod builtin {
    pub use mucad_builtin::*;
}

pub use builtin::BuiltinLibrary;

pub mod stdlib {
    pub use mucad_std::*;

    use super::{Library, ResolveContext, Shared};

    /// Load the standard library.
    ///
    /// TODO: Error handling.
    pub fn load(path: impl AsRef<std::path::Path>) -> Shared<Library> {
        let mut resolve_context = ResolveContext::new();
        let (stdlib_id, _) = resolve_context.load_external_library(path).unwrap();

        resolve_context
            .lib_cache()
            .with_read(|lib_cache| lib_cache.get(&stdlib_id))
            .unwrap()
    }
}

/// Symbols from `mucad_docgen`
pub mod docgen {
    pub use mucad_docgen::*;
}

pub mod md {
    pub use mucad_lang_markdown::*;
}

// =========================================================================
// --- Driver Core, Configs & Commands ---
// =========================================================================

pub use crate::config::DriverConfig;

#[cfg(not(target_arch = "wasm32"))]
pub use crate::watcher::Watcher;

pub use crate::{Compiler, compiler::CompileResult};

pub use crate::{Report, Result, report};

pub mod format {
    pub use mucad_lang_format::*;
}

pub use crate::Formatter;
pub use format::{FormatConfig, FormatError, Formatted, format};

/// Symbols from `mucad_render`
pub mod render {
    pub use mucad_render::*;
}

pub use render::RenderResolution;

/// Symbols from `mucad_export`
pub mod export {
    pub use mucad_export::*;
}

pub use crate::{ExportFile, Exporter, config::ExporterConfig};

pub use crate::share;

// =========================================================================
// --- Traits Namespace ---
// =========================================================================

/// Common traits across all µcad layers.
///
/// Import with: `use mucad_driver::prelude::traits::*;`
pub mod traits {
    pub use super::{
        base::{Identifiable, RenderDiag, SrcReferrer, ToHash},
        core::{CalcBounds2D, CalcBounds3D},
        docgen::GenerateDoc,
    };
}
