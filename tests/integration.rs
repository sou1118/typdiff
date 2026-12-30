use typdiff::diff::diff;
use typdiff::parse::parse;
use typdiff::render::{render, render_body};

/// True when the rendered output is syntactically valid Typst.
fn parses(rendered: &str) -> bool {
    !typst_syntax::parse(rendered).erroneous()
}

fn run_diff(old: &str, new: &str) -> String {
    let old_blocks: Vec<_> = parse(old)
        .into_iter()
        .filter(|b| !matches!(b, typdiff::Block::Parbreak))
        .collect();
    let new_blocks: Vec<_> = parse(new)
        .into_iter()
        .filter(|b| !matches!(b, typdiff::Block::Parbreak))
        .collect();
    let results = diff(&old_blocks, &new_blocks);
    render(&results)
}

#[test]
fn test_identical_documents() {
    let src = "= Title\n\nHello world.\n";
    let output = run_diff(src, src);
    assert!(output.contains("= Title"));
    assert!(output.contains("Hello world."));
    // The preamble defines diff-added/diff-deleted, but the body should not use them.
    assert!(!output.contains("#diff-added["));
    assert!(!output.contains("#diff-deleted["));
}

#[test]
fn test_heading_change() {
    let old = "= Introduction\n\nSome text.\n";
    let new = "= Background\n\nSome text.\n";
    let output = run_diff(old, new);
    assert!(output.contains("diff-deleted"));
    assert!(output.contains("diff-added"));
    assert!(output.contains("Some text."));
}

#[test]
fn test_paragraph_word_change() {
    let old = "= Title\n\nThis is the old text.\n";
    let new = "= Title\n\nThis is the new text.\n";
    let output = run_diff(old, new);
    // Title should be unchanged.
    assert!(output.contains("= Title"));
    // "old" should be deleted, "new" should be added.
    assert!(output.contains("#diff-deleted[old]"));
    assert!(output.contains("#diff-added[new]"));
}

#[test]
fn test_added_paragraph() {
    let old = "= Title\n";
    let new = "= Title\n\nNew paragraph here.\n";
    let output = run_diff(old, new);
    assert!(output.contains("diff-added"));
}

#[test]
fn test_deleted_paragraph() {
    let old = "= Title\n\nOld paragraph here.\n";
    let new = "= Title\n";
    let output = run_diff(old, new);
    assert!(output.contains("diff-deleted"));
}

#[test]
fn test_list_items() {
    let old = "- Apple\n- Banana\n";
    let new = "- Apple\n- Cherry\n";
    let output = run_diff(old, new);
    assert!(output.contains("Apple"));
    // Banana should be marked as deleted or modified, Cherry as added.
    assert!(output.contains("diff-deleted") || output.contains("diff-added"));
}

#[test]
fn test_added_term_item() {
    let output = run_diff("", "/ term: note: details\n");
    assert!(parses(&output), "{output}");
    assert!(output.contains("/ #diff-added[term]: #diff-added[note: details]"));
}

#[test]
fn test_deleted_term_item() {
    let output = run_diff("/ term: see @source\n", "");
    assert!(parses(&output), "{output}");
    assert!(output.contains(r"/ #diff-deleted[term]: #diff-deleted[see \@source]"));
}

#[test]
fn test_empty_to_content() {
    let old = "";
    let new = "= New Document\n\nContent here.\n";
    let output = run_diff(old, new);
    assert!(output.contains("diff-added"));
}

#[test]
fn test_content_to_empty() {
    let old = "= Old Document\n\nContent here.\n";
    let new = "";
    let output = run_diff(old, new);
    assert!(output.contains("diff-deleted"));
}

#[test]
fn test_output_contains_preamble() {
    let output = run_diff("Hello\n", "World\n");
    assert!(output.contains("#let diff-added(body)"));
    assert!(output.contains("#let diff-deleted(body)"));
    assert!(output.contains("underline"));
    assert!(output.contains("strike"));
}

#[test]
fn test_multiline_paragraph_change() {
    let old = "First line and second part.\n";
    let new = "First line and third part.\n";
    let output = run_diff(old, new);
    assert!(output.contains("#diff-deleted[second]"));
    assert!(output.contains("#diff-added[third]"));
}

#[test]
fn test_inline_footnote_ref_to_funccall() {
    // When @ref changes to #footnote[...] in a long paragraph, it should produce
    // Modified with word-level diff. The paragraph must be long enough for
    // the similarity ratio to exceed 0.5.
    let old = "This is a fairly long paragraph that discusses various topics in some detail. The key finding was reported by Smith et al. in their landmark study @smith_2024. Further research is needed to confirm these results across different settings and conditions.\n\nAnother paragraph.\n";
    let new = "This is a fairly long paragraph that discusses various topics in some detail. The key finding was reported by Smith et al. in their landmark study #footnote[https://example.com/papers/smith2024.pdf accessed: 2025/01/15]. Further research is needed to confirm these results across different settings and conditions.\n\nAnother paragraph.\n";
    let output = run_diff(old, new);
    // The surrounding text should be inline with diff spans (Modified), not whole-block Delete+Add
    assert!(
        output.contains("study #diff-deleted["),
        "surrounding text should be inline with diff spans: {output}"
    );
}

