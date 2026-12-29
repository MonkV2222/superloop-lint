# superloop-lint

[`superloop-lint`](https://github.com/coraxloop/superloop-lint) checks labels and references in a project and formats Markdown.

Did a check surprise you? Have an idea or a fix? [See what to include](CONTRIBUTING.md) or [open an issue](https://github.com/coraxloop/superloop-lint/issues).

Found a security fault? [Read this first](SECURITY.md).

The [packages](packages/) include the linter, its `superloop-publication-profile` library and the adopted `pulldown-cmark-to-cmark` writer.

`Cargo.toml` pins six shared crates to the public `superloop-tools-shared` v0.35.0 release commit `9321359405bfa48f264eca9e3002be153b3422dd`. This includes the dev-only `superloop-test-support` crate.

Follow the [backlog](docs/backlog.md) for planned releases and decisions on requests.

## Build and install a release

For either route, select `vX.Y.Z`, verify the tag and its commit signatures with the Corax Loop public signing subkey, and check that the tag names the package version and a clean `HEAD`; retain the resolved commit. (`[TOOLS-rule:deployment:tag-before-install]`) (`[TOOLS-verif:deployment:tag-provenance]`)

For a plain Cargo build, start in a clean checkout of that tag and run:

```sh
SUPERLOOP_LINT_RELEASE_TAG=vX.Y.Z cargo build -p superloop-lint --release --locked
```

`--release` selects optimization; `SUPERLOOP_LINT_RELEASE_TAG` makes the program report a release identity, while a build without it reports a development identity. Run the resulting program with `--version`, read its JSON on stderr, and stop if its release state, tag, repository or commit disagrees with the verified source. (`[TOOLS-spec:output:linter-build-identity]`)

The first build fetches the shared crates from the public `superloop-tools-shared` Git repository and registry crates; `--locked` does not mean offline. To use a cache, run `cargo fetch --locked` on a connected machine into the chosen Cargo home, retain its Git and registry inputs, then build with `CARGO_NET_OFFLINE=true` in that Cargo home.

If you manage installations with [superloop-tools](https://github.com/coraxloop/superloop-tools), build the verified tag separately for each place the program runs. Use each machine's own tools and installation directory. Check `--version` as above. In the tools' 14-key build record, set `repository` to `superloop-lint` and record the binary digest, source commit, toolchain, execution environment and destination.

Check the recorded digest against the binary and the source against the verified tag. Resolve the tag again immediately before installation. Install `superloop-lint` and keep `superloop-lint-vX.Y.Z` with its record. Programs that use this installation read the record and the tagged copy. (`[TOOLS-rule:buildcontracts:build-provenance]`) (`[TOOLS-rule:deployment:host-builds-from-tags]`) (`[TOOLS-rule:buildcontracts:installation]`)

See [Standalone linter installation](docs/concepts/install-form.md) for the design and planned root build.

See [For maintainers](CONTRIBUTING.md#for-maintainers) for the checks required for changes and releases and where to find the rules cited here.

Before each release and after changes to dependencies, platform code or file access, check that the linter library and binaries compile for Windows. With the target installed, run `cargo check --locked --target x86_64-pc-windows-msvc -p superloop-lint --lib --bins`. On Linux with nightly Rust and its matching `rust-src` component, you can instead run `cargo check --locked -Zbuild-std=std,panic_abort --target x86_64-pc-windows-msvc -p superloop-lint --lib --bins`. Record compilation separately from running the program on Windows.

See `EXTRACTION.md` for source provenance and transformations.

The linter's contracts and conformance documents are in `docs/spec/` under their original labels. The shared machine-output contract remains in [superloop-tools](https://github.com/coraxloop/superloop-tools/blob/main/docs/spec/output.md).
