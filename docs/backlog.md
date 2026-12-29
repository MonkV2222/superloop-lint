# Linter backlog · `spec:lintbacklog:plan`

A clean check should mean the linter read the right files. When it finds a problem, the author should know how to fix it. Once those answers are reliable, we can make them cheaper to obtain.

Requests guide work on interoperability, publishing and authoring conventions. We decline checks that would turn examples or writing preferences into obligations. Dates record requests or observations in 2026. S means a local change, M spans several components and L needs staged work.

## Planned work

### Keep a missing constant pin visible (S, 29 December)

**Need.** When a constant's identity stands in `#[doc = "…"]` or a one-line `/** … */`, `project --write` can drop the missing pin finding and exit 0 without writing the pin.

**Change.** Keep each source's findings until the writer has located the identity and written the pin.

**Done when.** For both spellings the pin is written or the finding stays.

### Escape terminal controls in JSON (S, 28 December)

**Need.** A terminal can interpret U+007F through U+009F inside quoted text. Reports and standard output must escape these characters alike.

**Change.** Ask `superloop-machine-output` to escape these characters in results and standard error records, including panic retries, and expose the same encoder for local use. Use it in `output_policy::publication_json` for reports and in `control.rs` for `burn`, which writes its own result.

**Done when.** Reports, `burn` and other results on standard output use one encoder. Both streams escape the range and parsed strings retain their values.

### Ask what decides each location (M, 27 December)

**Need.** Conventional roots can miss packages, tests and installed documentation.

**Change.** Decide Python test roots in inventory policy. Apply Rust census conventions relative to each member and consult library targets for projection and indexing. Distinguish Git stores from reserved names, including nested markers. Give installed help a reachable guide. Retain explicit digest absence without a reliable running-image handle.

**Done when.** Alternate layouts and ordinary defaults have witnesses and installed help works away from source.

### Reconcile remaining reader documentation and classification (S, 28 December)

Review package-relative legacy classification, nested Git explanations, finding order and the documented label tuple against the implementation. Keep these separate from deciding whether a selected input was read.

### Make the file census predictable (S, 28 September)

**Need.** Direct timing and completion records should be comparable.

**Change.** Reuse the timed answer in direct mode. Retain missing and aliased inputs, traversal cause, empty lines, lone output options, nonempty stamp, fmt and assemble writes in CLI coverage.

**Done when.** Direct elapsed_micros matches completion and repeated build artifacts agree byte for byte.

### Shorten the guide (M, 25 December)

**Need.** Reference material interrupts a first check.

**Change.** Aim for 2,200–2,600 words covering first check, authoring, regeneration, participation, debt, output and licence. Move the area register, build inputs and extended examples into package docs/areas.md, docs/build-inputs.md and docs/reference.md. Cover coverage scopes, tracked reach, observations and build timing. Consolidate refusal-locations into allowance-maintenance and own-policies into test-claims. Preserve export-prefix examples and rename rationale before retiring it. Account for legacy-and-housekeeping recommendations. Keep refused-patterns, span-observation and historical performance evidence.

**Done when.** Examples work, labelled decisions, stakes and anchors survive once, help links resolve and packaging includes the pages with unchanged area coverage.

### Parse table rows once (S, 25 December)

**Need.** Row validation repeats masked parsing.

**Change.** Share the traversal with serialization if formatter measurements justify it.

**Done when.** Parse counts fall with identical rendered bytes and refusal locations.

### Share original Python scans (M, 8 December)

**Need.** Readiness, test discovery and citation reading repeat work.

**Change.** First establish shared input identity and the effect on one-time failures. Keep rewritten candidate verification independent.

**Done when.** Each identical selected original parses once without suppressing a dependent failure.

### Prune fully ignored trees (M, 25 September)

**Need.** Build output can enlarge traversal.

**Change.** Measure a large ignored tree. Prune only with proven descendant coverage and no tracked descendant.

**Done when.** Extra ignored output costs no walk while partial matches and missing tracked files remain visible.

### Format participating documents (M, 6 November)

**Need.** A directory request can rewrite archives and vendor material.

