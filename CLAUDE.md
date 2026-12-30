# CLAUDE.md

Instructions for AI coding agents working in this repository. [AGENTS.md](AGENTS.md) points here; this file is the only copy of the rules.

## The project

`cc-media-probe` is a pure Rust library that inspects multimedia files and reports what they contain: container format, streams, codec parameters, chapters, tags and attachments. It never decodes audio or video. One universal API serves every supported format. The companion crate `cc-media-probe-cli` is the command-line tool. License: Apache-2.0.

**Where things stand:** the development plan, [docs/plans/plan-init-project.md](docs/plans/plan-init-project.md), is approved, and its status line names the current phase. Every gate decision and the progress of each task are in the development log, [docs/plans/plan-init-project-log.md](docs/plans/plan-init-project-log.md). Read both before starting work.

The plan is the authority, and this file summarizes the rules that apply to every change. Section numbers (§), requirement IDs (R…), decision IDs (D…) and gate IDs (G…) below refer to the plan. The plan is long (about 4,900 lines), so read the sections a task touches rather than the whole file. If this file and the plan disagree, stop and ask.

## Working rules

```mermaid
flowchart TD
  T["Task"] --> R["Read the plan sections it touches"]
  R --> D{"Does it need a decision<br/>that is not confirmed yet?"}
  D -->|yes| A["Stop at the gate: present the proposal<br/>and its alternatives, wait for the answer"]
  A --> R
  D -->|no| W["Make the change with its tests and docs"]
  W --> C["node scripts/check.ts passes"]
  C --> L["Leave the change uncommitted and report"]
  L --> Q{"Does the maintainer ask<br/>for a commit?"}
  Q -->|yes| CM["Commit to main"]
  Q -->|no| DN["Done"]
```

- **No commits, pushes, branches or sub-agents unless the maintainer asks for them in the current session** (R10). Leave changes uncommitted for review. A request in one session does not carry over to the next.
- **Gates** (§1.1; all of them are listed in §14):
  - **[CONFIRM]**: present the proposal and its alternatives, then wait for an explicit answer.
  - **[MANUAL]**: give exact instructions, then wait until the maintainer reports the step done.
  - **[OPTIONAL]**: never blocks; the next phase-gate summary records the outcome.
- Nothing that depends on an unconfirmed decision is added to the workspace, the library or CI. Evidence for a decision comes from a disposable spike in `spikes/<name>/`, never from adopted code (§1.2).
- **Standing gates** can arise at any time: a crate or tool outside the approved allow-list (GS.1); a specification source that changes, disappears or is newly proposed (GS.2); the crate name at risk (GS.3); a confirmed requirement of §3 that cannot be met as written (GS.4).
- **Ask, don't guess.** Ask the maintainer about any decision that belongs to a gate or that the plan leaves open. Search online before proposing a technical decision.
- Record gate decisions, with the date and the reasoning, and the progress of each task in the development log, [docs/plans/plan-init-project-log.md](docs/plans/plan-init-project-log.md). The plan holds what is to be done; the log holds what was decided and done; this file holds neither. So an account of a task, a choice or a review goes to the log alone, and the plan takes the rule that follows from it, in the section or the task that applies it (§1.2).
- When the plan turns out wrong or incomplete, amend it in the same change and call the amendment out at the phase gate (§1.2). A change to a requirement of §3 goes through GS.4 first.
- When a plan revision changes a rule summarized here, update this file in the same change, and `CONTRIBUTING.md` where it states the rule for contributors.
- **American English (R35).** Write everything in American English: documentation, plans, comments, rustdoc, messages, names in code and scripts, and commit messages. Write `color`, `behavior`, `license`, `initialize`, `analyze`, `catalog`, `signaling` and `labeled`, not `colour`, `behaviour`, `licence`, `initialise`, `analyse`, `catalogue`, `signalling` and `labelled`.
  - Titles and quoted text keep their own spelling: an RFC titled "Additional Colour Sampling Modes" stays so, and a traceability comment keeps a specification's field name such as `colour_primaries`.
  - The identifier for such a field is spelled the American way: `color_primaries`.
  - Verbatim third-party texts, such as the RFCs in `docs/specs/rfc/`, are never edited.

## Clean room and sources

