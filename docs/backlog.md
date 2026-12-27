# Linter backlog · `spec:lintbacklog:plan`

A clean check should mean the linter read the right files. When it finds a problem, the author should know how to fix it. Once those answers are reliable, we can make them cheaper to obtain.

- **0.38.0** cuts waiting time, makes failed reads harder to lose and shortens the package guide.

Beyond this release, requests guide work on interoperability, publishing and authoring conventions. We decline checks that would turn examples or writing preferences into obligations. Dates record requests or observations in 2026. S means a local change, M spans several components and L needs staged work.

## 0.38.0 — Less waiting and less code

### A place is looked up, not assumed: ask what decides it, and say so when nothing does (M, 27 December)

**Need.** The Python reader assumes `python3` and tests under `ci` or `tests`. Rust discovery assumes `src` and `tests`, and projection and indexing assume `src/lib.rs`. The path guard and inventory walk assume `.git`. Installed help names a source README and the running image lookup assumes `/proc/self/exe`.

**Change.** Check each choice against the interpreter selection, package manifest, repository metadata or installation that decides it. Explain any fallback when there is no authority.

**Done when.** Fixtures cover alternate locations and the ordinary layout, and installed help leads to a reachable guide.

### Limit refusals to the directory that failed (S, 27 December)

An unreadable directory can stop every publication or maintenance pair. Have `assemble` and `burn` name the affected work and let independent work proceed. Test both outcomes together.

- A link to an untracked file inside the project can bring its text into a report. Decide whether the destination must also belong to the tracked set.
- `application.rs:343` asks whether any package claims a missing file. Use the actual reader’s selection so a file nobody reads cannot stop a report.
- `legacy_profile.rs:81` finds the first `src` in the whole path. Look for it relative to the owning package.
- Have the `fix --write` refusal name the file that would mix changes.
- Explain in the package guide that the walk skips a `.git` below the root.

### Bound stack use in the path matcher (M, 26 December)

**Need.** The ordinary `*PATHCHAR` pattern can abort the process. On Linux x86-64, a scratch call to `AbnfPattern::admits_path` with 200-byte directory steps first overflowed at 13,072 bytes on a 2 MiB release thread and 52,394 on 8 MiB. Debug thresholds were 1,676 and 6,717 bytes respectively. Each preceding length matched.

**Change.** Move repetition off the call stack in the grammar engine. Bound the work and surface any refusal to the caller.

**Done when.** A tracked path or a long repetition produces a match, a mismatch or a finding without a stack overflow at these boundaries.

### Measure the same work before optimizing (S, 25 December)

**Need.** Under load, 0.30.1 used about 60% less processor time than 0.28.0. A further gain in 0.34.0 is not established.

**Change.** Repeat three serial comparisons on identical inputs before choosing the next bottleneck. Measure the full gate and its test portion before and after the changes below.

**Done when.** The comparison reports median user CPU and wall time separately, identifies the largest remaining cost and verifies equivalent results.

### Make callers account for failed reads (M, 26 December)

**Need.** A caller can still destructure a reader’s pair and discard every failure while using the partial value.

**Change.** Give the existing readers a result whose value can be taken only after handling failures. Preserve the distinction between whole answers and judgments that report defects while continuing. Start with the shared test, to-do and citation reads.

**Done when.** Dropping the failure side of a tuple no longer yields usable data. A one-time failure reaches each dependent result, even if a later read succeeds.

### Make the file census predictable (S, 28 September)

**Need.** The file census leaves callers unable to compare its duration with other judgments.

**Change.** Keep CLI fixtures for missing tracked inputs, a traversal error with its cause, empty lines, each lone output option, aliased paths and a nonempty stamp. Exercise `fmt` without `--check`, `assemble --write` and a lone `--write-stamp`. Reuse the timed result and completion log in direct mode. Keep elapsed time out of build artifacts.

**Done when.** Direct elapsed_micros matches the completion record. Equal build inputs produce byte-identical reports.

### Shorten the package guide and consolidate references (M, 25 December)

**Need.** The area register and detailed policy material interrupt the author’s route through a first check. Historical design instructions can be mistaken for current practice.

**Change.** Aim for 2,200–2,600 words in the package README. Keep first check, authoring, regeneration, participation, debt, output and licence. Move the area register with every anchor and stake to package docs/areas.md. Put build inputs and public-pack rules in docs/build-inputs.md and extended reader, policy, import and formatter cases in docs/reference.md under the same package. Keep help anchors on guide summaries. Cover activated versus whole-plan coverage, root reach, how the tracked set affects file citations, observation modes and build timing.

Fold refusal-locations into allowance-maintenance and own-policies into test-claims. Preserve labelled decisions. Retire export-prefix after moving its examples and retaining the rename rationale in the registry contract. Retire legacy-and-housekeeping after accounting for open recommendations. Keep refused-patterns, span-observation and versioned performance evidence. Link to the contract for normative rules and the changelog for migrations.

**Done when.** Clean examples run, links and fragments resolve, moved labels occur once, the package includes the new pages and area coverage is unchanged.

