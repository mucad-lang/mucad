// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The builtin library `__mu` of the compiler in the language reference, e.g. a page of the
//! marker `<!-- mucad:__mu::geo2d -->`.

use mucad_builtin::{
    BuiltinConstant, BuiltinFunction, BuiltinItem, BuiltinLibrary, BuiltinModule, BuiltinOperation,
    BuiltinPrimitive,
};
use mucad_lang_markdown::{Block, ListItem, Markdown, Section};

use crate::mdbook::{ToMd, doc_block};

/// The list of the modules of `__mu` with their summaries and links to their pages in the same
/// folder, e.g. `geo2d.md`.
pub fn modules() -> Markdown {
    let modules = BuiltinLibrary::new()
        .modules()
        .map(|module| {
            let name = module.info.item_name();
            let link = format!("[`{}`]({name}.md)", module.info.name);
            ListItem::new(match module.info.doc_summary() {
                "" => link,
                summary => format!("{link}: {summary}"),
            })
        })
        .collect::<Vec<_>>();
    Markdown::new(Section::list(0, "", modules).into_iter().collect())
}

/// The page of the builtin module `name`, e.g. `__mu::geo2d`, with the documentation of its
/// items, `None` for an unknown module.
pub fn module(name: &str) -> Option<Markdown> {
    BuiltinLibrary::new()
        .modules()
        .find(|module| module.info.name == name)
        .map(|module| module.to_md())
}

impl ToMd for BuiltinConstant {
    fn to_md(&self) -> Markdown {
        let value = Block::Paragraph(format!(
            "**{name} = {value}**",
            name = self.info.name,
            value = self.value()
        ));
        Markdown::page(
            format!("`{}`", self.info.item_name()),
            std::iter::once(value).chain(item_doc(self.info.doc)),
        )
    }
}

/// The documentation of an item, whose headings, e.g. `## Parameters`, are one level deeper,
/// below the heading of the item in the page of its module.
fn item_doc(doc: Option<&str>) -> Option<Block> {
    let mut code = false;
    let doc = doc.map(|doc| {
        doc.lines()
            .map(|line| {
                code ^= line.trim_start().starts_with("```");
                match !code && line.starts_with('#') {
                    true => format!("#{line}"),
                    false => line.to_string(),
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    });
    doc_block(doc.as_deref())
}

/// The page of a builtin with a signature, e.g. `> \`__mu::geo2d::Circle(radius: Length)\``.
fn signature_page(info: &mucad_lang_base::BuiltinInfo, ty: impl std::fmt::Display) -> Markdown {
    let signature = Block::BlockQuote(std::iter::once(format!("> `{}{ty}`", info.name)).collect());
    Markdown::page(
        format!("`{}`", info.item_name()),
        std::iter::once(signature).chain(item_doc(info.doc)),
    )
}

impl ToMd for BuiltinFunction {
    fn to_md(&self) -> Markdown {
        signature_page(&self.info, self.ty())
    }
}

impl ToMd for BuiltinPrimitive {
    fn to_md(&self) -> Markdown {
        signature_page(&self.info, self.ty())
    }
}

impl ToMd for BuiltinOperation {
    fn to_md(&self) -> Markdown {
        signature_page(&self.info, self.ty())
    }
}

impl ToMd for BuiltinItem {
    fn to_md(&self) -> Markdown {
        match &self {
            BuiltinItem::Constant(builtin_constant) => builtin_constant.to_md(),
            BuiltinItem::Function(builtin_function) => builtin_function.to_md(),
            BuiltinItem::Primitive(builtin_primitive) => builtin_primitive.to_md(),
            BuiltinItem::Operation(builtin_operation) => builtin_operation.to_md(),
            BuiltinItem::Module(builtin_module) => builtin_module.to_md(),
        }
    }
}

impl ToMd for BuiltinModule {
    /// The documentation of the module and of its items as sections.
    fn to_md(&self) -> Markdown {
        let mut md = Markdown::page(format!("`{}`", self.info.name), doc_block(self.info.doc));
        self.items().for_each(|item| md.nest(item.to_md(), 1));
        md
    }
}