- Parsing behavior comes only from the specifications listed in §5 and Appendices A and B. Normative prose, tables, syntax tables, syntax pseudocode and worked examples count as specification (§1.3, R16).
- **Never read for implementation** the source code of any third-party multimedia project, nor a reference encoder or decoder attached to a specification. Never copy, translate or paraphrase such code. When an approved document is hosted inside an implementation's source repository, open only that document.
- **Never name** an existing multimedia tool or library in this repository: not in code, comments, documentation, changelog entries or commit messages. Do not choose identifiers that coincide with the name of one; the main result type is called `MediaReport` for this reason.
  - The one exception is the two tools that generate test files, ffmpeg and mkvmerge of mkvtoolnix (R8). They may be named only in the generator (`scripts/generate-test-files.ts` and `scripts/checks/test-files/`), its recipes, the CI workflow, the plan, the dependency dossier, the development log, `docs/guide/test-files.md`, this file and `CONTRIBUTING.md`.
  - The library, its rustdoc, the other guides, the changelog and commit messages stay free of them.
- No multimedia parsing or demuxing library may be used anywhere (R2). General-purpose crates are allowed, and only those on the allow-list approved at G1.3: [docs/design/dependency-dossier.md](docs/design/dependency-dossier.md), enforced in CI by `deny.toml`. Anything else goes through GS.1. A new version of a crate with a build script is read again before its row in `crates/cc-media-probe-checks/data/build-scripts.tsv` changes (D4). A manifest gains a dependency only in the phase that first uses it. CI uses only GitHub's own actions, each pinned to a full commit SHA (dossier, section 1.7); another action or version also goes through GS.1.
- **Test files** (R8, §9.1, [docs/guide/test-files.md](docs/guide/test-files.md)):
  - **Generated where a tool can produce the case.** Test files come from the ffmpeg and mkvmerge binaries, described by JSON recipes in `crates/cc-media-probe-testkit/test-files/<topic>/<format>.json`. `node scripts/generate-test-files.ts` writes them into the git-ignored `target/test-files/<topic>/<format>/`.
  - **Generated once.** A file is generated only when it is missing or its identity (tool, tool version, arguments, inputs) changed. Files that no recipe describes are removed. Never commit a generated file, and never make files by hand outside the generator.
  - **Finding the tools.** The generator looks on the system path, then in the tools' usual install locations, and stops with an error when it finds neither. CI installs the tools with each platform's package manager and caches the generated files.
  - **Hex fixtures and builders** cover what no tool writes: truncated, damaged and mutated files, edge and reserved values, structures that tools do not write, the specifications' worked examples, and byte-exact expectations.
  - **What a test asserts.** A test on a generated file asserts only what its recipe fixes and the specifications derive from it, never bytes, offsets or identifiers that a tool version decides. No test compares results with what a tool reports. A missing file fails the test and names the generator; it is never skipped.
  - No third-party samples.
- **Traceability** (§5.5): every parser module starts with a doc comment naming its specification and section; every field read from a file carries the specification's field name in a comment, in the specification's own spelling (the identifier itself is spelled out, R32); every entry of a signature or registry table carries a source reference; every constant whose value a specification defines names that specification and section in its doc comment; `docs/guide/spec-map.md` maps each module of the areas of §5.5 to the specifications that it follows, and the checks of the specification tables in `node scripts/check.ts` hold it to the modules and the manifests, so a new module joins the map in the change that adds it.
- RFC text in `docs/specs/rfc/` is committed verbatim (`node scripts/fetch-rfcs.ts`). Other specifications are fetched into the git-ignored `docs/specs/files/`, one folder per topic and publisher, and are never committed (`node scripts/fetch-specs.ts`). Documents are stored only there, never in a scratch directory.
- **Ask other sites slowly.** Send one request at a time, a few seconds apart for each site (the fetch scripts wait 2 seconds, 6 for the Internet Archive). When a site answers 403, 429 or 503, or refuses the connection, back off: wait longer for that site, honor `Retry-After`, and keep the longer interval. A site that answers with a challenge page is not asked again; use an archive capture instead.

## Code rules

These rules hold in every crate of the repository (§7.2). Clippy lints and the structure check of D23 enforce them.

