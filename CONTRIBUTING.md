# Contributing to cc-media-probe

`cc-media-probe` is developed by its maintainer, phase by phase, along the [development plan](docs/plans/plan-init-project.md). Commits go directly to `main`, and there are no pull requests (plan section 1.2). Contributions from outside the project come as **issues**. This file says how to write a useful one, how to report a vulnerability, and which rules every change to the repository follows, so that what you propose fits them.

The plan is the authority. Where this file and the plan disagree, the plan wins, and this file is corrected. Coding agents follow the same rules through [CLAUDE.md](CLAUDE.md).

## Issues

Three kinds of issue help the most:

- **A bug.** Name the version, the command or call, what was reported and what you expected, with the section of the specification that says so. The repository commits no media files (R8), so a bug is turned into a small test file that shows it, and only then fixed: a recipe for the test-file generator where ffmpeg or mkvmerge can produce the case, a hand-written hex fixture otherwise. Please attach no media file; the command that made it is welcome. The bytes that matter, as a hex dump with their offsets, are the most useful evidence.
- **A format or codec.** Name its specification: a public, normative document if one exists. A format without one needs a public description that the maintainer approves through GS.2 before any work starts. Approved work then joins a phase of the plan.
- **A changed specification.** A new edition, an erratum, a moved document or a better public description of a format. The maintainer reviews the source through GS.2.

