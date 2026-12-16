//! Backend tree-sitter: query highlights definisi bahasa dijalankan
//! dan nama capture-nya menjadi capture span; bila query tidak ada
//! atau tidak cocok, jenis simpul dipetakan secara generik.

use tree_sitter::StreamingIterator;

use crate::capture::CaptureName;
use crate::definition::LanguageDefinition;
use crate::{normalize_spans, HighlightSpan};

/// Meng-highlight teks dengan grammar definisi; `None` bila definisi
/// tanpa grammar atau parsing gagal, supaya pemakai jatuh ke fallback.
pub(crate) fn highlight(text: &str, definition: &LanguageDefinition) -> Option<Vec<HighlightSpan>> {
    let grammar = definition.grammar()?;
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&grammar).ok()?;
    let tree = parser.parse(text, None)?;
    let mut spans = match definition.compiled_query() {
        Some(query) => highlight_with_query(text, query, &tree),
        None => highlight_by_node_kind(&tree, definition),
    };
    normalize_spans(&mut spans, text.len());
    Some(spans)
}

fn highlight_with_query(
    text: &str,
    query: &tree_sitter::Query,
    tree: &tree_sitter::Tree,
) -> Vec<HighlightSpan> {
    let capture_names = query.capture_names();
    let mut cursor = tree_sitter::QueryCursor::new();
    let mut spans = Vec::new();
    let mut matches = cursor.matches(query, tree.root_node(), text.as_bytes());
    while let Some(found) = matches.next() {
        for capture in found.captures() {
            let name = capture_names
                .get(capture.index as usize)
                .copied()
                .unwrap_or("text");
            spans.push(HighlightSpan::with_capture(
                capture.node.byte_range(),
                CaptureName::new(name),
            ));
        }
    }
    spans
}

fn highlight_by_node_kind(
    tree: &tree_sitter::Tree,
    definition: &LanguageDefinition,
) -> Vec<HighlightSpan> {
    let mut spans = Vec::new();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if let Some(capture) = node_capture(node, definition) {
            spans.push(HighlightSpan::with_capture(node.byte_range(), capture));
            continue;
        }
        let mut cursor = node.walk();
        let children: Vec<tree_sitter::Node<'_>> = node.children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    spans
}

fn node_capture(
    node: tree_sitter::Node<'_>,
    definition: &LanguageDefinition,
) -> Option<CaptureName> {
    if node.is_error() || node.is_missing() {
        return Some(CaptureName::new(CaptureName::ERROR));
    }
    let kind = node.kind();
    let capture = match kind {
        "line_comment" | "block_comment" | "comment" => CaptureName::COMMENT,
        "string_literal"
        | "raw_string_literal"
        | "char_literal"
        | "string"
        | "template_string"
        | "string_scalar"
        | "double_quote_scalar"
        | "single_quote_scalar" => {
            let is_key = node.parent().is_some_and(|parent| {
                parent.kind() == "pair"
                    && parent
                        .child_by_field_name("key")
                        .is_some_and(|key| key.id() == node.id())
            });
            if is_key {
                CaptureName::PROPERTY
            } else {
                CaptureName::STRING
            }
        }
        "integer_literal" | "float_literal" | "number" | "integer" | "float" | "integer_scalar"
        | "float_scalar" => CaptureName::NUMBER,
        "boolean_literal" | "true" | "false" | "null" | "undefined" | "none" | "boolean" => {
            CaptureName::CONSTANT
        }
        "type_identifier" | "primitive_type" | "predefined_type" => CaptureName::TYPE,
        "field_identifier" | "property_identifier" | "bare_key" => CaptureName::PROPERTY,
        "attribute_item" | "inner_attribute_item" | "lifetime" | "decorator" => {
            CaptureName::ATTRIBUTE
        }
        "identifier" => {
            let parent_kind = node.parent().map_or("", |parent| parent.kind());
            if parent_kind.contains("function")
                || parent_kind == "call_expression"
                || parent_kind == "macro_invocation"
                || parent_kind == "call"
            {
                "function.call"
            } else {
                CaptureName::VARIABLE
            }
        }
        other if definition.config().is_control_keyword(other) => "keyword.control",
        other if definition.config().is_keyword(other) => CaptureName::KEYWORD,
        other
            if node.child_count() == 0
                && !other.is_empty()
                && other.chars().all(|ch| !ch.is_alphanumeric() && ch != '_') =>
        {
            if "(){}[];,.".contains(other) {
                CaptureName::PUNCTUATION
            } else {
                CaptureName::OPERATOR
            }
        }
        _ => return None,
    };
    Some(CaptureName::new(capture))
}
