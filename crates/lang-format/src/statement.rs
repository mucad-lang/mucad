// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{Break, Column, Format, Node, extras::format_extras, node};

use mucad_lang_parse::ast;

/// The visibility in front of a definition, e.g. `pub `.
impl Format for mucad_lang_base::Spanned<ast::def::Visibility> {
    fn format(&self) -> Node {
        match self.value {
            ast::def::Visibility::Public => "pub ".into(),
        }
    }
}

impl Format for ast::Parameter {
    fn format(&self) -> Node {
        node!(self.extras =>
            self.doc
            match (&self.ty, &self.default) {
                (None, None) => self.id.format(),
                (None, Some(def)) => node!(self.id Node::Column(Column::Assign) " = " def),
                (Some(ty), None) => node!(self.id ": " ty),
                (Some(ty), Some(def)) => node!(self.id ": " ty Node::Column(Column::Assign) " = " def),
            }
        )
    }
}

impl Format for ast::ParameterList {
    fn format(&self) -> Node {
        let nodes: Vec<Node> = self.parameters.iter().map(|item| item.format()).collect();
        Node::bracketed(("(", ")"), &self.extras, nodes)
    }
}

impl Format for ast::def::WorkbenchKind {
    fn format(&self) -> Node {
        self.to_string().into()
    }
}

/// Without the trailing extras, see [`body_trailing_extras`].
impl Format for ast::def::Workbench {
    fn format(&self) -> Node {
        node!(self.extras.leading
            self.doc
            self.attr
            self.vis self.kind ' ' self.id
            self.parameters ' '
            self.body
        )
    }
}

/// Without the trailing extras, see [`body_trailing_extras`].
impl Format for ast::def::InlineModule {
    fn format(&self) -> Node {
        node!(self.extras.leading
            self.doc
            self.attr
            self.vis "mod " self.id ' '
            self.body
        )
    }
}

impl Format for ast::def::FileModule {
    fn format(&self) -> Node {
        node!(self.extras =>
            self.doc
            self.attr
            self.vis "mod " self.id
        )
    }
}

/// Without the trailing extras, see [`body_trailing_extras`].
impl Format for ast::def::Function {
    fn format(&self) -> Node {
        let return_type = match &self.return_type {
            Some(ty) => node!("-> " ty " "),
            None => Node::Nil,
        };

        node!(self.extras.leading
            self.doc
            self.attr
            self.vis "fn " self.id self.parameters " " return_type
            self.body
        )
    }
}

impl Format for ast::def::UseStatementPart {
    fn format(&self) -> Node {
        match &self {
            Self::Identifier(identifier) => identifier.format(),
            Self::Glob(_) => '*'.into(),
            Self::Error(_) => Node::Nil,
        }
    }
}

impl Format for ast::def::UseName {
    fn format(&self) -> Node {
        node!(self.extras =>
            if self.prefix.is_some() { "::" } else { "" }
            Node::join(self.parts.iter().map(|part| part.format()), "::")
        )
    }
}

impl Format for ast::def::Use {
    fn format(&self) -> Node {
        node!(self.extras =>
            self.attr
            self.vis "use " self.name
            self.use_as.as_ref().map(|ident| node!(" as " ident))
        )
    }
}

impl Format for ast::def::Constant {
    fn format(&self) -> Node {
        node!(self.extras =>
            self.doc
            self.attr
            self.vis "const " self.id Node::Column(Column::Assign) " = " self.expr
        )
    }
}

/// Without the trailing extras, see [`body_trailing_extras`].
impl Format for ast::Init {
    fn format(&self) -> Node {
        node!(self.extras.leading
            self.doc
            self.attr
            "init" self.parameters Break::Space self.body
        )
    }
}

impl Format for ast::Return {
    fn format(&self) -> Node {
        node!(self.extras =>
            "return"
            match &self.expr {
                Some(value) => node!(Break::Space value),
                None => Node::Nil
            }
        )
    }
}

impl Format for ast::LocalAssignment {
    fn format(&self) -> Node {
        let assignment = node!(
            self.id
            match &self.ty {
                Some(ty) => node!(':' Break::Space ty),
                None => Node::Nil,
            }
            Node::Column(Column::Assign) Break::Space '=' Break::Space
        );

        node!(self.extras =>
            self.attr
            assignment self.expr
        )
    }
}

impl Format for ast::PropertyAssignment {
    fn format(&self) -> Node {
        node!(self.extras =>
            self.doc
            self.attr
            "prop" Break::Space self.id
            self.ty.as_ref().map(|ty| node!(':' Break::Space ty))
            Node::Column(Column::Assign) " = " self.value
        )
    }
}

impl Format for ast::ExpressionStatement {
    fn format(&self) -> Node {
        node!(self.extras =>
            self.attr
            self.expr
        )
    }
}

