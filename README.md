# terrane-docs-converter
Converter for the Terrane documentation IR to readable formats, built on SOLID principles.

The converter loads the format-1 YAML IR described by `manual/spec.md`, projects it into a small semantic model, validates that model, and sends it through interchangeable renderers and sinks.

`kind: security-contract` records keep machine-readable facts in a typed `security` mapping: audiences, invariant, threats, assumptions, limitations, developer guidance, review considerations, and implementation/evidence files. The converter derives stable `security-*` sections, warning notices, and an accessible file table, while retaining the original mapping in JSON. Authored explanatory blocks and sections follow the generated security content. Prose uses the normal Markdown safety and reference policy; file paths/details are literal metadata, not publication assets or Markdown. A security-sensitive label is not an audit or certification. This supports externally owned records such as Terrane's `docs/security/` without automatically importing them into a publication.

## Outputs

- `markdown`: one Markdown publication
- `html`: structured HTML with stable record, section, and block IDs
- `json`: the normalized semantic document, original manifest, raw record/block IR, and imported registry
- `pdf`: a complete book or one selected chapter

HTML is rendered from the semantic model rather than by round-tripping the whole publication through Markdown. Authored Markdown fields are converted as individual fragments, while IR identity, hierarchy, block kinds, example languages, and cross-reference links remain available to the HTML renderer.

PDF uses that same HTML directly through `streaky/chromium`: YAML IR → semantic model → HTML DOM → PDF. It never serializes the publication to Markdown. HTML and PDF highlight every generated preformatted code block with Pygments and share the embedded syntax-highlighting stylesheet; inline code is unchanged. Markdown and JSON do not use Pygments and work independently of its runtime. Unknown language names are rendered as plain text.

The Pygments package's private Python environment must be provisioned before using HTML or PDF:

```text
python3 ../../packages/pygments/tools/setup.py
```

Run this from the converter root. The default runtime is `../../packages/pygments/.trn/venv`, also resolved from the current working directory. Use `--pygments-venv PATH` to select a separately provisioned environment (for example, in a deployment). The standalone converter binary needs that runtime for HTML/PDF highlighting, but does not need the converter's template directory.

PDF uses the Chromium backend and print policy; the browser waits for embedded images/fonts and returns PDF bytes. Hidden responses stay hidden, and the HTML's print styles wrap long preformatted lines.

PDF generation requires an installed Chromium/Chrome executable. It is detected on the normal search path; set `CHROME=/absolute/path/to/chrome` when necessary. The converter does not download a browser, disable its sandbox, or fall back to a Markdown-based renderer. HTML, Markdown and JSON commands do not launch Chromium. The browser uses a temporary private profile; on Unix, keep `TMPDIR` short enough for Chromium's Unix-domain sockets (the normal `/tmp` default works).
HTML/PDF highlight failures occur before output publication: conversion reports the error on stderr, exits with status 1, and leaves an existing destination untouched. Successful conversions leave stdout empty and write the requested file atomically.

Markdown diagrams are emitted as PNG files in a sibling `docs-converter-assets/diagrams/` directory, linked with relative URLs and named by full SHA-256 content digest. All diagrams render before any sidecar or main-output write; render failures leave existing outputs untouched. Sidecars publish atomically before the Markdown file, so a later write failure may leave already-published sidecars.

## Usage

```text
terrane run . -- <markdown|html|json|pdf> <manual-root> <output> [record-id] [--publication id=root]... [--pygments-venv PATH]
```

For example:

```text
terrane run . -- html ../../manual/reference reference.html
terrane run . -- pdf ../../manual/tutorial-book first-taste.pdf book.first-taste
```

The optional record ID limits conversion to one topic or chapter. PDF output intentionally accepts only publications whose manifest declares `kind: book`.

Imports resolve by publication ID in sibling directories by default. Repeat `--publication id=root` to override source locations; override paths are relative to the working directory. Imported pages remain in the reference registry, not the rendered publication. Cross-publication links use `<publication-id>.html#<anchor>`, so deploy complete HTML publications under those names. A selected-page output links omitted pages to the complete publication.