#[test]
fn test_inline_equation_is_deleted_whole() {
    // Issue #25: the spaces inside the equation used to align with spaces in
    // the new sentence, leaving `$t` and `"hour"$` in separate deletion blocks.
    let old = "The half-life is $t = 12.4 \"hour\"$ for this isotope, which is short.\n";
    let new = "The half-life for this isotope is quite short, as we discuss below.\n";
    let output = run_diff(old, new);
    assert!(
        output.contains("#diff-deleted[is $t = 12.4 \"hour\"$ ]"),
        "equation should be deleted as one unit: {output}"
    );
    assert!(parses(&output), "output must compile: {output}");
}

#[test]
fn test_emphasis_deleted_and_replaced_whole() {
    // Issue #60: the delimiters used to land in different `#diff-*[...]` blocks.
    let output = run_diff("A _quick brown_ fox.\n", "A slow red fox.\n");
    assert!(
        output.contains("A #diff-deleted[_quick brown_]#diff-added[slow red] fox."),
        "emphasis should be deleted as one unit: {output}"
    );
    assert!(parses(&output), "output must compile: {output}");
}

#[test]
fn test_emphasis_added_whole() {
    let output = run_diff("A quick brown fox.\n", "A _slow red_ fox.\n");
    assert!(
        output.contains("A #diff-deleted[quick brown]#diff-added[_slow red_] fox."),
        "emphasis should be added as one unit: {output}"
    );
    assert!(parses(&output), "output must compile: {output}");
}

#[test]
fn test_strong_moved_is_replaced_whole() {
    let output = run_diff("A *quick brown* fox.\n", "A quick *brown* fox.\n");
    assert!(
        output.contains("#diff-deleted[*quick brown*]"),
        "strong should be deleted as one unit: {output}"
    );
    assert!(
        output.contains("#diff-added[quick *brown*]"),
        "new text should be added as one unit: {output}"
    );
    assert!(parses(&output), "output must compile: {output}");
}

#[test]
fn test_strong_sentence_removed() {
    let old =
        "*Computation by iteratively reweighted least squares.* The MLE has no closed form.\n";
    let new = "The equations in the score have no closed form.\n";
    let output = run_diff(old, new);
    assert!(
        output.contains("#diff-deleted[*Computation by iteratively reweighted least squares.*"),
        "strong should be deleted as one unit: {output}"
    );
    assert!(parses(&output), "output must compile: {output}");
}

#[test]
fn test_emphasis_reworded_to_plain_text() {
    let old = "Use the _adapted Ribeiro algorithm_ here.\n";
    let new = "Use the adaptation of the SQV algorithm here.\n";
    let output = run_diff(old, new);
    assert!(
        output.contains("#diff-deleted[_adapted Ribeiro algorithm_]"),
        "emphasis should be deleted as one unit: {output}"
    );
    assert!(parses(&output), "output must compile: {output}");
}

#[test]
fn test_kept_emphasis_is_diffed_inside() {
    let output = run_diff("A _quick brown_ fox.\n", "A _slow brown_ fox.\n");
    assert!(
        output.contains("A _#diff-deleted[quick]#diff-added[slow] brown_ fox."),
        "delimiters should stay outside the marks: {output}"
    );
    assert!(parses(&output), "output must compile: {output}");
}

#[test]
fn test_kept_emphasis_with_equation_and_reference() {
    let old = "See _the $x$ value in @fig_1 here_ now.\n";
    let new = "See _the $y$ value in @fig_1 here_ now.\n";
    let output = run_diff(old, new);
    assert!(
        output.contains("_the #diff-deleted[$x$]#diff-added[$y$] value in @fig_1 here_"),
        "equation change inside emphasis: {output}"
    );
    assert!(parses(&output), "output must compile: {output}");

    let output = run_diff(old, "See the $x$ value now.\n");
    assert!(parses(&output), "output must compile: {output}");
}

#[test]
fn test_markup_reference_paragraph() {
    let old = std::fs::read_to_string("tests/fixtures/markup-ref-start-old.typ").unwrap();
    let new = std::fs::read_to_string("tests/fixtures/markup-ref-start-new.typ").unwrap();
    let output = run_diff(&old, &new);

    // the diff should remain a single paragraph with no blank line inserted.
    assert!(
        !output.contains("#[@foo]\n\n"),
        "unexpected blank line: {output}"
    );
    assert!(output.contains("#[@foo]のような"));
}

