use std::fmt::Write;

use crate::{Block, BlockKind, DiffResult, DiffSpan, SpanTag, TypstLabel, TypstRaw};

const PREAMBLE: &str = r##"#let diff-added(body) = {
  set text(fill: rgb("#0000ff"))
  underline(body)
}
#let diff-deleted(body) = {
  show math.equation: set math.equation(numbering: none)
  set text(fill: rgb("#cc0000"))
  strike(body)
}
"##;

/// Render a list of diff results into a compilable Typst source string.
pub fn render(results: &[DiffResult]) -> String {
    let mut out = String::new();
    out.push_str(PREAMBLE);
    out.push('\n');
    write_body(results, &mut out);
    out
}

/// Render diff results without the preamble that defines `diff-added` and
/// `diff-deleted`. The caller must make those functions available.
pub fn render_body(results: &[DiffResult]) -> String {
    let mut out = String::new();
    write_body(results, &mut out);
    out
}

/// Append the rendered diff results to `out`.
fn write_body(results: &[DiffResult], out: &mut String) {
    let mut results = results.iter().peekable();
    while let Some(result) = results.next() {
        match result {
            DiffResult::Unchanged(block) => {
                render_block(block, out);
                out.push('\n');
            }
            // A label after the wrapper would label the styled wrapper, which
            // cannot be referenced. Keep it inside, next to the equation.
            DiffResult::Added(Block::Equation { content, .. })
                if let Some(label) = results.peek().copied().and_then(next_label) =>
            {
                results.next();
                write!(
                    out,
                    "#diff-added[{} {label}]",
                    escape_content(content, false)
                )
                .unwrap();
                out.push('\n');
            }
            DiffResult::Added(block) => {
                render_added_or_deleted(block, DiffTag::Added, out);
                out.push('\n');
            }
            DiffResult::Deleted(block) => {
                render_added_or_deleted(block, DiffTag::Deleted, out);
                out.push('\n');
            }
            DiffResult::Modified { kind, spans } => {
                render_modified(kind, spans, out);
                out.push('\n');
            }
        }
        // Always add a blank line between blocks (paragraph break).
        // Parbreaks are filtered out before diffing, so we insert them
        // unconditionally here instead.
        out.push('\n');
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DiffTag {
    Added,
    Deleted,
}

impl DiffTag {
    fn func_name(self) -> &'static str {
        match self {
            DiffTag::Added => "diff-added",
            DiffTag::Deleted => "diff-deleted",
        }
    }
}

/// Render a block unchanged.
fn render_block(block: &Block, out: &mut String) {
    match block {
        Block::Paragraph { source_text } => out.push_str(source_text),
        Block::Heading { depth, body_text } => {
            write_heading_prefix(*depth, out);
            out.push_str(body_text);
        }
        Block::ListItem { body_text } => {
            out.push_str("- ");
            out.push_str(body_text);
        }
        Block::EnumItem { number, body_text } => {
            write_enum_prefix(*number, out);
            out.push_str(body_text);
        }
        Block::TermItem { term, description } => {
            out.push_str("/ ");
            out.push_str(term);
            out.push_str(": ");
            out.push_str(description);
        }
        Block::RawBlock { content } => out.push_str(content),
        Block::Equation { content, .. } => out.push_str(content),
        Block::FuncCall { content } => out.push_str(content),
        Block::Parbreak => {} // newline added by caller
    }
}

/// Returns true if the text consists only of a Typst label `<...>`.
fn is_label_only(text: &str) -> bool {
    TypstLabel::is_only(text)
}

/// Returns the label if this result is a label that will be output bare.
fn next_label(result: &DiffResult) -> Option<&str> {
    match result {
        DiffResult::Unchanged(Block::Paragraph { source_text })
        | DiffResult::Added(Block::Paragraph { source_text })
            if is_label_only(source_text) =>
        {
            Some(source_text.trim())
        }
        _ => None,
    }
}

/// Render a block wrapped in #diff-added[...] or #diff-deleted[...].
fn render_added_or_deleted(block: &Block, tag: DiffTag, out: &mut String) {
    let escape_refs = tag == DiffTag::Deleted;
    let func = tag.func_name();

    match block {
        Block::Paragraph { source_text } => {
            // Labels must be output bare so they attach to the preceding element.
            // Deleted labels are suppressed to avoid duplicates with added labels.
            if is_label_only(source_text) {
                if tag == DiffTag::Added {
                    out.push_str(source_text.trim());
                }
                return;
            }
            write!(
                out,
                "#{}[{}]",
                func,
                escape_content(source_text, escape_refs)
            )
            .unwrap();
        }
        Block::Heading { depth, body_text } => {
            write_heading_prefix(*depth, out);
            write!(out, "#{}[{}]", func, escape_content(body_text, escape_refs)).unwrap();
        }
        Block::ListItem { body_text } => {
            out.push_str("- ");
            write!(out, "#{}[{}]", func, escape_content(body_text, escape_refs)).unwrap();
        }
        Block::EnumItem { number, body_text } => {
            write_enum_prefix(*number, out);
            write!(out, "#{}[{}]", func, escape_content(body_text, escape_refs)).unwrap();
        }
        Block::TermItem { term, description } => {
            // Typst needs the separator outside both content blocks.
            write!(
                out,
                "/ #{func}[{}]: #{func}[{}]",
                escape_content(term, escape_refs),
                escape_content(description, escape_refs)
            )
            .unwrap();
        }
        // Raw blocks and equations are content-mode; they can be wrapped.
        Block::RawBlock { content } | Block::Equation { content, .. } => {
            write!(out, "#{}[{}]", func, escape_content(content, escape_refs)).unwrap();
        }
        // FuncCall represents code-mode expressions (#import, #show, etc.).
        // Wrapping them in a content block would change their semantics,
        // so we output added code as-is and deleted code as comments.
        Block::FuncCall { content } => {
            if tag == DiffTag::Added {
                out.push_str(content);
            } else {
                for line in content.lines() {
                    write!(out, "// {line}").unwrap();
                    out.push('\n');
                }
                // Remove the trailing newline since the caller adds one.
                if out.ends_with('\n') {
                    out.pop();
                }
            }
        }
        Block::Parbreak => {} // paragraph breaks have no visual content to mark
    }
}

/// Render a modified block with per-span diff markup.
fn render_modified(kind: &BlockKind, spans: &[DiffSpan], out: &mut String) {
    match kind {
        BlockKind::Heading { depth } => write_heading_prefix(*depth, out),
        BlockKind::ListItem => out.push_str("- "),
        BlockKind::EnumItem { number } => write_enum_prefix(*number, out),
        BlockKind::TermItem => out.push_str("/ "),
        BlockKind::Paragraph => {}
        BlockKind::Atomic | BlockKind::Parbreak => {}
    }
    render_spans(spans, out);
}

/// Render diff spans with markup for deleted/inserted text.
fn render_spans(spans: &[DiffSpan], out: &mut String) {
    let mut prev_was_diff = false;
    for span in spans {
        if span.text.is_empty() {
            continue;
        }
        match span.tag {
            SpanTag::Equal => {
                // After `#diff-added[...]` or `#diff-deleted[...]`, a `(` or `[`
                // would be parsed as function arguments by Typst. Insert a
                // zero-width space to break the call syntax.
                if prev_was_diff && (span.text.starts_with('(') || span.text.starts_with('[')) {
                    out.push('\u{200B}');
                }
                out.push_str(&span.text);
                prev_was_diff = false;
            }
            SpanTag::Deleted => {
                if is_label_only(&span.text) {
                    // Nothing is emitted, so keep `prev_was_diff` tied to the
                    // last actual output.
                    continue;
                }
                write!(out, "#diff-deleted[{}]", escape_content(&span.text, true)).unwrap();
                prev_was_diff = true;
            }
            SpanTag::Inserted => {
                if is_label_only(&span.text) {
                    out.push_str(&span.text);
                    prev_was_diff = false;
                    continue;
                }
                write!(out, "#diff-added[{}]", escape_content(&span.text, false)).unwrap();
                prev_was_diff = true;
            }
        }
    }
}

/// Write the heading prefix (`= `, `== `, etc.).
fn write_heading_prefix(depth: usize, out: &mut String) {
    for _ in 0..depth {
        out.push('=');
    }
    out.push(' ');
}

/// Write the enum item prefix (`+ ` for auto, `{n}. ` for explicit).
fn write_enum_prefix(number: Option<usize>, out: &mut String) {
    match number {
        Some(n) => write!(out, "{}. ", n).unwrap(),
        None => out.push_str("+ "),
    }
}

/// Escape content so it can safely be placed inside a Typst content block `[...]`.
///
/// - Tracks bracket depth so that balanced `[...]` pairs are left untouched.
/// - Unbalanced `]` is escaped as `\]`.
/// - Backslash escapes already in the source are passed through as-is, so an
///   escaped character is not escaped a second time.
/// - Raw text is copied through untouched, since none of the above is markup
///   inside backticks. An unpaired backtick is escaped, except inside a string
///   literal (`` #text("`") ``), where it is plain text and a string has no
///   `` \` `` escape.
/// - If the content ends with an odd number of backslashes, a trailing space is
///   appended to prevent the closing `]` from being interpreted as `\]`.
/// - When `escape_refs` is true, `@` is escaped as `\@` and `<` is escaped
///   as `\<` to suppress reference resolution and label creation (used for
///   deleted content where the referenced label may no longer exist or would
///   create duplicates). Label literals inside `#ref(<label>, ...)` are left
///   unchanged because they are code arguments rather than content labels.
fn escape_content(s: &str, escape_refs: bool) -> String {
    let mut result = String::with_capacity(s.len());
    let mut depth: i32 = 0;
    let mut chars = s.char_indices();
    let mut skip_to = 0;
    let strings = string_literal_ranges(s);
    let in_string = |i: usize| strings.iter().any(|r| r.contains(&i));
    while let Some((i, ch)) = chars.next() {
        if i < skip_to {
            continue;
        }
        match ch {
            // In a string a backtick is plain text, and there is no `` \` `` escape.
            '`' if in_string(i) => result.push(ch),
            // Raw text is literal all the way to its closing backticks, so
            // nothing inside it needs escaping and escaping it would show the
            // backslashes on the page.
            '`' => match TypstRaw::end(&s[i..]) {
                Some(end) => {
                    result.push_str(&s[i..i + end]);
                    skip_to = i + end;
                }
                // A backtick parted from its partner would open raw text that
                // never closes, so keep it literal.
                None => {
                    result.push('\\');
                    result.push(ch);
                }
            },
            // An escape sequence is already literal; copy it through whole so
            // the escaped character is not treated as markup below.
            '\\' => {
                result.push('\\');
                if let Some((_, escaped)) = chars.next() {
                    result.push(escaped);
                }
            }
            '[' => {
                depth += 1;
                result.push(ch);
            }
            ']' => {
                if depth > 0 {
                    depth -= 1;
                    result.push(ch);
                } else {
                    result.push('\\');
                    result.push(']');
                }
            }
            '@' if escape_refs => {
                result.push('\\');
                result.push('@');
            }
            // Bare deleted labels are escaped so they do not create anchors.
            // In `#ref(<label>, ...)`, though, the label is code and must stay bare.
            '<' if escape_refs && !is_ref_label_arg(s, i) => {
                result.push('\\');
                result.push('<');
            }
            _ => result.push(ch),
        }
    }
    // If the result ends with an odd number of backslashes, the closing `]`
    // added by the caller would be interpreted as `\]` (an escaped bracket).
    // Append a space to break the escape sequence.
    let trailing_backslashes = result.chars().rev().take_while(|&c| c == '\\').count();
    if trailing_backslashes % 2 != 0 {
        result.push(' ');
    }
    result
}

/// Byte ranges of the string literals in `s` (`` #text("`") ``), as Typst
/// parses them. A string with a syntax error, such as one cut off by the end of `s`,
/// is left out.
fn string_literal_ranges(s: &str) -> Vec<std::ops::Range<usize>> {
    fn walk(node: &typst_syntax::LinkedNode, out: &mut Vec<std::ops::Range<usize>>) {
        if node.kind() == typst_syntax::SyntaxKind::Str && !node.erroneous() {
            out.push(node.range());
            return;
        }
        for child in node.children() {
            walk(&child, out);
        }
    }
    let root = typst_syntax::parse(s);
    let mut out = Vec::new();
    walk(&typst_syntax::LinkedNode::new(&root), &mut out);
    out
}

/// True when `label_start` points at the `<` in the first argument to `#ref(...)`.
fn is_ref_label_arg(s: &str, label_start: usize) -> bool {
    // First require a real Typst label literal. Then look left: the first
    // argument is preceded by `(`, and the call before that must be `#ref`.
    TypstLabel::end(&s[label_start..]).is_some()
        && s[..label_start]
            .trim_end()
            .strip_suffix('(')
            .is_some_and(|prefix| prefix.trim_end().ends_with("#ref"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_content_no_special() {
        assert_eq!(escape_content("hello world", false), "hello world");
    }

    #[test]
    fn test_escape_content_balanced_brackets() {
        assert_eq!(escape_content("a [b] c", false), "a [b] c");
    }

    #[test]
    fn test_escape_content_unbalanced_bracket() {
        assert_eq!(escape_content("a ] b", false), "a \\] b");
    }

    #[test]
    fn test_escape_content_unpaired_backtick_in_markup_is_escaped() {
        assert_eq!(escape_content("a ` b", false), "a \\` b");
    }

    #[test]
    fn test_escape_content_backtick_in_code_string_is_kept() {
        // A string has no `` \` `` escape, so Typst would print the backslash.
        let s = "Use #text(\"`\") here.";
        assert_eq!(escape_content(s, false), s);
        // Nor may it pair with a backtick outside the string.
        let s = "#text(\"`\") and `x`";
        assert_eq!(escape_content(s, false), s);
    }

    #[test]
    fn test_escape_content_preserves_existing_escapes() {
        // `\]` is already literal; escaping the backslash would hand the `]`
        // back to Typst and close the caller's content block early.
        assert_eq!(escape_content("a \\] b", false), "a \\] b");
        assert_eq!(escape_content("\\[x", false), "\\[x");
    }

    #[test]
    fn test_escape_content_trailing_backslash() {
        assert_eq!(escape_content("text\\", false), "text\\ ");
    }

    #[test]
    fn test_escape_content_trailing_double_backslash() {
        assert_eq!(escape_content("text\\\\", false), "text\\\\");
    }

    #[test]
    fn test_escape_content_refs_not_escaped_by_default() {
        assert_eq!(escape_content("see @ref here", false), "see @ref here");
    }

    #[test]
    fn test_escape_content_refs_escaped_when_requested() {
        assert_eq!(escape_content("see @ref here", true), "see \\@ref here");
    }

    #[test]
    fn test_escape_content_labels_escaped_when_requested() {
        assert_eq!(escape_content("text <my-label>", true), "text \\<my-label>");
    }

    #[test]
    fn test_escape_content_ref_call_label_not_escaped_when_requested() {
        assert_eq!(
            escape_content("compare #ref(<tbl-cobalt-notes>, supplement: [])", true),
            "compare #ref(<tbl-cobalt-notes>, supplement: [])"
        );
    }

    #[test]
    fn test_is_label_only() {
        assert!(is_label_only("<my-label>"));
        assert!(is_label_only("  <my-label>  "));
        assert!(!is_label_only("text <label>"));
        assert!(!is_label_only("<a> <b>"));
        assert!(!is_label_only("no label"));
    }

    #[test]
    fn test_render_preamble() {
        let output = render(&[]);
        assert!(output.contains("#let diff-added"));
        assert!(output.contains("#let diff-deleted"));
    }

    #[test]
    fn test_render_unchanged() {
        let results = vec![DiffResult::Unchanged(Block::Paragraph {
            source_text: "Hello".into(),
        })];
        let output = render(&results);
        assert!(output.contains("\nHello\n"));
        let body = output.split("\n\n").last().unwrap();
        assert!(!body.contains("#diff-added["));
        assert!(!body.contains("#diff-deleted["));
    }

    #[test]
    fn test_render_added_paragraph() {
        let results = vec![DiffResult::Added(Block::Paragraph {
            source_text: "New text".into(),
        })];
        let output = render(&results);
        assert!(output.contains("#diff-added[New text]"));
    }

    #[test]
    fn test_render_deleted_paragraph_escapes_refs() {
        let results = vec![DiffResult::Deleted(Block::Paragraph {
            source_text: "see @old-ref here".into(),
        })];
        let output = render(&results);
        assert!(output.contains("#diff-deleted[see \\@old-ref here]"));
    }

    #[test]
    fn test_render_label_only_paragraph_not_wrapped() {
        let results = vec![DiffResult::Added(Block::Paragraph {
            source_text: "<my-label>".into(),
        })];
        let output = render(&results);
        assert!(output.contains("<my-label>"));
        assert!(!output.contains("#diff-added[<my-label>]"));
    }

    #[test]
    fn test_render_modified() {
        let results = vec![DiffResult::Modified {
            kind: BlockKind::Paragraph,
            spans: vec![
                DiffSpan {
                    tag: SpanTag::Equal,
                    text: "Hello ".into(),
                },
                DiffSpan {
                    tag: SpanTag::Deleted,
                    text: "world".into(),
                },
                DiffSpan {
                    tag: SpanTag::Inserted,
                    text: "there".into(),
                },
            ],
        }];
        let output = render(&results);
        assert!(output.contains("Hello #diff-deleted[world]#diff-added[there]"));
    }

    #[test]
    fn test_render_modified_label_bare() {
        let results = vec![DiffResult::Modified {
            kind: BlockKind::Paragraph,
            spans: vec![
                DiffSpan {
                    tag: SpanTag::Deleted,
                    text: "<old-label>".into(),
                },
                DiffSpan {
                    tag: SpanTag::Inserted,
                    text: "<new-label>".into(),
                },
            ],
        }];
        let output = render(&results);
        assert!(output.contains("<new-label>"));
        assert!(!output.contains("#diff-added[<new-label>]"));
        assert!(!output.contains("#diff-deleted[\\<old-label>]"));
    }

    #[test]
    fn test_render_skipped_deleted_label_keeps_diff_call_guard() {
        let results = vec![DiffResult::Modified {
            kind: BlockKind::Paragraph,
            spans: vec![
                DiffSpan {
                    tag: SpanTag::Deleted,
                    text: "old".into(),
                },
                DiffSpan {
                    tag: SpanTag::Deleted,
                    text: "<old-label>".into(),
                },
                DiffSpan {
                    tag: SpanTag::Equal,
                    text: "(next)".into(),
                },
            ],
        }];
        let output = render(&results);
        assert!(output.contains("#diff-deleted[old]\u{200B}(next)"));
    }
}