## Development

Use a current Terrane compiler with grouped imports, call layout, and structured
assignment blocks, then run:

```text
terrane test . --tier unit
terrane build .
```

The end-to-end highlighting regression exercises generated HTML and requires the provisioned Pygments environment. The PDF regression checks real generated PDF text, including code/prose transitions, literal backticks, and response visibility; it also requires Chromium/Chrome and Poppler's `pdftotext` and skips without an explicit browser argument or an available extractor. It drives the application artifact rather than importing the browser library. Supply the browser path first and the absolute Pygments venv path second:

```text
terrane test . --tier end-to-end --argument /absolute/path/to/chrome --argument /absolute/path/to/pygments-venv --timeout 60s
```

The Tokio pin must support the stable runtime-ID API used by Terrane's test runtime; the converter currently pins 1.53.0. Keep `terrane-dependencies.lock` in sync through normal Terrane builds rather than editing generated dependency state.

### Rendering templates

HTML and Markdown layouts live in `templates/`. The `streaky/template` dependency points to `../../packages/template`; its exported consumer compiles `document.html`, `document.md`, and their includes during normal builds. Rebuild after editing templates. No manual generator step, runtime template search path, or deployed template directory is needed.

The template package's build-time tool currently requires its compiler-checkout helper dependencies, so keep that checkout layout for source builds. The resulting converter executable does not require the checkout.

Each renderer owns a compiled engine and supplies an independent publication context on every render. HTML templates autoescape titles, IDs, example source, responses, and link targets. Markdown fragments already converted by the Markdown dependency and package-generated highlighting CSS use `safe`. A final generated-code pass decodes the escaped code text exactly once and replaces complete preformatted code nodes with Pygments' safe HTML; inline code and surrounding prose remain unchanged. This includes example files, visible responses, grammar, signatures, and Markdown fences in legacy pages or exercises. Markdown templates preserve their input text without HTML escaping.

Ordinary string composition uses Terrane's string `+` syntax. JSON retains the document encoder for string escaping and is not rendered through templates.

## IR handling and validation

The loader validates the manifest and record/block shapes before projection. Unknown fields and block kinds fail rather than disappearing. Supported formats include Markdown prose, typed tables, rules, grammar, single- and multi-file examples, admonitions, terms, entity indexes, images, diagrams, exercises, and explicit print page breaks.

- Tables preserve authored column order, typed text/Markdown/code/code-list cells, and accessible hidden headers.
- Examples retain structured or scalar source text, project file order, entry paths, annotation line ranges, and response metadata. `shown` responses are visible, `on-run` responses get an HTML disclosure or a linear Markdown fallback, and `hidden` responses remain only in machine-readable IR. Fences grow to accommodate backticks in source.
- Diagrams use the semantic streaky/diagrams version-1 IR, either inline or in a publication-relative YAML file, with a required style and nonempty plain-text alternative. HTML/PDF embed isolated SVG; Markdown links deterministic PNG sidecars in `docs-converter-assets/diagrams/`.
- Manual references resolve pages, globally named rules/terms, and page-local sections, blocks, and annotations. Literal references inside code spans and fences are not resolved. HTML and Markdown receive stable page-qualified local anchors.
- API records can link directly to a callable signature with `[[page-id#signature-local-id]]`, where `local-id` is the signature's stable `id`. Entity indexes can select namespace-level records by `surface.namespace` or type members by `surface.owner`; their links are generated from the publication registry.
- Book navigation owns chapter/appendix numbers, groups, and ordered contents. YAML record titles cannot be overridden by navigation. Planned slots reserve identities and numbering without appearing in output, links, or previous/next navigation. Unlisted planned/removed records are excluded from the current publication.
- Every book chapter starts on a fresh printed page, including unnumbered introductory and appendix chapters. Screen HTML remains continuous. A `type: page-break` block (optional page-local `id`, no other fields) forces the following content onto the next printed page. HTML uses a hidden screen marker with print-only `break-after: page`; generated Markdown preserves an empty styled HTML marker, and JSON preserves the IR block. Markdown consumers must retain HTML/styles to honor pagination. An explicit boundary adjacent to a chapter start does not add a blank page.
- Explicit `.md` book sources use manifest identity and H2 contents, validate their H1/title and H2 order, and preserve CommonMark bodies, tables, fences, and local images without duplicating headings or section bodies. Missing YAML never falls back to a same-named Markdown file.
- YAML is bounded, rejects duplicate keys, and disallows tags, anchors, and aliases. Record, source, project-file, and asset paths are checked; source and image reads use directory-anchored no-follow access. Raw HTML and unsafe prose URLs fail. Images are embedded from local files; canonical image assets live below `assets/`, while transitional Markdown images resolve relative to the source file. Supported media are SVG, PNG, JPEG, GIF, and WebP. SVG uses a conservative element/attribute policy and forbids active or external content.
- Record discovery walks `records/` without accepting symlinks and sorts the resulting YAML paths. A missing `records/` directory is allowed. Each directory may contain at most 65,536 entries, and names must be valid UTF-8. Discovery is not a filesystem snapshot; subsequent source reads still use confined handles.