- **Highly modular (R29).** One concern per file. Walking a structure, mapping it to the normalized model and building its typed details are separate files. A format, codec or tag family becomes a directory as soon as it has more than one concern. A structure that several formats read lives in one shared module, never inside one of its consumers.
- **Module roots only declare (R30).** `lib.rs` and every `mod.rs` contain only:
  - module declarations without a body (`mod segment;`, `pub mod tracks;`);
  - `use` imports and `pub use` re-exports;
  - attributes on those items, crate-level attributes, and `//!` documentation.

  Nothing else: no function, type, trait, `impl`, constant, static, type alias, macro definition, macro call, inline module body or inline test module. Tests that belong to a module root go in `tests.rs`, declared with `#[cfg(test)] mod tests;`. A binary's `main.rs` follows the same rule and may in addition hold a `main` function that only hands over to the crate's modules.
- **Directories use `mod.rs` (R30).** A module with submodules is `name/mod.rs`, never `name.rs` beside a `name/` directory.
- **At most 500 lines per Rust file, excluding embedded tests (R31).**
  - Every physical line of the formatted file counts: code, comments, documentation and blank lines.
  - The embedded tests are one `#[cfg(test)] mod tests { … }` block at the end of the file. Lines from its start onward do not count.
  - A file that holds only tests (a `tests.rs`, an integration test, a benchmark) counts in full.
  - There are no exceptions. Static tables are split into files by group. Do not use `#[path]`, and do not pull in Rust source with `include!`.
- **Names are whole words; no abbreviations (R32).** Every name in the code is human-readable English made of whole words: items, fields, variants, variables, parameters, generic parameters, lifetimes, modules, crates, and the names in scripts.
  - Spell words out: `identifier`, not `id`; `information`, not `info`; `maximum`, not `max`; `buffer`, not `buf`; `index`, not `idx`.
  - No single-letter names anywhere: not for loop counters or closure arguments, not for generic parameters (`Source`, not `S`), not for lifetimes (`'input`, not `'a`).
  - Exempt are only names that Rust, its standard library, a dependency or an external tool fixes (`std::io`, `fmt`, `str`, `u8`, trait and conventional method names such as `len`, `iter` and `from_str`, Cargo and workflow keys), and proper names of formats, codecs, standards and products as commonly written (`Ebml`, `Mp4`, `H264`, `Id3v2`, `Crc32`, `serde`, `tokio`, the `cc` of the crate names).
  - A specification's spelling of a field (`pic_width_in_mbs_minus1`) goes in the traceability comment; the identifier is spelled out (`picture_width_in_macroblocks_minus_one`), in American English (R35).
  - The name check of D23 knows only the abbreviations on its list, so passing it is not proof. When a review finds an abbreviation it missed, the abbreviation joins the list.
- **Magic numbers and strings are named constants in dedicated modules (R33).** Every numeric, string, character and byte-string literal in Rust code is a named constant.
  - Constants live in a constants module beside the code that uses them: `constants.rs`, or a `constants/` directory split by group once it nears 500 lines. A constant that several modules use lives in the constants module of their nearest common parent. A constants module holds only `const` and `static` items, their imports and their documentation. The data tables (detection signatures, registries, element schemas) count as constants modules.
  - Literals may stay inline only in test code (embedded test blocks, `tests.rs`, integration tests, benchmarks), in documentation, doc examples and the example programs, in attribute arguments and other places where Rust accepts only a literal, and as the numbers 0 and 1.
  - Message text is a constant too. A `format!` or `write!` template keeps only placeholders, spacing and punctuation and names the constant inline: `write!(formatter, "{UNEXPECTED_END}: {element}")`.
- **No duplicate code (R36).** Write code once. Code that several modules need lives once, in their nearest common parent (R29). `node scripts/check.ts` fails on any duplicate:
  - **Rust** (`cargo-dupes`, thresholds in `dupes.toml`): no function, method or closure of 5 lines or more may have an exact copy, or a near copy at 80% similarity or more, once names and literal values are normalized.
  - **Scripts** (`jscpd`, thresholds in `scripts/jscpd.json`): no clone of 5 lines and 50 tokens or more, and no function 80% alike in structure to another.
  - Test code is left out: `#[test]` functions, `#[cfg(test)]` modules, `tests.rs`, integration tests, benchmarks and `*.test.ts`. So are `spikes/` and `readers/`.
  - Remove a duplicate; never ignore it. Do not use either tool's ignore list. Do not loosen a threshold or add an exclusion; only the maintainer changes them.