impl Format for ast::InnerDocComment {
    fn format(&self) -> Node {
        Node::comment(self.line.as_str(), None)
    }
}

impl Format for ast::AttributeCommand {
    fn format(&self) -> Node {
        match &self {
            ast::AttributeCommand::Ident(identifier) => identifier.format(),
            ast::AttributeCommand::Assignment(local_assignment) => local_assignment.format(),
            ast::AttributeCommand::Call(call) => call.format(),
        }
    }
}

impl Format for ast::Attribute {
    fn format(&self) -> Node {
        let prefix = if self.is_inner { "#![" } else { "#[" };

        let nodes: Vec<Node> = self.commands.iter().map(|attr| attr.format()).collect();
        node!(self.extras =>
            Node::bracketed((prefix, "]"), &Default::default(), nodes)
        )
    }
}

impl Format for Vec<ast::Attribute> {
    fn format(&self) -> Node {
        if self.is_empty() {
            Node::Nil
        } else {
            self.iter()
                .map(|attr| node!(attr Break::Hard))
                .collect::<Vec<_>>()
                .into()
        }
    }
}

impl Format for ast::Attributes {
    fn format(&self) -> Node {
        self.0.format()
    }
}

impl Format for ast::Statement {
    fn format(&self) -> Node {
        match &self {
            Self::Workbench(workbench_definition) => workbench_definition.format(),
            Self::InlineModule(inline_module) => inline_module.format(),
            Self::FileModule(file_module) => file_module.format(),
            Self::Function(function_definition) => function_definition.format(),
            Self::InnerDocComment(comment) => comment.format(),
            Self::Use(use_statement) => use_statement.format(),
            Self::Const(const_assignment) => const_assignment.format(),
            Self::Init(init_definition) => init_definition.format(),
            Self::Return(r) => r.format(),
            Self::InnerAttribute(attribute) => attribute.format(),
            Self::LocalAssignment(local_assignment) => local_assignment.format(),
            Self::Property(property_assignment) => property_assignment.format(),
            Self::Expression(expression_statement) => expression_statement.format(),
            Self::Error(_) => Node::Nil,
        }
    }
}

/// The statements, each on its own line, and the tail, without the extras of the list.
///
/// A definition with a body is separated by a blank line from the statements before and after
/// it, but not from the start or the end of the list. The blank line is behind the comments on
/// the line of the statement before, and in front of the comments on the lines below it, which
/// belong to the next statement.
impl Format for ast::StatementList {
    fn format(&self) -> Node {
        /// Whether a statement is a definition with a body, e.g. a workbench or a function.
        fn has_body(statement: &ast::Statement) -> bool {
            matches!(
                statement,
                ast::Statement::Workbench(_)
                    | ast::Statement::InlineModule(_)
                    | ast::Statement::Function(_)
                    | ast::Statement::Init(_)
            )
        }

        /// The trailing extras of a definition with a body, which are formatted by the statement list,
        /// because they may contain comments on the lines below, which belong to the next statement.
        fn body_trailing_extras(statement: &ast::Statement) -> &[ast::ItemExtra] {
            match statement {
                ast::Statement::Workbench(def) => &def.extras.trailing.0,
                ast::Statement::InlineModule(def) => &def.extras.trailing.0,
                ast::Statement::Function(def) => &def.extras.trailing.0,
                ast::Statement::Init(def) => &def.extras.trailing.0,
                _ => &[],
            }
        }

        let count = self.statements.len() + usize::from(self.tail.is_some());
        let statements: Vec<Node> = self
            .statements
            .iter()
            .enumerate()
            .map(|(i, (statement, extras))| {
                let semicolon = statement.ends_with_semicolon().then_some(';');
                let next_has_body = self
                    .statements
                    .get(i + 1)
                    .is_some_and(|(next, _)| has_body(next));
                let blank = i + 1 < count && (has_body(statement) || next_has_body);

                // The trailing extras of a definition with a body and of the statement in the
                // list, which may contain comments on the lines below.
                let extras: Vec<ast::ItemExtra> = body_trailing_extras(statement)
                    .iter()
                    .chain(extras.0.iter())
                    .cloned()
                    .collect();

                let line_break = extras
                    .iter()
                    .position(|extra| {
                        matches!(extra, ast::ItemExtra::Whitespace(ast::Whitespace(ws)) if ws.contains('\n'))
                    })
                    .unwrap_or(extras.len());
                let (same_line, lines_below) = extras.split_at(line_break);

                node!(
                    statement semicolon format_extras(same_line) Break::Hard
                    blank.then_some(Break::Paragraph)
                    format_extras(lines_below) Break::Hard
                )
            })
            .collect();
        node!(statements self.tail.as_ref().map(|tail| tail.format()))
    }
}