Please do not paste source code of other multimedia projects into an issue. Describe the expected values and cite the specification instead (see [Clean room](#clean-room)).

```mermaid
flowchart TD
  I["An issue"] --> K{"What does it report?"}
  K -->|"a bug"| F["A small test file<br/>that shows it"]
  F --> X["The fix, with that file as its test"]
  K -->|"a format or codec"| S["Its source is approved<br/>through GS.2"]
  S --> P["The work joins a phase of the plan"]
  K -->|"a changed specification"| G["GS.2 reviews the source"]
  X --> C["The checks pass; a commit to main"]
  P --> C
  G --> C
```

## Reporting a vulnerability

Report a vulnerability privately, through GitHub's private vulnerability reporting: the **Report a vulnerability** button on the repository's [Security tab](https://github.com/caoccao/cc-media-probe/security). Please do not open a public issue for it.

The library reads untrusted files, so each of these is a vulnerability:

- a panic, whatever the input;
- a hang: a probe that does not end within its work-unit limit;
- reading more bytes, holding more memory or retaining more data than a configured limit allows;
- opening a file that the caller did not allow.

Companion lookup, planned for release 0.7.0, opens files that belong to a probed file only when the caller enables it, and only inside the trusted folder the caller names (R18). That containment is guaranteed on one condition: **nobody else changes the folder tree while the probe runs.** An escape that needs such a change is outside the guarantee. Any other escape is a vulnerability.

The report stays private between you and the maintainer. The problem gets a test file and a fix, like every bug, and the advisory is published with the release that contains the fix.

```mermaid
flowchart LR
  R["Report a vulnerability<br/>on the Security tab"] --> P["A private advisory:<br/>you and the maintainer"]
  P --> F["A test file,<br/>then the fix"]
  F --> A["The release with the fix;<br/>the advisory is published"]
```

## The rules

Each rule names its source in the plan: a requirement (R…) of [section 3](docs/plans/plan-init-project.md#3-confirmed-requirements), a decision (D…) of [section 6](docs/plans/plan-init-project.md#6-technical-decisions), or a gate (G…) of [section 1.1](docs/plans/plan-init-project.md#11-gates).

### Clean room

- Parsing behavior comes only from the specifications that the plan lists (section 5, Appendices A and B). Normative prose, tables, syntax tables, syntax pseudocode and worked examples count as specification (R16, [section 1.3](docs/plans/plan-init-project.md#13-clean-room-rule)).
- The source code of other multimedia projects is never read for implementation, and never copied, translated or paraphrased. The same holds for a reference encoder or decoder attached to a specification.
- The repository never names an existing multimedia tool or library: not in code, comments, documentation, the changelog or commit messages. The one exception is the two tools that generate test files, ffmpeg and mkvmerge of mkvtoolnix (R8). They are named only in the generator, its recipes, the CI workflow, the plan, the dependency dossier, the development log, [`docs/guide/test-files.md`](docs/guide/test-files.md), `CLAUDE.md` and this file. The library, its rustdoc, the other guides, the changelog and commit messages never name them.

### Sources and traceability

- RFC texts are committed verbatim in `docs/specs/rfc/`, fetched with `node scripts/fetch-rfcs.ts`. Other specifications are listed in `docs/specs/manifest.tsv` and fetched with `node scripts/fetch-specs.ts` into `docs/specs/files/`, which is never committed. Ask other sites slowly: the fetch scripts wait between requests and back off when a site refuses.
- The ISO 639-2 tables of `crates/cc-media-probe/src/model/language/iso639/` and the region table of `.../language/regions/` are written from the stored ISO 639-2 code list and IANA Language Subtag Registry by `node scripts/generate-language-table.ts`, which first checks each against the checksum that the manifest records, and writes nothing from a manifest with a finding, from a file that cannot be read, or from a source that leaves a file of the tables without an entry. It holds a lock in `target/language-table-lock/` from before it reads the sources to its end, which refuses a second run while the first runs, and replaces the four files as one: a run that fails puts back the files that it replaced, and a run that finds the lock of an interrupted one takes the lock over where it lies and first restores the files from the copies and the journal in it. A journal that names a file that is not one of the four in the checkout changes nothing; check the files, then remove the lock by hand. They are never edited by hand.
- Every planned feature has a row in `docs/specs/deliverables.tsv` and its source in `docs/specs/coverage.tsv` (section 5.2).
- Every parser module starts with a doc comment naming its specification and section. Every field read from a file carries the specification's field name in a comment, in the specification's spelling. Every entry of a signature or registry table, and every constant whose value a specification defines, names its source ([section 5.5](docs/plans/plan-init-project.md#55-spec-traceability)). A new module of the library's areas joins the [specification map](docs/guide/spec-map.md) with the specifications that it follows, which `node scripts/check.ts` checks.

### Dependencies

- No multimedia parsing or demuxing library may be used anywhere (R2). The published crates and everything they depend on are pure Rust: nothing is compiled or linked from C or C++, and no crate of this project contains `unsafe` code (R15, D4). The one exception is the system libraries that the Rust standard library itself links, such as the C runtime; the check allows only those in [`system-libraries.tsv`](crates/cc-media-probe-checks/data/system-libraries.tsv).
- Only the crates and tools approved at G1.3 are used. They are listed with their versions in the [dependency dossier](docs/design/dependency-dossier.md) and enforced by `deny.toml`. Anything else goes through GS.1 first, and a manifest gains a dependency only in the phase that first uses it.

### Test media and fixtures

- **Generated test files** (R8, [section 9.1](docs/plans/plan-init-project.md#91-test-files)). Wherever a tool can produce the case, a test file is generated by the ffmpeg or mkvmerge binary from a JSON recipe in `crates/cc-media-probe-testkit/test-files/<topic>/<format>.json`. Run `node scripts/generate-test-files.ts`.
  - **Where they go.** The files land in the git-ignored `target/test-files/<topic>/<format>/` and are never committed.
  - **Generated once.** A file is generated once and kept while its recipe and tool version stay the same, and a file that no recipe describes is removed.
  - **Finding the tools.** The generator finds the tools on the system path or in their usual install locations, and stops with an error when it finds neither.
  - **The guide.** [`docs/guide/test-files.md`](docs/guide/test-files.md) explains recipes, reproducible options, CI and troubleshooting.
- **What a test asserts.** A test on a generated file asserts only what its recipe fixes and the specifications derive from it, never what a tool version decides, and never what a tool reports about the file.
- **Hex fixtures and builders** of the test kit cover what no tool writes: truncated, damaged and mutated files, edge and reserved values, structures that tools do not write, and byte-exact expectations. No third-party sample is used.
- **Coverage.** Every implementation phase is covered by tests, and its gate requires line coverage above 90% for both published crates and every area (R28).
- A bug found after a format ships gets a minimized test file before it is fixed: a recipe where a tool can produce the case, a hex fixture otherwise.
- A change to what a probe reports updates its expectation files and is listed in the changelog under "Changed output" ([section 9.6](docs/plans/plan-init-project.md#96-reviewing-changes-in-reported-output)). The toy format's expectations, which only repository builds hold, record nothing that a published build reports, so their changes are listed in the phase-gate summary alone.
  - **Writing expectations.** The files beside each fixture are written only on purpose. Run `cargo test --release -p cc-media-probe --all-features --test golden` with `CC_MEDIA_PROBE_WRITE_EXPECTATIONS=1`, then review the diff. Without the variable, a missing, different or stale file fails the test ([`docs/design/test-kit.md`](docs/design/test-kit.md) section 4.3). A file holds exactly the text that the writer writes, so write it again rather than edit it by hand: a file whose white space or member order differs fails too. The run writes each file below Cargo's target folder first and renames it into place, so the target folder must be on the repository's file system.
  - **Writing the command-line tool's snapshots.** The snapshots of `crates/cc-media-probe-cli/tests/snapshots/`, standard output, standard error and the exit status of each case compared byte for byte, are written only on purpose too ([`docs/design/cli.md`](docs/design/cli.md) section 10). Run `cargo test --release -p cc-media-probe-cli` with `CC_MEDIA_PROBE_WRITE_SNAPSHOTS=1`, then review the diff, and list a new case in its test's list of cases, which a test compares with the folders. A snapshot holds placeholders where the bytes hold the package's version or text that the platform supplies, such as `{{version}}` and `{{not_found}}`, which the test fills from an error that it makes itself; the writer puts them back.

### Code

The rules of [section 7.2](docs/plans/plan-init-project.md#72-library-module-layout) and [section 7.6](docs/plans/plan-init-project.md#76-robustness-rules) hold in every crate. The lints and the structure check enforce most of them.

- **Modules (R29, R30).** One concern per file. A format, codec or tag family becomes a directory as soon as it has more than one concern, and a structure that several formats read lives in one shared module. `lib.rs` and every `mod.rs` hold only module declarations, imports and re-exports, with their attributes and documentation. A module with submodules is `name/mod.rs`.
- **File size (R31).** At most 500 lines per Rust file, counted up to its one embedded `#[cfg(test)] mod tests` block at the end. Every line counts, comments and blank lines included, and there are no exceptions.
- **Names (R32).** Whole English words: `identifier`, not `id`; `buffer`, not `buf`; no single-letter names, generic parameters or lifetimes. Names that Rust, a dependency or a tool fixes, and proper names such as `H264` or `Id3v2`, are exempt.
- **Constants (R33).** Every literal outside tests, documentation, attribute arguments and the numbers 0 and 1 is a named constant in a constants module beside the code that uses it. Message text is a constant too.
- **No duplicate code (R36).** Code is written once, and code that several modules need lives in their nearest common parent. In Rust, no function, method or closure of 5 lines or more may have an exact copy, or a near copy at 80% similarity or more, once names and literal values are normalized (`cargo-dupes`, `dupes.toml`). In the scripts, no clone of 5 lines and 50 tokens or more is allowed, and no function may be 80% alike in structure to another (`jscpd`, `scripts/jscpd.json`). Test code is left out. A duplicate is removed, never added to an ignore list.
- **Header.** Every `.rs` and `.ts` file starts with the copyright header and the Apache-2.0 notice. Copy it from any existing file.
- **Robustness.** No `unwrap`, `expect`, unchecked indexing or unchecked arithmetic on values that come from input. Every loop over file structure is bounded by the probe budget, and walkers use explicit stacks, never recursion driven by the input.

### Scripts

Every script is TypeScript, run by Node.js on a long-term-support release, and imports only Node.js built-in modules: no shell, Python or JavaScript (R34, D24). The code rules apply where they fit, and each module with logic of its own has tests in a `*.test.ts` file beside it. File-system paths are built with `path.join`, and programs start without a shell, so the scripts run the same on Linux, macOS and Windows.

### Language

Everything is written in American English: `color`, `behavior`, `license`, `analyze`, `catalog` (R35). Titles, quoted text and a specification's field names keep their own spelling.

### Coverage and documentation

- Line coverage is **above 90%**, where exactly 90.0% fails, for each published crate and for each area of the library (R28). Tests arrive together with the code they cover.
- Zero warnings from the compiler, the linter and rustdoc. Every public item has rustdoc, and each public type, function and constant of the published crates and of the test kit has an example in it.
- A new public enum, variant or struct joins its module's list in `crates/cc-media-probe/src/downstream/`, which gives it a doc test proving that a dependent crate can neither match it exhaustively nor build it with a struct literal (plan section 8.10). A variant left out stops the crate's own tests from building. A field of the library is private, or `pub(crate)` and narrower; the Rust structure check refuses one declared `pub` without a restriction.
- In Markdown documents, workflows and processes are drawn as Mermaid diagrams that restate the prose beside them (R14).
- Every change that users of the published crates can notice is entered in [CHANGELOG.md](CHANGELOG.md) in the same commit. An entry for a breaking change begins with **Breaking**.

## How a format is added

A format is done when it meets the checklist of [section 11](docs/plans/plan-init-project.md#11-definition-of-done-for-a-format), in this order:

1. **Sources.** Every document it needs is approved and in a manifest, and the deliverables and coverage tables have its rows.
2. **Detection.** A detector entry with its signature, source, confidence and extension hints.
3. **Probing.** The walker, with every loop charged to the budget; the stream inventory and when it is reached; header parsing for every stream; the mapping to the normalized model and the typed details; completeness with its evidence; behavior on forward-only sources and with each feature disabled.
4. **Tests.** Recipes for the generated test files, hex fixtures and builder matrices for what no tool writes, truncation and mutation sweeps, budget tests, source parity, fault injection, a fuzz target, the cross-container pairs, serialization and the command-line output, with coverage above 90%.
5. **Documentation.** Rustdoc, the rows of the guides and the changelog entry.

The checks pass at every step, and the phase that adds the format ends at its gate.

```mermaid
flowchart TD
  S["1 Sources approved;<br/>deliverables and coverage rows"] --> D["2 Detector entry"]
  D --> P["3 Walker, mapping, typed details,<br/>completeness"]
  P --> T["4 Recipes, fixtures, sweeps, budget,<br/>parity, fault injection, fuzzing"]
  T --> O["5 Rustdoc, guides, changelog"]
  O --> G["The checks pass; the phase gate"]
```

## The checks

`node scripts/check.ts` runs the checks that share one build, in a few minutes, and every commit passes it. CI runs the others too. It needs:

- the Rust toolchain that `rust-toolchain.toml` pins: `rustup toolchain install`;
- a long-term-support release of Node.js, which `.nvmrc` names: `nvm install` reads it;
- the type checker and the duplicate-code check of the scripts: `npm ci` in `scripts/`;
- `cargo-dupes` 0.2.1: `cargo install --locked --version 0.2.1 cargo-dupes`;
- for the group `coverage` alone, `cargo-llvm-cov` 0.9.1: `cargo install --locked --version 0.9.1 cargo-llvm-cov`.

All groups together run, in order: the Node.js version, file hygiene, Markdown links, the specification tables, the structure, types, duplicate code and tests of the scripts, formatting, lints, a check of the published crates without the repository marker, the formatting and lints of the fuzz workspace, the Rust structure check, Rust duplicate code, the tests, the lints and tests of the library alone without its default feature `zlib`, the robustness sweeps, coverage, the documentation, whose folder in `target/` it empties first, since its search index grows with every run, target ownership, the package contents, the joint packaging of both crates and the pure-Rust verification. It stops at the first step that fails. It prints how long each step took. Without an argument it runs the groups `general` and `tests`. `node scripts/check.ts <group>` runs one group alone, as CI does on each system, so that no job runs an hour. CI alone runs the groups that build everything again: `separate-builds`, which holds the check without the repository marker, the fuzz workspace and the pure-Rust verification, `without-zlib`, which holds the robustness sweeps, and `coverage` (the maintainer's rule of 2026-12-30).

On your machine every Cargo command that compiles builds the release version, never the debug version, whose incremental output grows without end: each step of the check passes `--release`, and so does every command that you run by hand (the maintainer's rule of 2026-12-16). CI builds the debug version, which compiles several times faster, since a runner's disk goes with its job: the workflow sets `CC_MEDIA_PROBE_DEBUG_BUILDS`, and the check's Cargo commands then leave `--release` out, the robustness sweeps aside, which run optimized everywhere. Do not set the variable yourself.

Every test uses one build, in `target/`: run a target by hand with `cargo test --release --workspace --all-features --test <name>`, since other features, another directory or other profile settings make a second build. The release profile of the root manifest does not optimize the repository's own crates, whose generic code each test program would compile again. The published crates have no profile, so their users' own applies. A benchmark and the sweeps take the optimized bench profile. The joint packaging assembles both packages with `--no-verify`, since `cargo package` builds its verification in the debug version alone; the check without the repository marker compiles the same code, and the package contents step holds each package's files to its list.

The step without `zlib` selects the library alone, `cargo clippy --release --all-targets` and `cargo test --release` with `-p cc-media-probe --no-default-features --features serde,tokio,futures-io`, since a package that depends on the library with its default features would turn `zlib` back on. The golden tests require every feature, so Cargo skips them there; a test of what a build without the feature reports is gated on `not(feature = "zlib")` and asserts it by hand (`docs/design/test-kit.md` section 4.3).

The robustness sweeps cut short and mutate every fixture of the test kit and probe each variant ([section 9.2](docs/plans/plan-init-project.md#92-test-layers)). Their target, `robustness`, is `test = false`, so a plain `cargo test` and `--all-targets` pass over it: the lint steps name it, and its own step runs it, `cargo test --profile bench --all-features -p cc-media-probe --test robustness`, in about a minute.

The fuzz workspace, `fuzz/`, is a workspace of its own, which the root's `cargo fmt --all` and `--workspace` leave out, so its step names its manifest: `cargo fmt --check` and `cargo clippy --release --all-targets` with `--manifest-path fuzz/Cargo.toml`, with the pinned stable release, which needs none of cargo-fuzz's `-Z` flags. Building and running its targets needs the nightly that `fuzz/rust-toolchain.toml` names and `cargo-fuzz` 0.13.2 ([section 9.5](docs/plans/plan-init-project.md#95-fuzzing)):

- `rustup toolchain install` in `fuzz/` installs the nightly;
- `cargo install --locked --version 0.13.2 cargo-fuzz` installs the tool;
- `node scripts/fuzz.ts <target> [minutes]` runs the golden tests with `CC_MEDIA_PROBE_WRITE_CORPUS` set, so that the seed check writes every seed into `fuzz/corpus/`, and then the target for the minutes given, five by default and at most 35,791,394, whose seconds libFuzzer's duration holds, with the limits of section 9.5. The targets are those that `fuzz/Cargo.toml` declares, from `toy`, `toy_codec`, `detection`, `probe`, `readers`, `values` and `id3v2_skip` to one for each codec reader; another name is refused before the seed check runs. An input that fails is written into `fuzz/artifacts/<target>/`, and it becomes a fixture. To fuzz several targets, start one run for each at the same time rather than one after another, since libFuzzer keeps each run on one core; the same holds for any long jobs that do not depend on one another (the maintainer's rule of 2026-12-16).

The benchmark, `cargo bench -p cc-media-probe --bench probe`, measures the probe of each format that the library walks on input in memory, with Criterion. Its graph compiles C, as fuzzing does, so it needs a C compiler (R15).

**Never set `RUSTFLAGS` or `RUSTDOCFLAGS`.** Each replaces the flag that marks a repository build, which `.cargo/config.toml` gives the compiler and rustdoc alike, and a guard test or the downstream doc tests then fail. Warnings are denied by the workspace's lint table instead.

CI ([section 9.8](docs/plans/plan-init-project.md#98-continuous-integration)) runs the same checks on Linux, macOS and Windows on every push to `main` and to every `release/*` branch. It also runs the tests on current stable Rust and on the `rust-version` that the crates declare, builds every target in release, the examples and the tests included, and documents every feature combination with `cargo-hack` 0.6.46, on eight runners that share the combinations, and audits licenses, advisories and the crate allow-list with `cargo-deny` 0.21.0, the fuzz workspace against its own `fuzz/deny.toml`. A workflow of its own, `fuzz.yml`, runs every fuzz target on Linux for 5 minutes each week, and for the minutes that it is given when it is started by hand, at most 240, which its first job checks before any setup, so that a job's 360 minutes also hold its builds and uploads; a job that fails uploads the inputs that failed.

```mermaid
flowchart LR
  L["node scripts/check.ts"] --> C["A commit to main"]
  C --> CI["CI: the same checks on Linux, macOS and Windows;<br/>tests on stable and on the declared rust-version;<br/>feature combinations; the audit"]
  W["Weekly or by hand"] --> F["fuzz.yml: the seed check, then each fuzz target;<br/>failing inputs uploaded"]
```