- **Copyright header (G1.2).** Every `.rs` and every `.ts` file, tests and constants modules included, starts with the same copyright header: the maintainer's copyright line and the Apache-2.0 notice. Copy it from any existing file; only the year or year range may differ. The structure checks hold the exact text and verify it.
- **Scripts are TypeScript (R34, D24).** Never write shell, awk, Python or JavaScript scripts. Every script is a `.ts` file run by Node.js on a long-term-support release (`.nvmrc` names `lts/*`): `node scripts/check.ts`.
  - Import only Node.js built-in modules, through `node:` specifiers.
  - Node.js strips types and does not check them, so use only erasable syntax: no `enum`, no `namespace`, no parameter properties. Write `.ts` extensions in import paths and `import type` for type-only imports.
  - The Rust rules apply where they fit: whole-word names, one concern per file, at most 500 lines per file, literals as named constants in a `constants.ts` beside their users, and the copyright header. A template literal outside a constants module holds only substitutions, spacing and punctuation.
  - Entry scripts sit in `scripts/` and only hand over to the modules in `scripts/checks/`. Every module with logic of its own has tests in a `*.test.ts` file in its directory, using `node:test` and `node:assert`. Modules that only start programs are exercised by the check run.
  - The scripts run the same on Linux, macOS and Windows. Build every file-system path from components with `path.join`; never write a separator into a path or concatenate one. Names that Git or Markdown give, such as `src/lib.rs` from `git ls-files`, use `/` by their own format on every platform and become file-system paths only through `join`. Start programs without a shell, and take generated paths from the tool that makes them, such as the `executable` of Cargo's JSON build messages, instead of assuming a directory or an `.exe` suffix. The only platform branch is the choice of the tool that lists a binary's libraries (D4, fourth layer). The Rust checks follow the same convention.
  - The script structure check enforces the header, the line limit and the literal rule; review covers names and modularity. `tsc` type-checks the scripts through `scripts/tsconfig.json` (strict, erasable syntax only); run `npm ci` in `scripts/` once to install it. The npm files (`package.json`, `package-lock.json`, `.npmrc`, `tsconfig.json`) stay in `scripts/`, never at the repository root.
- **Pure Rust, no `unsafe`** (R15, D4): `forbid(unsafe_code)` in every crate, and nothing in the published crates' dependency graph compiles or links C or C++. The one exception is the system libraries that the Rust standard library itself links: operating-system libraries and the C runtime. They are listed per platform in `crates/cc-media-probe-checks/data/system-libraries.tsv`.
- **No panics on input** (§7.6): no `unwrap`, `expect`, unchecked indexing or unchecked arithmetic on values derived from input. Every loop over file structure is bounded by the probe budget (§7.5). Walkers are iterative, with explicit stacks; there is no input-driven recursion. A failing source is an error that keeps its original cause (R19), never "unsupported format"; the one exception is a read of detection's that fails after the bytes delivered already decide every rule, where detection's outcome stands (GS.4 at G3.6). Once a read of a source failed, the probe asks it nothing more: a check or a walk that needs more ends with that failure (§7.6).
- **Stable API** (§8.1, §8.10): private fields with accessors; `#[non_exhaustive]` on public enums and options types; builders instead of struct literals; a missing value is `None`, never a zero or an empty string; estimates only through the separate estimate accessors (R25); Cargo features are additive. Every public enum and struct has a compile-fail doc test with a twin in `crates/cc-media-probe/src/downstream/`: a public type or a variant joins its module's list there in the change that adds it. The structure check refuses a field of the library declared `pub` without a restriction, outside the embedded tests; `pub(crate)` and narrower are fine.

## Quality bars

