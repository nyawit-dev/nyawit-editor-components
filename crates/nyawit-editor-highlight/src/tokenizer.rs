//! Mesin tokenizer fallback generik yang digerakkan konfigurasi bahasa.

use std::ops::Range;

use crate::capture::CaptureName;
use crate::definition::{LanguageConfig, LanguageDefinition, RuleEnd, TokenRule};
use crate::HighlightSpan;

pub(crate) fn is_ident_start(ch: char) -> bool {
    ch == '_' || ch == '$' || ch.is_alphabetic()
}

pub(crate) fn is_ident_continue(ch: char) -> bool {
    ch == '_' || ch == '$' || ch.is_alphanumeric()
}

fn ident_end(text: &str, start: usize) -> usize {
    let mut end = start;
    for ch in text[start..].chars() {
        if is_ident_continue(ch) {
            end += ch.len_utf8();
        } else {
            break;
        }
    }
    end
}

fn previous_non_space(text: &str, offset: usize) -> Option<char> {
    text[..offset].chars().rev().find(|ch| !ch.is_whitespace())
}

fn next_non_space(text: &str, offset: usize) -> Option<char> {
    text[offset..].chars().find(|ch| !ch.is_whitespace())
}

fn scan_quoted(text: &str, start: usize, quote: char) -> usize {
    let mut index = start + quote.len_utf8();
    while index < text.len() {
        let ch = text[index..].chars().next().unwrap_or('\0');
        match ch {
            '\\' => {
                index += 1;
                if index < text.len() {
                    index += text[index..].chars().next().map_or(0, char::len_utf8);
                }
            }
            '\n' => return index,
            _ if ch == quote => return index + ch.len_utf8(),
            _ => index += ch.len_utf8(),
        }
    }
    text.len()
}

fn scan_triple_quoted(text: &str, start: usize, quote: char) -> usize {
    let closing: String = std::iter::repeat_n(quote, 3).collect();
    let body = start + 3 * quote.len_utf8();
    text[body..]
        .find(&closing)
        .map_or(text.len(), |offset| body + offset + closing.len())
}

fn is_triple_quote(rest: &str, quote: char) -> bool {
    let mut chars = rest.chars();
    chars.next() == Some(quote) && chars.next() == Some(quote) && chars.next() == Some(quote)
}

fn scan_raw_string(text: &str, start: usize) -> Option<usize> {
    let rest = &text[start..];
    let prefix_len = if rest.starts_with("br") || rest.starts_with("cr") {
        2
    } else {
        1
    };
    let hashes = rest[prefix_len..]
        .bytes()
        .take_while(|b| *b == b'#')
        .count();
    if !rest[prefix_len + hashes..].starts_with('"') {
        return None;
    }
    let closing = format!("\"{}", "#".repeat(hashes));
    let body = start + prefix_len + hashes + 1;
    Some(
        text[body..]
            .find(&closing)
            .map_or(text.len(), |offset| body + offset + closing.len()),
    )
}

fn is_python_string_prefix(prefix: &str) -> bool {
    match prefix.len() {
        1 => matches!(
            prefix.as_bytes()[0].to_ascii_lowercase(),
            b'b' | b'f' | b'r' | b'u'
        ),
        2 => matches!(
            (
                prefix.as_bytes()[0].to_ascii_lowercase(),
                prefix.as_bytes()[1].to_ascii_lowercase(),
            ),
            (b'r', b'b') | (b'b', b'r') | (b'r', b'f') | (b'f', b'r')
        ),
        _ => false,
    }
}

fn match_prefixed_string(rest: &str, config: &LanguageConfig) -> Option<(usize, char)> {
    let bytes = rest.as_bytes();
    for prefix_len in [2_usize, 1_usize] {
        if bytes.len() <= prefix_len {
            continue;
        }
        let quote_byte = bytes[prefix_len];
        if quote_byte != b'"' && quote_byte != b'\'' {
            continue;
        }
        let prefix = &rest[..prefix_len];
        if !prefix.is_ascii() {
            continue;
        }
        let quote = quote_byte as char;
        let is_rust_prefix = config.raw_strings
            && matches!(prefix, "b" | "c")
            && (quote == '"' || (prefix == "b" && quote == '\''));
        let is_other_prefix = !config.raw_strings
            && config.string_quotes.contains(&quote)
            && is_python_string_prefix(prefix);
        if is_rust_prefix || is_other_prefix {
            return Some((prefix_len, quote));
        }
    }
    None
}

