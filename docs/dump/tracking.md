# Converter pressure-test tracking

This file records gaps exposed by implementing the documentation converter as a real Terrane application. It is evidence for language, standard-library, package-projection, and manual-IR work; it is not a substitute for converter behavior.

## Documentation improvements

The converter succeeded, but its early development relied too heavily on repository archaeology. Answers that should have been available in `/manual` were instead recovered from compiler-owned core declarations, conformance fixtures, `docs/surface-today.md`, existing package manifests, generated projection locks, and generated Rust. Those sources are valuable implementation witnesses; they should not be the normal application-development path.

The documentation currently explains Terrane's design more completely than it explains the daily construction of an application. The following improvements should favor exact declarations, complete manifests, task-oriented routes, and generated lookup aids over additional conceptual prose.

### Complete package-manifest reference

Add an authoritative reference record for the complete `package.toml` schema. It should include one complete working manifest and a field table covering:

- package name and artifact kind;
- namespace roots;
- build profile selection;
- `rust-toolchain = "pinned"`;
- capabilities and effects;
- unit and integration test roots;
- projected Rust dependencies, aliases, features, and exact versions;
- namespace overlays;
- local Cargo patching for repository development;
- executable and dynamic-library packages.

The table should state each TOML path, value type, default, repeatability, and a minimal example. The existing command-line, testing, and Rust-dependency records explain individual pieces, but they do not currently provide one authoritative answer to what may appear in a package manifest. This gap caused the converter's first capability declaration to use the wrong shape.

Suggested record:

```text
reference/records/packages/package-manifest.yaml
```

### Filesystem, paths, text, bytes, and codecs

Add first-class standard-library reference records for the application I/O boundary:

```text
reference/records/standard-library/filesystem.yaml
reference/records/standard-library/paths.yaml
reference/records/standard-library/text-bytes-and-codecs.yaml
```

They should document exact Terrane declarations and examples for filesystem authority, bounded reads, atomic writes, paths and path joining, UTF-8 encoding and decoding, bytes, and octet conversion. Each operation should state its required capability, failure behavior, receiver authority, result fields, and ownership behavior.

The filesystem page should answer without source inspection:

- whether a read returns bytes, text, or a result object;
- what the bounded-read completion count means;
- whether reaching the bound is distinguishable from EOF;
- how UTF-8 decoding failure is caught;
- whether atomic writes create parent directories;
- which authority object and package capability admit the operation.

### Application-development map

Add a short, task-oriented reference page that routes an experienced developer through the existing manual without duplicating the tutorial:

```text
reference/records/manual/application-development-map.yaml
```

It should link the authoritative material for:

- creating a package;
- splitting code across files and namespaces;
- defining public classes and interfaces;
- reading command-line arguments;
- reading and writing files;
- parsing YAML and JSON;
- reporting and propagating errors;
- adding a Rust dependency;
- adding and running tests;
- building and running an executable;
- producing a dynamic library;
- debugging and profiling.

This page should be the fast answer to “where do I start building a normal application?”

### Compiler-backed standard-library synopses

Every standard-library reference page should carry a compiler-backed or mechanically validated synopsis of its exact Terrane-facing declarations. A synopsis should show:

- receiver authority: shared, mutable, or consuming;
- parameter names and types;
- optional and default parameters;
- result type;
- exact throwable set;
- required capability or effect;
- availability and stability;
- links to returned classes and related operations.

Conceptual descriptions are not a substitute for the declaration an application can actually call. These synopses should be generated or checked against the compiler surface so they cannot silently drift.

### Searchable symbol and operation index

Generate a lookup index mapping:

```text
name -> canonical record -> section -> declaration
```

The index should cover declarations, methods, properties, diagnostics, capabilities, package-manifest keys, examples, record IDs, and section IDs. It should be emitted as both a browsable search artifact and machine-readable data.

This should make questions such as “how do I construct bytes?”, “what is the string prefix operation?”, “where is `dependency-error` documented?”, and “which function writes atomically?” answerable without grepping implementation sources.

### Parameter and receiver authority in practice

Add a compact application-facing page for exact reference and authority syntax. It should explain:

- declaring and passing shared reference parameters;
- mutable and consuming receiver declarations;
- references in interface methods;
- when a less-authoritative implementation satisfies an interface;
- borrowing versus moving an interface-valued field;
- iterating through a referenced collection;
- why repeated by-value use of a resource-shaped value can fail.

The ownership model is documented conceptually, but application development also needs a concise declaration-and-call table containing forms such as:

```terrane
value ref some-type
mutable function ...
consuming function ...
```

### Collection and string idioms

Add practical standard-library recipes for:

- constructing an empty typed collection;
- supplying type evidence when an empty literal cannot infer its element type;
- populating collection-valued class fields;
- mutating a collection without accidentally moving its owner;
- iterating over owned and referenced collections;
- string prefix, suffix, containment, splitting, joining, and replacement operations;
- converting between strings, bytes, and octets.

Compiler defects must not be documented as intended semantics. The page should describe the intended idioms clearly enough that a lowering defect is recognizable as a defect rather than an uncertain language rule.