- **Coverage (R28):** line coverage **above 90%**, where exactly 90.0% fails. It applies to each published crate as a whole and to each library area: `containers/`, `codecs/`, `tags/`, `text/`, `disc/`, `detect/`, `registry/`, `input/` and `utilities/`. A crate or area is held to it from the first change that gives it executable code, so write the tests together with the code. It is measured from the LCOV report of `cargo llvm-cov --workspace --all-features --lcov`, without the lines of embedded test blocks, which the tool would count as covered.
- Zero warnings from the compiler, Clippy and rustdoc. Every public item has rustdoc, and `missing_docs` is denied. Each public type, function and constant of the published crates and of the test kit has an example in its rustdoc; the checks crate's library, which only its binary uses, has none.
- **Every implementation phase is covered** (§9.3, §12). Phases 3 to 17 add the tests of their code in the same change, and the format phases add their recipes and hex fixtures. Each phase gate reports the coverage of both published crates and every area, all above 90%.
- A bug found after a format ships gets a minimized test file before it is fixed: a recipe where a tool can produce the case, a hex fixture otherwise.
- A change to reported output updates its expectation files and is listed in the phase-gate summary, and a change to what a published build reports in `CHANGELOG.md` under "Changed output" too; the toy format's expectations, which only repository builds hold, go in the phase-gate summary alone (§9.6).
- **Diagrams (R14, §10):** in Markdown documents (the plan, this file, guides, design documents), draw workflows and processes as Mermaid diagrams in fenced `mermaid` blocks. Directory trees and byte layouts stay as text. A diagram restates the prose beside it and adds no rule of its own; when the prose changes, update the diagram in the same change. Rustdoc stays prose, because it renders no Mermaid without an extra crate (GS.1).
- `node scripts/check.ts` must pass on every change, within the memory limit below on a developer's machine; CI repeats it on Linux, macOS and Windows. On a developer's machine every Cargo step builds the release version; CI builds the debug version (below). Without a group the script runs `general` and `tests`, whose tests all share one build, in a few minutes. **The other groups are for CI alone**, since each builds everything again: `separate-builds` (as users build the crates, the fuzz workspace, the pure-Rust layers), `without-zlib` with the robustness sweeps, and `coverage`. Do not run them on a developer's machine unless the maintainer asks. CI runs the groups as jobs on each system (`node scripts/check.ts <group>`), so that no job runs an hour. All groups together run the Node.js version, hygiene, link, specification-table, script-structure, script-type, script duplicate-code and script-test checks, the Rust format, lint, duplicate-code, test, coverage, documentation and packaging checks, a check that both published crates compile without the repository marker, as their users build them (`cargo check` with every feature, and of the library without its default features, alone and with `serde`; output in `target/published`), and that the tests in the library's unpacked package do so with the same features, the formatting and lints of the fuzz workspace with the pinned stable release (`--manifest-path fuzz/Cargo.toml`, since the root workspace excludes it), the lint and tests of the library alone without its default feature `zlib` (`-p cc-media-probe --no-default-features` with every other feature, so that the tests of the disabled behavior, gated on `not(feature = "zlib")`, run where the golden target cannot), the truncation and mutation sweeps of the library's `robustness` target (§9.2; the target is `test = false`, so the lint steps and its own step name it, since `--all-targets` passes over it), and the checks of `cc-media-probe-checks`: `structure` (R30 to R33, the header, and the library's private fields), `coverage` (R28), `targets`, and the pure-Rust layers (`inventory`, `build-output`, `dynamic-libraries`). CI also runs the tests on current stable and, through `node scripts/test-declared-rust-version.ts`, on the declared `rust-version`; the build of every target, examples and tests included, and the documentation of every feature combination with `cargo-hack`, on eight runners that each take an eighth of the combinations; and the `cargo-deny` audit of `deny.toml` and of the fuzz workspace's `fuzz/deny.toml` (§9.8). The fuzz workflow, `fuzz.yml`, runs every fuzz target weekly and on demand, for at most 240 minutes, which its first job checks before any setup (§9.5).

## Layout and toolchain

The planned workspace is in §7.1, and the library's module tree is in §7.2.

- `crates/cc-media-probe/`: the library (published).
- `crates/cc-media-probe-cli/`: the command-line tool (published; binary `cc-media-probe`).
- `crates/cc-media-probe-testkit/`, `crates/cc-media-probe-doctest/`, `crates/cc-media-probe-compatibility/`: unpublished support crates. Hex fixtures live in the test kit under `fixtures/<format>/`, and the recipes of the generated test files under `test-files/<topic>/<format>.json`.
- `target/test-files/`: the generated test files, never committed. `cargo clean` removes them, and the next run of `node scripts/generate-test-files.ts` makes them again, once.
- `crates/cc-media-probe-checks/`: the unpublished repository checks, standard library only. `data/` holds their committed lists. The name check's abbreviations are in `src/names/abbreviations.rs`; an abbreviation that a review finds is added there.
- `fuzz/`, `spikes/<name>/`, `readers/<version>/`: workspaces of their own, excluded from the root workspace.
- `docs/`: `plans/` (the plan and its development log), `rfc/`, `specs/`, `guide/`, `design/` and `releases/`.