#[test]
fn test_renamed_label_is_not_diffed_inside_label_syntax() {
    let old = "= Sample\n\n<sample-widget-anchor>\n\nBody.\n";
    let new = "= Sample\n\n<sample-widget_anchor>\n\nBody.\n";
    let output = run_diff(old, new);

    assert!(output.contains("<sample-widget_anchor>"));
    assert!(!output.contains("<#diff-added"));
    assert!(!output.contains("#diff-added[_]"));
    assert!(!output.contains("#diff-deleted[-]"));
}

#[test]
fn test_unchanged_label_stays_outside_added_paragraph() {
    let old = r#"#set heading(numbering: "1.")

See #ref(<sample-anchor>, supplement: [Section]).

= Sample

<sample-anchor>
Alpha beta gamma delta epsilon zeta eta theta.
"#;
    let new = r#"#set heading(numbering: "1.")

See #ref(<sample-anchor>, supplement: [Section]).

= Sample

<sample-anchor>
Inserted paragraph before old text.

Alpha beta gamma delta changed epsilon zeta eta theta.
"#;
    let output = run_diff(old, new);

    assert!(output.contains("<sample-anchor>"));
    assert!(output.contains("#diff-added[Inserted paragraph before old text.]"));
    assert!(output.contains("Alpha beta gamma delta #diff-added[changed ]epsilon"));
    assert!(!output.contains("#diff-added[<sample-anchor>"));
    assert!(!output.contains("#diff-deleted[\\<sample-anchor>"));
}

#[test]
fn test_replaced_footnote_ref_label_is_not_escaped_on_deleted_side() {
    let old = r#"The bridge inspection memo kept its summary sentence for editors#footnote[
Earlier notes pointed reviewers to #ref(<sec-bridge-ledger>, supplement: [])
while the field log was being reconciled.
]. The closing sentence stays fixed so the paragraph can align.
"#;
    let new = r#"The bridge inspection memo kept its summary sentence for editors#footnote[
Current notes point reviewers to #ref(<sec-bridge-ledger>, supplement: [])
after the field log was reconciled.
]. The closing sentence stays fixed so the paragraph can align.
"#;
    let output = run_diff(old, new);

    assert!(output.contains("#diff-deleted[#footnote["));
    assert!(output.contains("#ref(<sec-bridge-ledger>, supplement: [])"));
    assert!(!output.contains("#ref(\\<sec-bridge-ledger>"));
}

#[test]
fn test_existing_escaped_bracket_is_not_double_escaped() {
    // `\]` is already literal. Escaping the backslash would hand the `]`
    // back to Typst and close the `#diff-added[...]` block early.
    let output = run_diff("Foo bar here.\n", "Foo \\] bar here.\n");
    assert!(output.contains("#diff-added[\\] ]"), "{output}");
    assert!(!output.contains("\\\\]"), "{output}");
}

#[test]
fn test_existing_escaped_at_is_not_double_escaped_on_deleted_side() {
    // The deleted side escapes `@`, so an existing `\@` must not become `\\@`,
    // which would turn it back into a reference.
    let output = run_diff("A \\@b c d.\n", "A x c d.\n");
    assert!(output.contains("#diff-deleted[\\@b]"), "{output}");
    assert!(!output.contains("\\\\@"), "{output}");
}

#[test]
fn test_render_body_omits_preamble() {
    let old_blocks = parse("Old text.\n");
    let new_blocks = parse("New text.\n");
    let output = render_body(&diff(&old_blocks, &new_blocks));

    // The caller imports its own definitions, which a preamble would shadow.
    assert!(!output.contains("#let diff-added"));
    assert!(!output.contains("#let diff-deleted"));
    assert!(output.contains("#diff-added[New]"));
}

#[test]
fn test_indented_line_comment_does_not_split_paragraph() {
    let old = "First sentence.\n  // indented comment\nSecond sentence.\n";
    let new = "First sentence.\n  // indented comment\nSecond sentence changed.\n";
    let output = run_diff(old, new);

    assert!(output.contains("First sentence.\nSecond sentence"));
    // A whitespace-only line would be treated as a paragraph break by Typst.
    assert!(!output.contains("\n  \n"));
}

/// The rule that keeps deleted equations out of the numbering. It must be a
/// show-set rule: a plain set rule loses to a show-set rule in the document.
const UNNUMBERED: &str = "#let diff-deleted(body) = {
  show math.equation: set math.equation(numbering: none)
";