**Change.** Offer fmt --root from plan selection alongside explicit paths.

**Done when.** Preview and write agree, exclusions remain untouched and traversal errors fail.

### Align fallback names (S, 25 December)

**Need.** Adoption can disagree with planning without the optional naming file.

**Change.** Share effective owner derivation with matrices and planning.

**Done when.** All three agree for the same package without that file.

### Verify release archives and extracted trees (M, 25 December)

**Need.** Archive evidence has stopped at burn_evidence since 0.32.0 and extracted acceptance needs Meson.

**Change.** Reproduce and repair evidence collection in release work, then run acceptance with Meson. Keep required release checks in force.

**Done when.** The same release passes cut, replay, archive and extracted acceptance.

## On request

- **Export one owner from fewer inputs (29 December).** Revisit `export --owner` if unrelated definition failures regularly block publication. First show that package attribution, shared definitions and internal link targets are complete for the requested owner.

- **Export statement text by kind (28 December).** Optionally include each selected statement's text from its label definition up to the next label definition or heading, or EOF, for statement-by-statement release comparison.

- **Workspace discovery.** Decide whether to honour `workspace.exclude` (27 December). Exclusions change which packages supply owners, dependency edges and writer inputs. Review a glob with both included and excluded packages before changing the selection.

- **Interoperability.** Compare producer and benchmark cases (1 November) and check declaration compatibility with a small shared suite (11 December).

- **Authored evidence.** Resume basis checking (12 December) once the adopter chooses duties, exemptions, roots, target kinds and accepted contracts.

- **Authoring.** Revisit table heads (25 October), authored to-dos (3 November), exported head text and display delimiters (7 December), and sibling test citations (25 December) with concrete examples and agreed conventions. On request, consider an opt-in check for a paragraph repeated word for word in one document (26 December): five repositories contain 27 repeated texts, many deliberate. Name the whole path when a personal home path is refused (26 December), so that a counted exception says which path it accepts: one adopter found 117 occurrences of the bare roots, most of them necessary.

- **Distribution.** Stage tagged installations and specifications (17 December) when installer support is agreed. Maintain the imported Markdown writer in a fork of the original project, keep one patch branch per upstream state without rewriting any branch, and verify that the snapshot equals the corresponding patched tree (26 December). The form of the imported snapshot still needs a design. See (`[TOOLS-dec:linter:adopted-markdown-writer-fork-route]`).

## Declined

- Recording which policy noticed each unreadable file would change no result. When a shared file cannot be read, every comparison that may depend on it already stops.

- Writing some assembled pages although a folder could not be listed could miss an untracked file there. In `tracked-exclusive`, one such file forbids every write. The command would also have to report success beside a failed read.

- Letting `burn` compare one owner or folder while another cannot be read could remove a valid exception. File names outside the selection decide what counts as a file reference.

- Letting `project` write although a file is missing or cannot be read could produce a matrix or index without that file's entries.

- Letting `fix` go on with unread files, or checking only the edited files for uncommitted changes, could miss a test that already uses the same name.

- Compiling a byte regex for every path rule raised median check time on a large tools checkout from 2.716 to 4.430 seconds in three runs each on 28 December 2026.

- Reporting a bare pipe in a table's code span would flag literal code. Five repositories measured on 26 December contain no such case and 27 escaped pipes. The package guide shows authors how to write `\|` because GitHub splits a cell at a bare pipe.

- Checking installed-document reachability belongs with publication because only that step sees all destinations.

- Checking citations in fences would reject examples that illustrate invalid syntax.

- Generating routes to invariants in contributing guides would omit the reasons to read particular rules first.

- Detecting deleted headings would require guessing whether an uncited heading disappeared deliberately.

- Checking internal identifiers in commit messages belongs with publication because a checkout may lack history. `labels.refused-patterns` already covers tracked prose.

- Requiring every paragraph or display to mint a label would turn explanations into separate claims.

- Treating letter-suffixed numbers as list markers would change the parser’s interpretation of ordinary prose.

- Imposing reader and grammar limits needs evidence of a workload that warrants them.
