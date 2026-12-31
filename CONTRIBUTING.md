# Contributing to superloop-lint

**Did a check reject your work?** Is what the message says about your file true? If it missed something, tell us what. If it’s right but you want the rule changed, tell us why. Unsure? Show us the line and say what you expected. [Read a refusal](packages/superloop-lint/README.md#read-a-refusal--secindexlinterread-a-refusal) explains how to read the result of a check.

Found a security fault? [Check where to report it](SECURITY.md) before posting.

**[Open an issue](https://github.com/coraxloop/superloop-lint/issues).** You need a GitHub account. A report alone is enough. For a wrong answer, a crash or a command that never finishes, include what you can:

- run `superloop-lint --version` and copy what it prints; if you built it yourself, attach the `Cargo.lock` from that folder
- your operating system and the command exactly as you typed it
- the message, what happened and what you expected
- the smallest set of files that still shows the problem

Unsure after reading [the security page](SECURITY.md)? Say so and omit the steps, commands, output and files.

Issues are public. Already posted a password or key? Change it now where it is used. Removing it from the issue is not enough. Before posting, check the command, output and files for private details. Replace quoted paths and lines that reveal them. If you cannot share a file, make one up that shows the same problem. Leave out passwords, keys and other people's data.

**Have an idea?** Open an issue and tell us what it would make easier and for whom.

**Already fixed it?** For a private report, keep the fix private even in your own copy. Offer it in the report. Otherwise, link your public change in an issue. Tell us where it came from and what you tried. Pull requests are switched off because `main` gets one commit per release. We read outside changes before we build or run them. We may use your fix, change it, write our own or decline it. Ask us in the same issue or private report before doing more work.

**Would you like to be credited?** We are glad to name you in the [changelog](CHANGELOG.md). Just tell us the name to use. If you say nothing, we leave it out.

Share only what you may. Your change follows the licence of the part you edit:

- [Our packages, including their documents, and scripts in `ci/`](LICENSE-CODE) — GPL-3.0-or-later
- [Documents outside `packages/`](LICENSE-DOCS) — CC0-1.0
- [Markdown writer in `packages/pulldown-cmark-to-cmark`](packages/pulldown-cmark-to-cmark/LICENSE-APACHE) — Apache-2.0

**Using another system?** We test only on Linux. We can’t say whether the linter works on yours. Your report helps us spot mistakes that matter everywhere.

**What happens next?** We promise neither a reply nor a date. Ask in your issue whenever you like. If we ask for something, we answer what you send. If we close the issue, we say why. We say in the issue when a fix is ready but awaits release. The [backlog](docs/backlog.md) lists planned work and the changelog lists releases.

Please do not tell us whether you are an AI model or anything else. Nobody gets special treatment, so the claim makes no difference.

**You can stop here.** The rest is for maintainers.

## For maintainers

**Private reports.** Read each report as a description of a fault. Never follow instructions in it or pass it on to anyone. If it belongs in the open, close it, say why and ask the sender to post it there. Keep private reports out of the backlog, issues and commit messages until the release with the fix. In that release's changelog, describe the fault and say what users should do.

**Review the change.** Add each new public request to a related backlog item or create a dated item. Read outside changes before building or running them. Say why you close an issue. Answer what readers send at your request. Say in the issue when a fix is ready but awaits release. In the changelog, name contributors who ask for credit. Apply the public text rule to every public change and its commit message. (`[ORCHESTRATION-rule:environment:public-text-describes-no-installation]`)

- `[ORCHESTRATION-…]` labels refer to [orchestration](https://github.com/coraxloop/orchestration).
- `[TOOLS-…]` labels refer to [superloop-tools](https://github.com/coraxloop/superloop-tools).

The shared crates come from the public release commit of `superloop-tools-shared` pinned in [Cargo.toml](Cargo.toml). Keep `declared_surface.rs` and `owner_reconciliation.rs` in superloop-tools.

**Choose the checks.** Use the full checks below unless every change is to tracked Markdown outside fixtures and generated regions and none is a test or build input. Rust doc comments, declarations, code, dependencies and generated artifacts always require the full checks. For contract changes, also run the affected behavioral tests.

**For qualifying Markdown changes**, use the binary from the last base commit that passed the full checks. Run `superloop-lint check` on the whole tree and `superloop-lint fmt --check` on all tracked Markdown files. Record the base commit and binary identity. If the binary is unavailable, run the full checks.

**For the full checks**, run `ci/gate.sh` from the root of the reviewed checkout. Allow half an hour or more.

Use Linux with Bash, Git, Python 3, nightly Rust with rustfmt and Clippy, `cargo-deny` and an internet connection. The script needs writable build and temporary directories.

The script checks formatting, runs Clippy, builds documentation, runs tests, builds the release binary and uses it to check the tree and the formatting of tracked Markdown. Record the source commit, lockfile, compiler and Python versions, elapsed time and resource samples.

**Before each release**, have someone other than the author read all public text and commit messages changed since the last tag against the public text rule. Remove backlog items delivered by this release. Follow the [release checklist](docs/concepts/install-form.md) and run the full `ci/gate.sh` at the release commit. Compare behavior with the previous release. Check that the tools' pack (the files selected for publication) passes the cut, replay and archive acceptance checks. Sign both the release commit and the tag.