fn is_screaming_snake_case(word: &str) -> bool {
    word.contains('_')
        && word.chars().any(char::is_uppercase)
        && word
            .chars()
            .all(|ch| ch.is_uppercase() || ch.is_ascii_digit() || ch == '_')
}

fn scan_block_comment(text: &str, start: usize, open: &str, close: &str, nested: bool) -> usize {
    if open.is_empty() || close.is_empty() {
        return start;
    }
    let mut depth = 0_usize;
    let mut cursor = start;
    while cursor < text.len() {
        if text[cursor..].starts_with(open) {
            depth += 1;
            cursor += open.len();
        } else if text[cursor..].starts_with(close) {
            depth = depth.saturating_sub(1);
            cursor += close.len();
            if depth == 0 || !nested {
                return cursor;
            }
        } else {
            cursor += text[cursor..].chars().next().map_or(1, char::len_utf8);
        }
    }
    text.len()
}

fn scan_balanced(text: &str, start: usize, open: char, close: char) -> usize {
    let mut depth = 0_usize;
    let mut cursor = start;
    while cursor < text.len() {
        let ch = text[cursor..].chars().next().unwrap_or('\0');
        if ch == open {
            depth += 1;
        } else if ch == close {
            depth = depth.saturating_sub(1);
            cursor += ch.len_utf8();
            if depth == 0 {
                return cursor;
            }
            continue;
        }
        cursor += ch.len_utf8();
    }
    text.len()
}

fn push(spans: &mut Vec<HighlightSpan>, range: Range<usize>, capture: &'static str) {
    if range.start < range.end {
        spans.push(HighlightSpan::with_capture(
            range,
            CaptureName::from_static(capture),
        ));
    }
}

fn custom_rule_match(rule: &TokenRule, text: &str, start: usize) -> Option<usize> {
    let rest = &text[start..];
    match rule {
        TokenRule::Words { words, .. } => {
            let ch = rest.chars().next()?;
            if !is_ident_start(ch) {
                return None;
            }
            let end = ident_end(text, start);
            (end > start && words.iter().any(|word| word == &text[start..end])).then_some(end)
        }
        TokenRule::Prefix { prefix, until, .. } => {
            if prefix.is_empty() || !rest.starts_with(prefix.as_str()) {
                return None;
            }
            let body = start + prefix.len();
            let end = match until {
                RuleEnd::LineEnd => rest.find('\n').map_or(text.len(), |offset| start + offset),
                RuleEnd::Whitespace => text[body..]
                    .find(char::is_whitespace)
                    .map_or(text.len(), |offset| body + offset),
                RuleEnd::WordEnd => ident_end(text, body),
            };
            (end > start).then_some(end)
        }
        TokenRule::Delimited {
            start: open,
            end: close,
            ..
        } => {
            if open.is_empty() || close.is_empty() || !rest.starts_with(open.as_str()) {
                return None;
            }
            let body = start + open.len();
            let end = text[body..]
                .find(close.as_str())
                .map_or(text.len(), |offset| body + offset + close.len());
            (end > start).then_some(end)
        }
        TokenRule::Matcher { matcher, .. } => matcher(rest)
            .filter(|len| *len > 0 && start + len <= text.len() && rest.is_char_boundary(*len))
            .map(|len| start + len),
    }
}

fn tokenize_interpolated(
    definition: &LanguageDefinition,
    text: &str,
    start: usize,
    quote: char,
    multiline: bool,
    spans: &mut Vec<HighlightSpan>,
) -> usize {
    let mut segment = start;
    let mut index = start + quote.len_utf8();
    while index < text.len() {
        let rest = &text[index..];
        let ch = rest.chars().next().unwrap_or('\0');
        if ch == '\\' {
            index += 1 + rest[1..].chars().next().map_or(0, char::len_utf8);
        } else if rest.starts_with("${") {
            push(spans, segment..index, CaptureName::STRING);
            let inner_start = index + 2;
            let inner_end = scan_balanced(text, index + 1, '{', '}');
            let has_close =
                inner_end > inner_start && text.as_bytes().get(inner_end - 1) == Some(&b'}');
            let inner_close = if has_close { inner_end - 1 } else { inner_end };
            push(spans, index..inner_start, CaptureName::PUNCTUATION);
            if inner_close > inner_start {
                let mut inner = tokenize(definition, &text[inner_start..inner_close]);
                for span in &mut inner {
                    span.range.start += inner_start;
                    span.range.end += inner_start;
                }
                spans.extend(inner);
            }
            if has_close {
                push(spans, inner_close..inner_end, CaptureName::PUNCTUATION);
            }
            segment = inner_end;
            index = inner_end;
        } else if ch == quote {
            let end = index + ch.len_utf8();
            push(spans, segment..end, CaptureName::STRING);
            return end;
        } else if ch == '\n' && !multiline {
            push(spans, segment..index, CaptureName::STRING);
            return index;
        } else {
            index += ch.len_utf8();
        }
    }
    push(spans, segment..text.len(), CaptureName::STRING);
    text.len()
}