This is a converter, not the complete reconciliation/verifier service described by the IR design. It does not execute examples, reconcile compiler snapshots, build a search service, select release profiles, or implement generated navigation queries. Unsupported shapes are diagnosed; they are not silently dropped. Current-publication output includes discovered member records but requires every other published page to be reachable from navigation.

## Diagrams

Inside a record's `documentation.blocks` or section `blocks`:

```yaml
- type: diagram
  id: source-to-native
  source: diagrams/source-to-native.yaml
  style: diagrams/styles/editorial-light.yaml
  alt: Terrane source is checked, lowered to Rust, and built into a native program.
  caption: The **source-to-native** path.
```

`source` may instead be a mapping containing the complete version-one `streaky/diagrams` IR. Diagram and style filenames are relative to the owning publication root. Description references are relative to the diagram file, or to the record directory for inline sources. They may use `..` within the publication, but cannot escape it or follow symlinks. The package renders only securely staged copies of those descriptions. JSON retains the authored mapping or filename, and diagram text is not interpreted as manual Markdown or cross-references.

Install Graphviz `dot` for graph rendering and librsvg `rsvg-convert` for Markdown PNG output, plus the fonts selected by the explicit style pack. The package's supplied editorial-light pack uses DejaVu Sans, DejaVu Serif, and DejaVu Sans Mono. HTML/PDF use SVG image data URLs; Markdown uses ordinary `![alt](docs-converter-assets/diagrams/<sha256>.png)` links. Distribute that assets directory with the Markdown file.

## Design

The application boundary is deliberately small:

- `documentation-source` loads and projects an IR publication.
- `document-validator` checks semantic publication invariants.
- `document-renderer` produces textual output and any PNG sidecars in memory.
- `pdf-backend` produces book PDFs.
- `output-sink` owns delivery of the text and its sidecars.
- `example-highlighter` leaves syntax highlighting replaceable without coupling it to document loading.

Bounded UTF-8 I/O and semantic-to-template context projection live beside the semantic model. The shared template package owns interpolation, iteration, conditionals, and escaping; the converter no longer maintains a slot-replacement engine. A native helper supplies CommonMark AST inspection and rendering, passing byte ranges, headings, and images directly into Terrane-owned records without a JSON round trip. Record discovery, publication validation, reference resolution, asset policy, and document structure remain Terrane code. The `streaky/chromium` library at `../../packages/chromium` owns browser/tab lifetime, DOM installation, asset readiness, and PDF printing behind package-owned options and a typed error. The converter retains book validation, print-policy choices, and atomic persistence of the returned bytes. Its former native Chromium module and direct Rust browser dependency have been removed.
