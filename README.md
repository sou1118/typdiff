# typdiff

A diff tool for [Typst](https://typst.app/) documents, similar to [latexdiff](https://github.com/ftilmann/latexdiff) for LaTeX.

`typdiff` compares two Typst source files and generates a new Typst document that visually highlights the differences — <ins>added text</ins> in blue with underline and <del>deleted text</del> in red with strikethrough.

## Example

Given an old document:

```typst
= Introduction

This is the old text.

- First item
- Second item

== Details

The quick brown fox jumps over the lazy dog.
```

And a new document:

```typst
= Background

This is the new text.

- First item
- Third item
- Fourth item

== Details

The quick red fox leaps over the lazy cat.
```

Running `typdiff old.typ new.typ` produces:

```typst
#([= []].func())(depth: 1, numbering: none)[#diff-deleted[Introduction]]

= #diff-added[Background]

This is the #diff-deleted[old]#diff-added[new] text.

- First item

- #diff-deleted[Second]#diff-added[Third] item

- #diff-added[Fourth item]

== Details

The quick #diff-deleted[brown]#diff-added[red] fox #diff-deleted[jumps]#diff-added[leaps] over the lazy #diff-deleted[dog]#diff-added[cat].
```

Compile the output with `typst compile` to get a PDF with visual diff markup.

## Installation

### With mise (recommended)

[mise](https://mise.jdx.dev/) 2026.9.2 or later installs the appropriate prebuilt binary for your platform from the release's signed [packslip](https://packslip.dev/) manifest, verifying the signature and the archive's digest before unpacking it.

```sh
mise use -g packslip:github.com/sou1118/typdiff
```

Releases before v0.1.4 have no packslip manifest. To install one of them, or with an older mise, use the GitHub backend, which verifies GitHub Artifact Attestations when available:

```sh
mise use -g github:sou1118/typdiff
```

### From crates.io

```sh
cargo install typdiff
```

### From source (latest development version)

```sh
cargo install --git https://github.com/sou1118/typdiff
```

## Usage

```
typdiff <OLD> <NEW> [-o <OUTPUT>] [--no-preamble]
```

| Argument | Description |
|---|---|
| `<OLD>` | Path to the old Typst file |
| `<NEW>` | Path to the new Typst file |
| `-o, --output <OUTPUT>` | Output file path (defaults to stdout) |
| `--no-preamble` | Omit the definitions of `diff-added` and `diff-deleted`, so the output can import its own |

### Examples

```sh
# Print diff to stdout
typdiff old.typ new.typ

# Save diff to a file
typdiff old.typ new.typ -o diff.typ

# Generate a PDF
typdiff old.typ new.typ -o diff.typ && typst compile diff.typ
```

## Features

- **Block-level diffing** — Detects structural changes in headings, paragraphs, list items, enum items, and term list items
- **Word-level diffing** — Shows fine-grained changes within modified blocks
- **CJK support** — Character-level granularity for Chinese, Japanese, and Korean text
- **Atomic blocks** — Raw blocks, equations, and function calls are treated as indivisible units
- **Safe output** — Escapes references, labels, and special syntax in deleted content to prevent compilation errors

## How it works

1. **Parse** — Both Typst files are parsed into block-level elements (headings, paragraphs, list items, etc.) using `typst-syntax`
2. **Diff** — Blocks are compared using the Patience diff algorithm, with similarity-based matching for modified regions
3. **Render** — The diff result is rendered back to Typst source with `#diff-added[...]` and `#diff-deleted[...]` markup

## License

Apache-2.0