#[test]
fn test_deleted_equation_takes_no_number() {
    let rule = "#show math.equation: set math.equation(numbering: \"(1)\")";
    let old = format!("{rule}\n\n$ y $\n\n$ z $ <eq-z>\n\nSee @eq-z.\n");
    let new = format!("{rule}\n\n$ z $ <eq-z>\n\nSee @eq-z.\n");
    let output = run_diff(&old, &new);

    // Numbered, the deleted equation would push `@eq-z` from (1) to (2).
    assert!(output.contains(UNNUMBERED));
    assert!(output.contains("#diff-deleted[$ y $]"));
}

#[test]
fn test_deleted_equation_in_list_item_takes_no_number() {
    let old = "- item one\n  $ y $\n- item two\n";
    let new = "- item two\n";
    let output = run_diff(old, new);

    assert!(output.contains(UNNUMBERED));
    let item = output.find("- #diff-deleted[item one").unwrap();
    assert!(output[item..].contains("$ y $"));
}

#[test]
fn test_deleted_equation_survives_shadowed_math() {
    let old = "#let math = \"mathematics\"\n\n$ x $\n\n$ y $\n";
    let new = "#let math = \"mathematics\"\n\n$ y $\n";
    let output = run_diff(old, new);

    // After `#let math`, any generated `math.equation` would read the string.
    let shadow = output.find("#let math = \"mathematics\"").unwrap();
    assert!(output[..shadow].contains(UNNUMBERED));
    assert!(!output[shadow..].contains("math.equation"));
}

#[test]
fn test_deleted_equation_stays_after_preceding_paragraph() {
    let old = "The model is defined below.\n\n$ x = 1 $\n";
    let new = "The model is defined here.\n";
    let output = run_diff(old, new);

    let paragraph = output.find("#diff-added[here]").unwrap();
    let equation = output.find("$ x = 1 $").unwrap();
    assert!(
        paragraph < equation,
        "deleted equation moved above the paragraph before it: {output}"
    );
}

/// Assert that `first` comes before the last occurrence of `second`.
fn assert_order(output: &str, first: &str, second: &str) {
    let first_at = output.find(first).unwrap();
    let second_at = output.rfind(second).unwrap();
    assert!(
        first_at < second_at,
        "expected {first:?} before {second:?}: {output}"
    );
}

#[test]
fn test_label_stays_attached_to_edited_heading() {
    for code in [
        "<intro>",
        "#label(\"intro\")",
        "#(label(\"intro\"))",
        "#intro-label",
    ] {
        // The label is new, then unchanged.
        for old_code in ["", code] {
            let old = format!("= Introduction\n\nRemoved text.\n\n{old_code}\n");
            let new = format!("= Introduction revised\n{code}\n");
            let output = run_diff(&old, &new);
            assert_order(&output, "#diff-deleted[Removed text.]", "= Introduction");
        }
    }
}

#[test]
fn test_deleted_block_stays_before_unchanged_code() {
    for code in ["#xs.pop()", "#(xs = ())", "#let xs = ()", "#{ xs = () }"] {
        let start = "#let xs = (1,)\n\n";
        let old = format!("{start}Value: #xs.at(0)\n\n{code}\n");
        let new = format!("{start}{code}\n");
        let output = run_diff(&old, &new);
        assert_order(&output, "#diff-deleted[Value: #xs.at(0)]", code);
    }
}

#[test]
fn test_deleted_block_stays_before_code_in_edited_region() {
    let deleted = "#diff-deleted[Value: #xs.at(0)]";
    let start = "#let xs = (1,)\n\n";
    let old = format!("{start}Intro text here.\n\nValue: #xs.at(0)\n");

    // The code is a block of its own.
    for code in ["#xs.pop()", "#(xs = ())", "#let xs = ()"] {
        let new = format!("{start}{code}\n\nIntro text here now.\n");
        assert_order(&run_diff(&old, &new), deleted, code);
    }

    // The code is inside the edited paragraph, in the new or the old text.
    let new = format!("{start}Intro text here. #xs.pop()\n");
    assert_order(&run_diff(&old, &new), deleted, "#xs.pop()");

    let old = format!("{start}Intro text here. #xs.pop()\n\nRemoved words.\n");
    let new = format!("{start}Intro text here.\n");
    let output = run_diff(&old, &new);
    assert_order(&output, "#diff-deleted[Removed words.]", "#xs.pop()");
}

#[test]
fn test_label_after_changed_equation_stays_on_equation() {
    let old = "#set math.equation(numbering: \"(1)\")\n\n$ x = 1 $ <eq-main>\n\nSee @eq-main.\n";
    let new = "#set math.equation(numbering: \"(1)\")\n\n$ x = 2 $ <eq-main>\n\nSee @eq-main.\n";
    let output = run_diff(old, new);

    // Outside the wrapper the label would attach to the styled wrapper, and
    // `@eq-main` would fail with "cannot reference styled".
    assert!(output.contains("#diff-added[$ x = 2 $ <eq-main>]"));
    assert!(!output.contains("\n<eq-main>\n"));
}
