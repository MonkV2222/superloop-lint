The `superloop-lint` binary accepts these commands; `public-set` reads the Git index and `public-set.toml`, `fmt` takes Markdown paths and the other commands read one configuration snapshot from `--root`.

|Command|Purpose|
|-------|-------|
|`public-set --class included --out FILE`|Write tracked paths selected for publication. Choose `excluded` for the rest.|
|`export --root ROOT --owner OWNER --out PATH`|Write one local owner's deterministic TOML registry; optional `--write-report FILE --write-stamp FILE` publishes a build report and success stamp.|
|`citation-sites --root ROOT`|Emit the check recognizer's resolved citation sites as versioned JSON (`class.linter.citation-sites` 1.0.0) for the public cut; addresses and paths only, never document text.|
|`check`|Judge the corpus and report findings.|
|`report`, `coverage`, `shape`|Describe the reference graph, claims and sizes.|
|`assemble`, `burn`, `project`, `fix`|Verify or maintain declared and generated surfaces.|
|`fmt`|Format Markdown or check its formatting.|

## Unit test matrix · `tab:superlooplint:bin-unit-test-matrix`

**Table (Unit test matrix)**

|Test|Area|Claim|
|----|----|-----|
|(`test:unit:selected-exit-codes-match-the-command-contract`)|observation|CLI exit mapping is limited to the four established statuses.|
|(`test:unit:terminal-help-and-version-keep-their-contracts`)|observation|Help and version parse to successful control records.|
|(`test:unit:failed-observation-delivery-keeps-the-selected-exit`)|observation|Secondary stderr delivery does not change the selected semantic exit.|
|(`test:unit:panic-records-keep-identity`)|identity|Panic records retain the process identity without exposing a panic payload.|
|(`test:unit:unavailable-running-image-is-named-without-refusing`)|identity|A missing running-image handle is a named absence, never an execution prerequisite.|
