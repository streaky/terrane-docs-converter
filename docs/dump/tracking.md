# Converter pressure-test tracking

This file records gaps exposed by implementing the documentation converter as a real Terrane application. It is evidence for language, standard-library, package-projection, and manual-IR work; it is not a substitute for converter behavior.

## Rust projection gaps

### Associated constructors returning `Self`

The projected `markdown` 1.0.0 crate exposes `Options` and `to_html_with_options`, but `Options::gfm()` is rejected with T0105 (`receiver type used outside receiver position`). The GFM option is necessary for the manual's table blocks. The converter therefore uses the narrow `markdown_to_html` operation from the central `terrane-integration-adapters` package's `docs-rendering` feature.

A general projection fix should allow a static associated constructor returning its receiver type when that type is already projectable. Once that works, remove the adapter and call `Options::gfm()` plus `to_html_with_options` directly from Terrane.

### Eager method closure creates projected namespace cycles

Directly projecting `pdf_oxide` 0.3.78 pulls the complete public method graph of `Pdf` and related editor/layout types. That graph creates cycles among `/deps/pdf-oxide`, `/api`, `/extractors`, `/layout`, `/annotations`, and `/page`, and projection rejects it before the application can import only the needed operations. In addition, `Pdf::save` is generic over `AsRef<Path>` and is not projectable.

The converter therefore uses the narrow `html_to_pdf_bytes` operation from the central `terrane-integration-adapters` package's `docs-rendering` feature. It accepts an HTML string and returns PDF bytes while keeping the upstream `pdf_oxide` type graph behind the package boundary. A general fix should make projection demand-driven at member granularity or admit safe strongly connected projected module groups. A concrete-path or bytes-saving operation must also remain available without exposing an unbounded generic path parameter. Remove the adapter operation and registry entry when those conditions hold.

### Multi-target library crates

`cargo rustdoc` initially failed for `pdf_oxide` because the package contains multiple targets. The generic compiler invocation now passes `--lib`, which correctly selects the dependency's library target. This change belongs in the compiler rather than in any application-specific package branch.

## Core-library and lowering gaps

### Hidden Tokio linkage

Using synchronous core filesystem operations generated support code that referenced Tokio, but the generated dependency crate did not declare Tokio. The application currently declares the exact runtime dependency explicitly so generated support links. Core filesystem support should own and emit its runtime dependency; ordinary applications should not need to know that implementation detail.

### YAML namespace requires JSON support implicitly

Importing YAML parsing emitted the whole YAML support namespace, including YAML stringify support that calls the canonical JSON helper. Without an otherwise-unused import from `/core/documents/json`, generated Rust failed because `terrane_json_canonical` was absent. Namespace emission should include its real support dependency, or unused source-library operations should not be emitted.

### Mutable local inference misses field mutation

Calling a mutable collection method through a field of a newly constructed local can generate an immutable Rust binding. The converter works around this by building local collections and assigning each completed collection to its parent field once. Lowering should infer a mutable local for field mutations just as it does for direct mutable receiver calls.

### Test and executable cache collision

After `terrane test`, `terrane run` reused the test-harness artifact for unchanged application source and exited with `unknown Terrane test case`. Removing the generated build cache restored the executable. Build identity must include artifact mode so test harnesses and executable programs cannot collide.

### Empty low-level failure messages

Some filesystem and dependency failures surfaced an empty message. Converter orchestration now prefixes every source, validation, rendering, PDF, and sink failure with operation context, but core facilities should always provide a non-empty diagnostic.

## Manual IR observations

### One live legacy record shape

`reference/records/internals/conformance-timing.yaml` uses format 1 but predates the current section/block shape: sections have `title` plus `body` rather than `id` plus `blocks`, and documentation notes are top-level strings. The loader preserves those bodies, synthesizes deterministic section IDs, carries the description as the summary, and projects notes as semantic note blocks.

The manual should either migrate this record to the current format-1 shape or specify this legacy form explicitly. Silent, indefinitely supported shape drift would weaken validation.

### Publication defaults

The reference manifest omits `publication`, while the tutorial manifest declares a `book`. The loader follows `manual/spec.md` and treats the omitted publication as a reference publication. Keeping this compatibility rule in the spec is important because output eligibility—particularly PDF—is based on publication kind.

### Syntax highlighting contract

The semantic renderer preserves example language, source, stable block ID, and response separately, and exposes `example-highlighter`. The default is intentionally identity-preserving because there is not yet a maintained Terrane lexer package for Pygments or a directly projectable Rust highlighter configured with Terrane syntax. Adding cosmetic highlighting without a Terrane grammar would misclassify source. A future highlighter should implement the existing interface and return highlighted source without changing the document model.

## Deliberate non-gaps

Navigation lists every record source, so the converter does not need directory enumeration. Generic YAML document values are sufficient for loading the format-1 envelope; large handwritten decoder classes would duplicate the IR schema. HTML uses the semantic hierarchy directly and only converts authored Markdown fields as local fragments, avoiding a lossy whole-document Markdown round trip.