### Keep special files from blocking checkout reads (S, 25 December)

**Need.** A pipe replacing a path under `git-tracked` or `as-written` can block a read indefinitely.

**Change.** Check file type before opening selected paths in those modes.

**Done when.** A pipe produces a finite finding instead of hanging.

### Align fallback package naming (S, 25 December)

**Need.** `adoption.rs` derives names differently when the optional owner naming file is absent.

**Change.** Reuse the effective owner derivation shared by planning and matrices.

**Done when.** The same package derives one owner in all three readers.

### Parse table rows once (S, 25 December)

**Need.** `validate_table_rows` parses masked Markdown twice before serialization parses it again.

**Change.** Reuse one parsed table traversal for row validation and formatting.

**Done when.** Formatting keeps the same bytes and rejects the same bad rows with fewer parses.

### Read each Python file once (M, 8 December)

**Need.** Setup, test discovery and citation checking can each start an interpreter for the same file.

**Change.** Share one original scan across consumers. Keep verification of rewritten candidates separate.

**Done when.** Counters show one original parse per selected file and reader failures remain visible.

### Skip fully ignored directories (M, 25 September)

**Need.** A check can walk an entire build tree before discarding its contents.

**Change.** Prune only when the ignore rule covers every descendant and the tracked set has no entry below the directory.

**Done when.** Adding ignored build output leaves traversal work unchanged, while partial matches and missing tracked files still get checked.

### Format only selected documents (M, 6 November)

**Need.** A whole-tree format can rewrite archives and third-party documents.

**Change.** Add `fmt --root` using the existing plan to select participating Markdown. Preserve explicit path mode.

**Done when.** Preview and write select identical paths, excluded files remain untouched and traversal errors still fail.

### Retire duplicate test implementations (L, 25 December)

**Need.** Maintaining two versions of old readers makes changes harder to review.

**Change.** Move useful predecessor assertions to tests of the current plan before removing retiring functions and superseded carrier code. Remove stale dead-code allowances, reconcile promised finding order with output, correct the label tuple-order comment and test failed report publication.

**Done when.** The old implementations have no remaining callers, each distinct behavior retains a witness and the gate comparison records the effect.

### Verify the release archive and the extracted tree (M, 25 December)

**Need.** The source archive check has stopped at `burn_evidence` since 0.32.0, and a missing Meson installation prevents testing the extracted tree.

**Change.** Reproduce the archive failure, repair the failing evidence step and run the existing acceptance checks with Meson available.

**Done when.** The same release passes cut, replay, archive verification and extracted-tree acceptance with recorded results.

## On request

- **Export by owner.** A read failure for an unrelated owner can block `export --owner`. Limit refusal to failures that can affect the selected registry, including shared sources, and test that a failed read for the requested owner still preserves the previous result.

- **Workspace discovery.** Decide whether to honour `workspace.exclude` (27 December). Exclusions change which packages supply owners, dependency edges and writer inputs. Review a glob with both included and excluded packages before changing the selection.

- **Interoperability.** Compare producer and benchmark cases (1 November) and check declaration compatibility with a small shared suite (11 December).

- **Authored evidence.** Resume basis checking (12 December) once the adopter chooses duties, exemptions, roots, target kinds and accepted contracts.

- **Authoring.** Revisit table heads (25 October), authored to-dos (3 November), exported head text and display delimiters (7 December), and sibling test citations (25 December) with concrete examples and agreed conventions. On request, consider an opt-in check for a paragraph repeated word for word in one document (26 December): five repositories contain 27 repeated texts, many deliberate. Name the whole path when a personal home path is refused (26 December), so that a counted exception says which path it accepts: one adopter found 117 occurrences of the bare roots, most of them necessary.

- **Distribution.** Stage tagged installations and specifications (17 December) when installer support is agreed. Maintain the imported Markdown writer in a fork of the original project, keep one patch branch per upstream state without rewriting any branch, and verify that the snapshot equals the corresponding patched tree (26 December). The form of the imported snapshot still needs a design. See (`[TOOLS-dec:linter:adopted-markdown-writer-fork-route]`).

## Declined

- Reporting a bare pipe in a table's code span would flag literal code. Five repositories measured on 26 December contain no such case and 27 escaped pipes. The package guide shows authors how to write `\|` because GitHub splits a cell at a bare pipe.
- Checking installed-document reachability belongs with publication because only that step sees all destinations.
- Checking citations in fences would reject examples that illustrate invalid syntax.
- Generating routes to invariants in contributing guides would omit the reasons to read particular rules first.
- Detecting deleted headings would require guessing whether an uncited heading disappeared deliberately.
- Checking internal identifiers in commit messages belongs with publication because a checkout may lack history. `labels.refused-patterns` already covers tracked prose.
- Requiring every paragraph or display to mint a label would turn explanations into separate claims.
- Treating letter-suffixed numbers as list markers would change the parser’s interpretation of ordinary prose.
- Imposing reader and grammar limits needs evidence of a workload that warrants them.