### Error handling at real application boundaries

Add complete examples for:

- UTF-8 decoding failure;
- YAML and JSON parse failure;
- filesystem failure;
- projected dependency failure;
- application-level validation results;
- adding useful context to a low-level failure;
- exiting a command-line program with a nonzero status.

The documentation should explicitly compare result-object handling with throwable handling, including `try`, `catch dependency-error`, and the boundary at which an application should translate an implementation failure into a user-facing message.

### Projected-dependency workflow

Expand the Rust-dependency material into an end-to-end workflow:

1. Declare an exact dependency.
2. Select features and effects.
3. Run projection.
4. Import a projected namespace.
5. Inspect the projected member inventory.
6. Understand package, module, and name normalization.
7. Handle projected `Result` values through `dependency-error`.
8. Recognize a declined generic, associated, or receiver operation.
9. Decide whether a gap belongs in `terrane-integration-adapters`.
10. Record an objective adapter removal criterion.

The page should explain the difference between an upstream public Rust member, a member recorded in projection inventory, a member callable from Terrane, a member requiring destination-directed specialization, a deliberately declined member, and a member available only through an adapter.

It should also document the intended review use of `terrane-projection.lock`. During converter development, that lock was effectively the only discoverable inventory of the projected dependency surface.

### Application-facing integration-adapter policy

Place the adapter policy where application authors encounter projected dependencies, not only in project memory and compiler internals:

- use directly projected upstream APIs whenever possible;
- never move application composition into an application-shaped Rust facade;
- bridge only the specific unprojectable operation shape;
- keep temporary bridges in the central feature-gated `terrane-integration-adapters` package;
- preserve every projectable upstream identity;
- give every bridge a registry entry, tracking key, supported version, limitation, and objective removal criterion;
- keep domain routing and policy in Terrane.

The converter initially made the wrong local design attractive—one tiny adapter crate per dependency—because this policy was not discoverable from the application-facing manual.

### Diagnostic catalog

Generate a diagnostic index and give each diagnostic code a reference record or stable section containing:

- the exact invariant;
- a minimal rejected example;
- a corrected example;
- whether the diagnostic represents permanent language semantics or a current compiler limitation;
- related diagnostics and reference records.

For example, a T0105 entry should make the projected associated-`Self` limitation understandable without reading projector source.

### Current implementation limitations

Add a clearly separated, generated or tightly maintained status area for temporary implementation limitations. Each entry should carry:

- a stable limitation ID;
- affected compiler versions;
- the observable diagnostic or failure;
- intended language behavior;
- a safe workaround, when one exists;
- a removal issue or milestone;
- whether the workaround changes semantics.

Do not normalize compiler defects into language rules or scatter temporary workarounds through normative pages. Current examples include associated constructors returning `Self`, projected namespace cycles, implicit support dependencies, test/executable cache identity, and field-mutation mutability inference.

### Root manual entry point

Add a short `/manual` entry point that routes different kinds of work:

```text
Understand the language        -> reference/manual.yaml
Learn Terrane                  -> tutorial-book/manual.yaml
Author or transform the manual -> spec.md
Find current compiler support  -> compiler-backed surface/status
Find a record by identity      -> generated catalog
```

It should also summarize the source-of-truth ordering. `manual/spec.md` is the correct and comprehensive authoring contract, but an 1,800-line schema specification should not be the only orientation document.

### Generated manual catalog

Generate one inexpensive lookup artifact covering all publications:

```yaml
records:
  - id: lang.lexical-structure.keywords
    kind: topic
    publication: reference
    source: reference/records/language/lexical-structure/keywords.yaml
    title: Keywords and reserved names
    sections:
      - id: overview
        title: Overview
```

The catalog should include record IDs, kinds, publication membership, source paths, titles, section IDs, and cross-reference targets. It must be generated and verified rather than becoming a second hand-maintained source of truth.

The tutorial manifest already provides rich section navigation, while the reference manifest generally provides source paths only. A catalog would give tools, agents, editor integration, and search generation a uniform discovery surface without duplicating titles throughout the reference manifest.

### Compact block-schema index

Add a concise block-kind table near the beginning of `manual/spec.md`. Each row should identify the block kind, required content, stable-ID requirement, renderer-specific semantic structure, and a link to the complete normative section.

At minimum it should cover `markdown`, `rule`, `description`, `note`, `admonition`, `example`, `table`, `exercise`, image, figure, and source-annotation forms. This is a retrieval improvement rather than a request to weaken or duplicate the normative schema.

### Suggested implementation order

The smallest high-value documentation milestone is:

1. complete package-manifest reference;
2. filesystem, paths, and codecs reference;
3. application-development map;
4. compiler-backed API synopses;
5. projected-dependency workflow and application-facing adapter policy;
6. generated symbol and manual catalogs;
7. authority, collection, and error-boundary idioms;
8. diagnostic and current-limitations indexes;
9. root manual entry point and compact block-schema index.

Completing that sequence should let the next application author build the initial package, perform file I/O, understand ownership at API boundaries, add tests, and project a dependency without opening compiler source or searching conformance fixtures.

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