fn tokenize_markup_tag(text: &str, start: usize, spans: &mut Vec<HighlightSpan>) -> Option<usize> {
    let rest = &text[start..];
    let mut cursor = start + 1;
    if text[cursor..].starts_with('/') {
        cursor += 1;
    }
    let name_start = cursor;
    let name_ch = text[cursor..].chars().next()?;
    if !name_ch.is_alphabetic() {
        return None;
    }
    cursor = ident_end(text, cursor);
    while text[cursor..].starts_with(['-', ':']) {
        cursor += 1;
        cursor = ident_end(text, cursor);
    }
    push(spans, start..name_start, CaptureName::PUNCTUATION);
    push(spans, name_start..cursor, CaptureName::TAG);
    while cursor < text.len() {
        let ch = text[cursor..].chars().next().unwrap_or('\0');
        if ch == '>' {
            push(spans, cursor..cursor + 1, CaptureName::PUNCTUATION);
            return Some(cursor + 1);
        }
        if ch.is_whitespace() || ch == '/' {
            cursor += ch.len_utf8();
        } else if ch == '"' || ch == '\'' {
            let end = scan_quoted(text, cursor, ch);
            push(spans, cursor..end, CaptureName::STRING);
            cursor = end;
        } else if is_ident_start(ch) {
            let end = ident_end(text, cursor);
            push(spans, cursor..end, CaptureName::ATTRIBUTE);
            cursor = end;
        } else {
            push(spans, cursor..cursor + ch.len_utf8(), CaptureName::OPERATOR);
            cursor += ch.len_utf8();
        }
        if rest[..cursor - start].contains('\n') && cursor - start > 512 {
            break;
        }
    }
    Some(cursor)
}

fn tokenize_markdown_inline(
    text: &str,
    start: usize,
    spans: &mut Vec<HighlightSpan>,
) -> Option<usize> {
    let rest = &text[start..];
    if rest.starts_with("**") || rest.starts_with("__") {
        let marker = &rest[..2];
        if let Some(offset) = rest[2..].find(marker) {
            let end = start + 2 + offset + 2;
            push(spans, start..end, "markup.bold");
            return Some(end);
        }
        return None;
    }
    if rest.starts_with('`') && !rest.starts_with("```") {
        if let Some(offset) = rest[1..].find('`') {
            let end = start + 1 + offset + 1;
            if !text[start..end].contains('\n') {
                push(spans, start..end, "markup.raw");
                return Some(end);
            }
        }
        return None;
    }
    if rest.starts_with('[') {
        if let Some(close) = rest.find("](") {
            if let Some(paren) = rest[close + 2..].find(')') {
                let label_end = start + close;
                let url_start = label_end + 2;
                let url_end = url_start + paren;
                push(spans, start..start + 1, CaptureName::PUNCTUATION);
                push(spans, start + 1..label_end, "markup.link.text");
                push(spans, label_end..url_start, CaptureName::PUNCTUATION);
                push(spans, url_start..url_end, "markup.link.url");
                push(spans, url_end..url_end + 1, CaptureName::PUNCTUATION);
                return Some(url_end + 1);
            }
        }
        return None;
    }
    None
}