Toolchain: Rust 1.100, edition 2024, pinned to the exact release `1.100.0` in `rust-toolchain.toml` (D1). Nightly is used only for fuzzing, through the dated nightly of `fuzz/rust-toolchain.toml`, and the docs.rs job. `node scripts/fuzz.ts <target> [minutes]` writes the fuzz corpus through the seed check and runs one target; the scheduled workflow `fuzz.yml` runs it for every target. `rustfmt.toml` sets `max_width = 120` and `tab_spaces = 2`; the scripts use the same width and indentation. The scripts need Node.js on a long-term-support release (`lts/*`, D24), and `npm ci` in `scripts/` for the type checker and `jscpd`; `scripts/.npmrc` gives npm the same 3-day cooldown as Cargo. The Cargo tools (`cargo-llvm-cov`, `cargo-dupes`, `cargo-deny`, `cargo-semver-checks`, `cargo-hack`, `cargo-fuzz`) are installed with `cargo install --locked --version <version>` at the versions of the dossier.

**Release builds only, except in CI.** Do not build the debug version on a developer's machine. Every Cargo command that compiles, `build`, `check`, `test`, `run`, `bench`, `clippy`, `doc` and the `cargo-hack` and `cargo-llvm-cov` commands among them, takes `--release`, so that `target/debug/` does not grow. `node scripts/check.ts` builds so in every step, and packages the published crates with `--no-verify`, since `cargo package` builds its verification in the debug version alone. CI builds the debug version, which compiles several times faster, since a runner's disk goes with its job: the workflow sets `CC_MEDIA_PROBE_DEBUG_BUILDS`, which makes the script's Cargo commands leave `--release` out, with no incremental output or debug information, and its own Cargo commands name no profile. The robustness sweeps run optimized, through `--profile bench`. Never set the variable on a developer's machine.

**One build for every test.** Everything that tests or checks on a developer's machine uses `target/` with the settings of the root `Cargo.toml`, `--workspace --all-features` and `--release`, so that a build is made once and the next round compiles only what changed. The release profile there does not optimize the repository's own crates: at full optimization each test program compiled the library's JSON code again, which made one check take 50 minutes and a day of checks 7.5 hours (the maintainer's rule of 2026-12-30).

- Never give a command another target directory, other `CARGO_PROFILE_*` or `CARGO_INCREMENTAL` values, or fewer features. Each makes a second build. Name one target with `--workspace --all-features --test <name>`.
- Never delete or rewrite what a later round compiles.
- While working, run the tests of what changed. Run the whole check once, when the change is complete.
- **A test takes a few seconds at the most.** A search over many cases reads a fixed sample. A step that takes a minute is a defect: `check.ts` prints how long each one took.

**At most 4 GB of memory for testing on a developer's machine; never exceed it, by any means.** The limit covers everything that runs at one time, summed over all its processes: builds, tests, lints, documentation, coverage, fuzz runs and check scripts, the compiler and the linker among them, whose memory is far larger than that of the tests that they build.

- **Enforce it; do not estimate it.** Start each such command in a process group of its own under a guard that measures the group's resident memory several times a second and kills the whole group before it reaches 4 GB. Prove the guard on a process that grows without end before relying on it.
- **Keep Cargo small.** Give it one job (`CARGO_BUILD_JOBS=1`), never its default of one for each core, since one compiler takes up to 2.6 GB. The tests themselves are small and may use most of the cores (`RUST_TEST_THREADS=12` peaks below 0.5 GB).
- **What does not fit is not run there.** Do not raise the limit, and do not retry without the guard. Say in the report which check did not run and why, and leave it to CI. This comes before the rule that `node scripts/check.ts` passes.
- **Write tests that stay small.** A test holds no more of its input at once than it needs, and a test target must build within the limit. One that no longer does is a defect: report it, and split it or make it generate less code.

**Run independent work in parallel; never waste the maintainer's time.** Long jobs that do not depend on one another start together, each as a background process, as far as the machine's cores and the memory limit above allow, rather than one after another. These include fuzz runs of several targets (`node scripts/fuzz.ts` takes one target, so start one process for each), Clippy or builds of separate configurations in separate target directories, and the checks of a scratch copy. Run in sequence only steps that need another's output, or that a lock would serialize anyway, such as two Cargo commands on one target directory.

Repository builds are marked by `--cfg cc_media_probe_repository` in the root `.cargo/config.toml` (option A of §7.1), for the compiler and for rustdoc, so that the doc tests see the variants that the library they link has. **Never set `RUSTFLAGS` or `RUSTDOCFLAGS`**: each replaces its flag, and the library's guard test or the downstream doc tests then fail. Warnings are denied by the workspace lint table instead.
