# terrane-docs-converter
Converter for the Terrane documentation IR to readable formats, built on SOLID principles.

The converter loads the format-1 YAML IR described by `manual/spec.md`, projects it into a small semantic model, validates that model, and sends it through interchangeable renderers and sinks.

## Outputs

- `markdown`: one Markdown publication
- `html`: structured HTML with stable record, section, and block IDs
- `json`: the normalized semantic document
- `pdf`: a complete book or one selected chapter

HTML is rendered from the semantic model rather than by round-tripping the whole publication through Markdown. Authored Markdown fields are converted as individual fragments, while IR identity, hierarchy, block kinds, example languages, and cross-reference links remain available to the HTML renderer.

## Usage

```text
terrane run . -- <markdown|html|json|pdf> <manual-root> <output> [record-id]
```

For example:

```text
terrane run . -- html ../../manual/reference reference.html
terrane run . -- pdf ../../manual/tutorial-book first-taste.pdf book.first-taste
```

The optional record ID limits conversion to one topic or chapter. PDF output intentionally accepts only publications whose manifest declares `kind: book`.

Conversion failures are written to stderr and exit with status 1; successful conversions leave stdout empty and write the requested file atomically.

## Development

Use a current Terrane compiler, then run:

```text
terrane test .
terrane build .
```

The Tokio pin must support the stable runtime-ID API used by Terrane's test runtime; the converter currently pins 1.53.0. Keep `terrane-dependencies.lock` in sync through normal Terrane builds rather than editing generated dependency state.

The YAML loader consumes concrete document kinds: text entries in notes, evidence, and see-also lists have kind `string`, not `scalar`. Non-string entries in those lists are ignored.

## Design

The application boundary is deliberately small:

- `documentation-source` loads and projects an IR publication.
- `document-validator` checks semantic publication invariants.
- `document-renderer` produces textual output.
- `pdf-backend` produces book PDFs.
- `output-sink` owns textual delivery.
- `example-highlighter` leaves syntax highlighting replaceable without coupling it to document loading.

Reusable bounded UTF-8 I/O and named-slot template classes live beside the semantic model. Markdown GFM options, fragment rendering, typed rendering failures, PDF construction from HTML, and PDF byte serialization use their projected dependencies directly; document structure and output policy remain Terrane code.