/// Men-tokenize teks memakai konfigurasi dan aturan custom definisi.
pub(crate) fn tokenize(definition: &LanguageDefinition, text: &str) -> Vec<HighlightSpan> {
    let config = definition.config();
    let mut spans = Vec::new();
    let mut index = 0;
    let mut prev_index = 0;
    let mut at_line_indent = true;
    while index < text.len() {
        if index > prev_index {
            let consumed = &text[prev_index..index];
            if let Some(nl) = consumed.rfind('\n') {
                at_line_indent = consumed[nl + 1..].bytes().all(|b| b == b' ' || b == b'\t');
            } else if at_line_indent {
                at_line_indent = consumed.bytes().all(|b| b == b' ' || b == b'\t');
            }
            prev_index = index;
        }
        let rest = &text[index..];
        let ch = rest.chars().next().unwrap_or('\0');
        if ch.is_whitespace() {
            index += ch.len_utf8();
            continue;
        }
        let mut matched_custom = false;
        for rule in definition.rules() {
            if let Some(end) = custom_rule_match(rule, text, index) {
                if end > index && end <= text.len() && text.is_char_boundary(end) {
                    spans.push(HighlightSpan::with_capture(
                        index..end,
                        rule.capture().clone(),
                    ));
                    index = end;
                    matched_custom = true;
                    break;
                }
            }
        }
        if matched_custom {
            continue;
        }
        if config
            .line_comments
            .iter()
            .any(|prefix| !prefix.is_empty() && rest.starts_with(prefix.as_str()))
        {
            let end = rest.find('\n').map_or(text.len(), |offset| index + offset);
            if end > index {
                push(&mut spans, index..end, CaptureName::COMMENT);
                index = end;
                continue;
            }
        }
        if let Some(block) = config.block_comments.iter().find(|block| {
            !block.start.is_empty()
                && !block.end.is_empty()
                && rest.starts_with(block.start.as_str())
        }) {
            let end = scan_block_comment(text, index, &block.start, &block.end, block.nested);
            if end <= index {
                index += ch.len_utf8();
                continue;
            }
            push(&mut spans, index..end, CaptureName::COMMENT);
            index = end;
            continue;
        }
        if config.headings && at_line_indent && ch == '#' {
            let hashes = rest.chars().take_while(|c| *c == '#').count();
            if hashes <= 6 && rest[hashes..].starts_with([' ', '\t']) {
                let end = rest.find('\n').map_or(text.len(), |offset| index + offset);
                push(&mut spans, index..end, "markup.heading");
                index = end;
                continue;
            }
        }
        if config.table_headers && at_line_indent && ch == '[' {
            let line_end = rest.find('\n').map_or(text.len(), |offset| index + offset);
            if text[index..line_end].trim_end().ends_with(']') {
                push(&mut spans, index..line_end, CaptureName::TAG);
                index = line_end;
                continue;
            }
        }
        if let Some(prefix) = config
            .attribute_prefixes
            .iter()
            .filter(|prefix| !prefix.is_empty() && rest.starts_with(prefix.as_str()))
            .max_by_key(|prefix| prefix.len())
        {
            let end = if prefix.ends_with('[') {
                let open_at = index + prefix.len() - 1;
                scan_balanced(text, open_at, '[', ']')
            } else {
                index + prefix.len()
            };
            if end > index {
                push(&mut spans, index..end, CaptureName::ATTRIBUTE);
                index = end;
                continue;
            }
        }
        if config.markdown_inline {
            if let Some(end) = tokenize_markdown_inline(text, index, &mut spans) {
                index = end;
                continue;
            }
        }
        if config.markup_tags && ch == '<' {
            if let Some(end) = tokenize_markup_tag(text, index, &mut spans) {
                index = end;
                continue;
            }
        }
        if config.decorators && ch == '@' {
            let name_start = index + 1;
            if text[name_start..]
                .chars()
                .next()
                .is_some_and(is_ident_start)
            {
                let mut end = ident_end(text, name_start);
                while text[end..].starts_with('.')
                    && text[end + 1..].chars().next().is_some_and(is_ident_start)
                {
                    end = ident_end(text, end + 1);
                }
                push(&mut spans, index..end, CaptureName::ATTRIBUTE);
                index = end;
                continue;
            }
        }
        if config.raw_strings
            && (rest.starts_with("r\"")
                || rest.starts_with("r#")
                || rest.starts_with("br\"")
                || rest.starts_with("br#")
                || rest.starts_with("cr\"")
                || rest.starts_with("cr#"))
        {
            if let Some(end) = scan_raw_string(text, index) {
                push(&mut spans, index..end, CaptureName::STRING);
                index = end;
                continue;
            }
        }
        if config.template_quote == Some(ch) {
            index = tokenize_interpolated(definition, text, index, ch, true, &mut spans);
            continue;
        }
        if config.string_quotes.contains(&ch) {
            let triple = config.triple_quoted_strings && is_triple_quote(rest, ch);
            if triple {
                let end = scan_triple_quoted(text, index, ch);
                push(&mut spans, index..end, CaptureName::STRING);
                index = end;
            } else if config.string_interpolation {
                index = tokenize_interpolated(definition, text, index, ch, false, &mut spans);
            } else {
                let end = scan_quoted(text, index, ch);
                let capture = if config.key_value_pairs && next_non_space(text, end) == Some(':') {
                    CaptureName::PROPERTY
                } else {
                    CaptureName::STRING
                };
                push(&mut spans, index..end, capture);
                index = end;
            }
            continue;
        }
        if ch == '\'' && config.lifetimes {
            let mut chars = rest[1..].chars();
            match (chars.next(), chars.next()) {
                (Some('\\'), Some(_)) => {
                    let end = scan_quoted(text, index, '\'');
                    push(&mut spans, index..end, CaptureName::STRING);
                    index = end;
                }
                (Some(inner), Some('\'')) if inner != '\'' => {
                    let end = index + 1 + inner.len_utf8() + 1;
                    push(&mut spans, index..end, CaptureName::STRING);
                    index = end;
                }
                _ => {
                    let end = ident_end(text, index + 1);
                    if end > index + 1 {
                        push(&mut spans, index..end, CaptureName::ATTRIBUTE);
                        index = end;
                    } else {
                        push(&mut spans, index..index + 1, CaptureName::PUNCTUATION);
                        index += 1;
                    }
                }
            }
            continue;
        }
        if ch.is_ascii_digit() {
            let mut end = index;
            while end < text.len() {
                let byte = text.as_bytes()[end];
                if byte.is_ascii_alphanumeric()
                    || byte == b'_'
                    || (byte == b'.'
                        && text.as_bytes().get(end + 1).is_some_and(u8::is_ascii_digit))
                {
                    end += 1;
                } else {
                    break;
                }
            }
            push(&mut spans, index..end, CaptureName::NUMBER);
            index = end;
            continue;
        }
        if is_ident_start(ch) {
            if let Some((prefix_len, quote)) = match_prefixed_string(rest, config) {
                let quote_start = index + prefix_len;
                let quote_rest = &text[quote_start..];
                let end = if config.triple_quoted_strings && is_triple_quote(quote_rest, quote) {
                    scan_triple_quoted(text, quote_start, quote)
                } else {
                    scan_quoted(text, quote_start, quote)
                };
                push(&mut spans, index..end, CaptureName::STRING);
                index = end;
                continue;
            }
            let end = ident_end(text, index);
            let word = &text[index..end];
            let after = next_non_space(text, end);
            let before = previous_non_space(text, index);
            let capture = if config.is_control_keyword(word) {
                "keyword.control"
            } else if config.is_keyword(word) {
                CaptureName::KEYWORD
            } else if config.is_constant(word) {
                CaptureName::CONSTANT
            } else if config.is_builtin_type(word) {
                CaptureName::TYPE
            } else if before == Some('.') {
                if after == Some('(') {
                    "function.call"
                } else {
                    CaptureName::PROPERTY
                }
            } else if config.key_value_pairs
                && (after == Some(':') || after == Some('='))
                && before != Some(':')
            {
                CaptureName::PROPERTY
            } else if is_screaming_snake_case(word) {
                CaptureName::CONSTANT
            } else if word.chars().next().is_some_and(char::is_uppercase) {
                CaptureName::TYPE
            } else if after == Some('(') || after == Some('!') {
                "function.call"
            } else {
                CaptureName::VARIABLE
            };
            push(&mut spans, index..end, capture);
            index = end;
            continue;
        }
        if config
            .constants
            .iter()
            .any(|constant| constant.len() == ch.len_utf8() && constant.starts_with(ch))
        {
            let prev_is_delim = index == 0
                || text[..index]
                    .chars()
                    .next_back()
                    .is_some_and(|prev| prev.is_whitespace() || ":[,{".contains(prev));
            let next_is_delim = rest[ch.len_utf8()..]
                .chars()
                .next()
                .is_none_or(|next| next.is_whitespace() || ",]}".contains(next));
            if prev_is_delim && next_is_delim {
                push(
                    &mut spans,
                    index..index + ch.len_utf8(),
                    CaptureName::CONSTANT,
                );
                index += ch.len_utf8();
                continue;
            }
        }
        if "(){}[];,.".contains(ch) {
            push(
                &mut spans,
                index..index + ch.len_utf8(),
                CaptureName::PUNCTUATION,
            );
            index += ch.len_utf8();
            continue;
        }
        if config.operators.contains(ch) {
            let mut end = index + ch.len_utf8();
            while end < text.len() {
                let next = text[end..].chars().next().unwrap_or('\0');
                if config.operators.contains(next)
                    && !config.line_comments.iter().any(|prefix| {
                        !prefix.is_empty() && text[end..].starts_with(prefix.as_str())
                    })
                {
                    end += next.len_utf8();
                } else {
                    break;
                }
            }
            push(&mut spans, index..end, CaptureName::OPERATOR);
            index = end;
            continue;
        }
        push(&mut spans, index..index + ch.len_utf8(), CaptureName::TEXT);
        index += ch.len_utf8();
    }
    spans
}
