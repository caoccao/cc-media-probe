# Stability

| | |
|---|---|
| **Status** | Approved at G2.4 on 2026-11-25 with the README wording in section 8, at revision 56 of the plan. See the [gate decisions](../plans/plan-init-project-log.md). |
| **Review history** | Draft of 2026-11-24 for review (plan, Phase 2, task 5), to be confirmed at G2.4. Written from revision 51 of the plan, [`api.md`](../design/api.md), [`cli.md`](../design/cli.md) and [`json-output.md`](json-output.md) as their fifteenth review left them. The maintainer chose on 2026-11-24 to write it before reviewing revision 50 for G2.3. That review, the sixteenth, read this draft too, and revised sections 1, 2.2, 4, 5.2, 5.3, 6, 7, 8 and 9 on the same day, at revision 52 (section 9). The seventeenth, of revision 52, revised sections 1, 1.1, 2.2, 6.1, 8 and 9 on the same day, at revision 53. The eighteenth, of revision 53, revised sections 1, 2.2 and 9 on the same day, at revision 54. The nineteenth, of revision 54, revised sections 2.2, 5.3 and 9 on the same day, at revision 55. The guidelines checklist of task 6, [`api-guidelines-checklist.md`](../design/api-guidelines-checklist.md), revised sections 1 and 9 on 2026-11-25, at revision 56. |
| **Sources** | Plan sections [8.8](../plans/plan-init-project.md#88-serialization-and-its-compatibility-contract), [8.9](../plans/plan-init-project.md#89-command-line-contract), [8.10](../plans/plan-init-project.md#810-backward-compatibility-rules) and [9.6](../plans/plan-init-project.md#96-reviewing-changes-in-reported-output); R12, R21, R26, R27 and D2; Appendices C.6 and C.8; `api.md` sections 3, 4.5 and 14; `cli.md` section 8.8; `json-output.md` section 9; the [Cargo SemVer guide](https://doc.rust-lang.org/cargo/reference/semver.html) and the [Cargo resolver](https://doc.rust-lang.org/cargo/reference/resolver.html#rust-version) |

This guide says what stays the same from one release of `cc-media-probe` and `cc-media-probe-cli` to the next, and what a release may change. It covers the Rust API, the Cargo features, what a probe reports, the serialized form, the command-line tool and the minimum supported Rust version. The contract of the serialized form itself is [`json-output.md`](json-output.md). This guide says how releases keep it.

## Contents

1. [Versions and releases](#1-versions-and-releases)
2. [The Rust API](#2-the-rust-api)
3. [Cargo features](#3-cargo-features)
4. [What a probe reports](#4-what-a-probe-reports)
5. [The serialized form](#5-the-serialized-form)
6. [The command-line tool](#6-the-command-line-tool)
7. [Minimum supported Rust version](#7-minimum-supported-rust-version)
8. [The README's summary](#8-the-readmes-summary)
9. [Decisions for G2.4](#9-decisions-for-g24)

## 1. Versions and releases

Both crates carry the same version and are released together. The CLI requires the library of exactly its own version (plan Appendix C.6).

Cargo reads a `0.y.z` version so that a change of `y` may break and a change of `z` may not. Before 1.0, a breaking change therefore comes only in a minor release (0.2.0, 0.3.0, …), and the changelog lists every one, each entry beginning with **Breaking** under its kind of change, as the guidelines checklist of task 6 found that the Rust API Guidelines ask (C-RELNOTES). From 1.0 the crates follow [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html).

| Release | Before 1.0 | From 1.0 |
|---|---|---|
| Patch: `0.y.Z`, `X.y.Z` | Fixes only (section 1.1) | Fixes only |
| Minor: `0.Y.0`, `X.Y.0` | Compatible changes, deprecations, and breaking changes of the Rust API, the Cargo features and the CLI's options, each one approved at a gate and listed in the changelog; never a break of the serialized form | Compatible changes and deprecations |
| Major: `X.0.0` | None | Breaking changes |

A version that reached crates.io and was withdrawn before its release was completed leaves its package to everyone whose lock file names it, since yanking deletes nothing. Before 1.0, the next minor version replaces it, whatever it changes, and may break what that version alone held (plan Appendix C.7, "A spent version"; the maintainer's choice at the review of plan revision 265). From 1.0 on, it counts as released in this table, but for a release candidate, which promises nothing (section 5.2), so the version that replaces it is a patch only where it carries fixes only (the review of plan revision 244). On a maintenance line, a patch replaces it that restores the line (section 2.3). A completed release that turns out wrong is replaced by the number that the table gives, before 1.0 too. From 1.0 on, what counts is the package that crates.io holds, even where it is not the one that was meant to be published, and each crate counts by itself: where only the library of a version reached crates.io, its command-line tool promises nothing, and the next one is judged against the last tool published (the review of plan revision 256). A version number given up before anything reached crates.io promises nothing, and it changes nothing for the versions published before it: after `1.0.0` and an abandoned `1.0.1`, a breaking change still takes `2.0.0` (the review of plan revision 245).

The serialized form is the one exception among breaking changes: its major version stays at 1 through every 0.x release, so no 0.x release breaks it, a minor release included (sections 4.2 and 5.2). What the replacement of a withdrawn maintenance release takes back is no such break: it leaves the line as its last completed release left it, but for the withdrawn release's approved fixes, which it keeps (sections 2.3 and 5.6), and the chart asks for it first (the reviews of plan revisions 253 and 254).

A change that this policy rules out in every release gets none: lowering a shipped default limit comes in no release, a major release included, as the eighteenth review asked the chart to say, but in two cases (section 4.3): a fix of a security problem, and the replacement of a withdrawn version that alone had raised the default, of a maintenance release, or, before 1.0, of any, which the chart's first two questions send to that replacement (the reviews of plan revisions 254 and 265).

```mermaid
flowchart TD
  C["A change"] --> W{"What the replacement of a withdrawn<br/>maintenance release takes back, to restore<br/>its line's last completed release:<br/>anything but an approved fix?"}
  W -->|yes| RP["The next patch release of that line, the one<br/>exception of sections 2.3 and 5.6, whatever it<br/>takes back: an item, an option, a member or a default"]
  W -->|no| V{"Before 1.0, what only a withdrawn<br/>version held, its serialized form aside?"}
  V -->|yes| VM["The next minor release,<br/>which replaces that version"]
  V -->|no| X{"Lowering a shipped default limit<br/>for a reason other than security,<br/>which section 4.3 rules out?"}
  X -->|yes| R["No release, a major release included"]
  X -->|no| F{"A fix, or a correction of documentation<br/>that keeps every documented rule,<br/>as section 1.1 lists?"}
  F -->|yes| P["The next patch release of the newest line;<br/>an older line only for a security problem,<br/>at the maintainer's decision"]
  F -->|no| K{"Compatible by sections 2 to 6?"}
  K -->|yes| M["The next minor release"]
  K -->|no| S{"Does it break the serialized form,<br/>against section 5.3?"}
  S -->|yes| SM["Before 1.0: in no 0.x release; it waits for 1.0,<br/>where G16.1 decides on schema 2.0.<br/>From 1.0: a major release that raises<br/>the schema's major version"]
  S -->|no| B{"Before 1.0?"}
  B -->|yes| BM["The next minor release, approved at a gate<br/>and listed in the changelog"]
  B -->|no| MJ["The next major release"]
```

### 1.1 Patch releases

A patch release carries fixes only, as the maintainer chose on 2026-11-24:

- a value that breaks its documented rule in [`fields.md`](fields.md), `api.md` or `json-output.md`;
- a wrong outcome, a wrong error kind, a panic, a hang, or a limit that a probe does not honor;
- a security problem, as [CONTRIBUTING.md](../../CONTRIBUTING.md) defines one. Such a fix may also lower a default limit, and the replacement of a withdrawn release keeps it (sections 2.3 and 4.3);
- documentation that corrects its text and keeps every documented rule, as the seventeenth review asked to limit. A change of a field's meaning, unit, time origin or precedence is a breaking change of what a probe reports (section 4.2), in whichever document it is made, `fields.md` included, so it is no patch.

A patch release adds no public item, feature, option, field, parser or format. The replacement of a withdrawn maintenance release keeps this rule against its line's last completed release, not against the withdrawn one, whose approved fixes it carries again and whose other changes it takes back (sections 2.3 and 5.6). It changes no other default, and it keeps the MSRV of its minor line (section 7). Every change it makes to what a probe reports is listed under "Changed output", as in any release.

### 1.2 Which lines receive fixes

Fixes go to the newest minor line, as the maintainer chose on 2026-11-24. An older line gets a patch release only for a security problem, and only when the maintainer decides so. Such a patch is prepared on that line's branch `release/X.Y` (plan [Appendix C.6](../plans/plan-init-project.md#c6-every-later-release)), and its archived JSON output and its old-reader workspace are then carried to `main` and to the branch of every later minor line, so that every later release, a later line's patch among them, is tested against it too (C.6, step 11), and a candidate built before such a patch shipped is checked again before its tag and built again with it, while no release is tagged as long as another release's tag is in flight, so that releases ship in the order of their tags (C.6, step 6). A version spent half-way gets a record that says so, carried the same way, and its candidate's archive leaves its branch, so that no test reads the output of a version that never shipped (C.7). A tagged release that no run can complete is abandoned once the maintainer confirms it, its pending runs rejected, and spent so, so that its tag holds no later release back, and so is one published whose verification fails for good, both versions yanked; only a failure of its documentation, the docs.rs build or a crate page, can be waived instead, by the maintainer, whose waiver the release record names and which the next patch release fixes, never a failed smoke test or a checksum (C.7). A release that turns out wrong is yanked, and a new patch release replaces it (plan [Appendix C.8](../plans/plan-init-project.md#c8-if-a-release-is-wrong)).

## 2. The Rust API

### 2.1 What is public

The public API is every item that the published library documents, with any combination of its features. The following are not part of it:

- the items that only repository builds and fuzzing compile, such as the toy format and the repository-only entry points (plan section 7.1);
- the unpublished crates of the workspace;
- text for people: `Debug` output, `Display` text unless its documentation says otherwise, and the messages of diagnostics and errors (`api.md` sections 3.3 and 6.13). Stable text comes from `as_str()` and from the diagnostic codes;
- the numbers of the usage summary, which describe the work of one run (section 4.1).

### 2.2 How the API stays compatible

The library is built so that it can grow without breaking callers (plan section 8.10, D11):

- Every public struct has private fields and accessors, and no struct literal builds one.
- Every public enum and every options or limits type is `#[non_exhaustive]`. Every open set has a catch-all for values that the library does not know.
- Traits that callers implement are kept minimal and gain only methods with a default body that keep them dyn compatible, as the sixteenth review asked, since callers pass sources as trait objects such as `Box<dyn PositionalSource + Send>` (`api.md` sections 4.4 and 14). A new method stays dispatchable, and carries no bound, only when it passes one test, as the nineteenth review asked: no type or const parameter, a receiver of `&self`, `&mut self`, `Box<Self>`, `Rc<Self>`, `Arc<Self>` or a `Pin` of one of them, no other use of the type `Self` in its parameters or its return type, and no opaque return type, as an `async fn` or a return of `impl Trait` has (the Rust Reference, "Dyn compatibility": a dispatchable function has no type parameters, "although lifetime parameters are allowed", and does not use `Self` "except in the type of the receiver"). Every other new method carries `where Self: Sized`. The bound would keep a trait object from calling a method that passes, as the seventeenth review asked. Lifetimes alone pass nothing: `fn copy_from<'other>(&mut self, other: &'other Self)` uses `Self`, so it needs the bound, and rustc 1.100.0 refuses the trait object without it with E0038. An associated type of the trait is no such use: a trait object names it, as in `dyn Items<Item = u8>`, and rustc 1.100.0 dispatches `fn item(&self) -> Option<Self::Item>` through it. A const parameter counts, as the eighteenth review found: the Reference's items "may be parameterized by types, constants, and lifetimes" ("Generic parameters"), and rustc 1.100.0 refuses a trait object of a trait with a provided `fn preview<const COUNT: usize>(&self)` with E0038. The Cargo SemVer guide counts losing dyn compatibility as a breaking change and a new defaulted item as possibly breaking, since a caller's type may implement another trait with a method of the same name, so a new method gets a distinct name. Traits that callers are not meant to implement are sealed.
- Compile-fail tests prove that an exhaustive match and a struct literal on a public type do not compile.
- From 0.1.0, CI compares the public API with the last release of the same line at the level "no breaking change", whatever the version numbers say, in every combination of the features that either release has, `default` and a new one among them, since an item can be lost for callers of one feature alone, or of one beside a new feature or beside the defaults, while it stays with all of them (plan section 8.10; the reviews of plan revisions 255 to 257). A break approved at a gate is entered in a committed list of approved exceptions, which is emptied once the release that contains it is published.

`api.md` section 14 lists how each kind of growth stays compatible: a new field is a new accessor, a new format or kind a new variant, a new option a new setter.

### 2.3 Deprecation

An item is deprecated, with `#[deprecated]` and a note that names its replacement, at least one minor release before it is removed, one that completed: a deprecation that only a withdrawn version announced warned no one who went past that version, so its replacement announces it again (the maintainer's choice at the review of plan revision 258). The changelog's "Deprecated" section gives the migration. A removal is a breaking change: before 1.0 it comes in a minor release, and from 1.0 in a major release. G16.1 decides which deprecated items 1.0 removes (plan Phase 16, task 2).

Before 1.0, an item that only a withdrawn version exposed goes at once, with the next minor version, and the changelog says that the version was withdrawn (section 1; the maintainer's choice at the review of plan revision 265). From 1.0 on, the rule holds for such an item too, as for a function of an uploaded package that is not the approved one, since that version counts as released. It holds in every configuration in which that version builds, a combination of its features on one system: a package that fails to build with every feature, and builds with the defaults, exposed its items to who uses the defaults (plan Appendix C.7; the review of plan revision 258). The version that replaces it keeps the item, with its name and its signature: a minor release where it deprecates the item, or a patch release where it leaves the item as it is. A later breaking release removes it (the maintainer's choice at the review of plan revision 250, over letting such an item go at once). What the item does there is written and reviewed as any other code, never taken from a package that nobody approved. A change of an item in place, which no deprecation can announce, follows section 1 alone. The CLI's options follow the same rule, and a change of what an option means waits for a deprecation as a removal does, since using the option can warn of it (section 6.1; the review of plan revision 257).

A maintenance release is the one exception. Where `1.1.0` exists and `1.0.1` was withdrawn, no number is left for a minor release of the line `1.0`, so that its replacement, `1.0.2`, can neither add the item for good nor deprecate it. It restores the line instead: its public API, its options, its defaults and its serialized form are those of the line's last completed release, `1.0.0`, but for what a fix changes, and it carries fixes only against that release.

The fixes that were approved for `1.0.1` are such fixes, so `1.0.2` carries each of them again (the review of plan revision 254). A default limit that `1.0.1` lowered for a security problem therefore stays as low in `1.0.2`, and what no approved fix called for goes back. A fix that proved wrong, as the one for which `1.0.1` was withdrawn may have, gives way to a right one, and one of a security problem never goes without such a successor: no replacement opens its line again to a problem that the withdrawn release had closed. The changelog lists the fixes under `1.0.2` too, for who comes from `1.0.0`.

An item that only the withdrawn `1.0.1` exposed goes at once; no other release ever held it, so that no update could have kept it. The changelog and the notes of the withdrawn release name each such item (the maintainer's choice at the review of plan revision 251; plan Appendix C.7, "A spent version"). Section 5.6 says what this means for the serialized form.

### 2.4 Dependencies

The public API names only the standard library and, behind their features, Serde's traits, Tokio's I/O traits and futures-io's I/O traits (`api.md` section 14). Serde and Tokio are at major version 1, and futures-io is at 0.3:

- Raising the major version of a public dependency would change the API, so it is a breaking change.
- If a later futures-io release changes its traits, a new module beside `asynchronous::futures` serves it, and the existing module stays as it is.

Every other dependency is private. Changing its version is compatible as long as the crate stays on the approved allow-list (G1.3, GS.1) and the change keeps the minor line's MSRV.

## 3. Cargo features

| Feature | Default | Adds |
|---|---|---|
| `zlib` | on | Inflating compressed Matroska content and the compressed movie box of the ISO family |
| `serde` | off | `Serialize` and `Deserialize` for the model, and the `document` module |
| `tokio` | off | `asynchronous::tokio` |
| `futures-io` | off | `asynchronous::futures` |

`api.md` section 3.1 is the authoritative list. The features follow these rules:

- **Additive.** Enabling a feature never removes or changes an item, a new item included: CI compares each combination of the features, `default` among them, with every one that adds a feature to it, before the first release as well (plan section 8.10; the review of plan revision 257). Output that a disabled feature prevents says so in the report, such as compressed data with the status "compression unavailable" when `zlib` is off.
- **New features in a minor release.** A new feature starts off by default.
- **Never removed or renamed in a compatible release.** A feature also never leaves the default set. The Cargo SemVer guide counts both as breaking changes, so they come only in a breaking release.

D12 decides at G16.1 whether 1.0 adds a feature for each format.

## 4. What a probe reports

The output of a probe is what the API returns for an input: the report, the detection or the error, with its serialized form and the CLI's text. This section compares the output of two releases for the same input, options and limits.

### 4.1 Compatible changes

A later release may report more and report better. As the maintainer chose on 2026-11-24, these changes are compatible:

| Kind | Example |
|---|---|
| **A value newly filled** | A stream gains its frame rate once its codec's header is parsed |
| **A header status that advances** | A stream's header goes from `identified`, with the identification `pending_parser`, to `parsed` (`api.md` section 5.4) |
| **An outcome that says more** | An "unsupported format" error becomes a report, or an error that names the format and what stopped the probe; a detection of `unknown` or `hint_only` becomes `identified` |
| **A known name** | A format, codec, typed detail, reason or diagnostic code that an earlier release did not know, in place of its raw identifier or catch-all |
| **A shortfall gone** | A reason or diagnostic that no longer occurs, because the release reads what an earlier one could not |
| **A shortfall newly found** | Reading further finds damage or reaches a limit. A complete report can then become incomplete, and `--strict` fails on it |
| **A fix** | A value brought back to its documented rule, even when the fix changes or removes the value |
| **The work of a run** | The usage summary, the read calls and the peak memory, which change as the parsers change |

Every such change is reviewed, appears in the phase-gate summary under "intentional report changes", and is listed in the changelog under "Changed output" (plan section 9.6). This holds for a change of the CLI's text layout too (section 6.2). Text for people (section 2.1) is no compatibility contract, so a change of it is never a breaking change. Plan section 9.6 lists every change to an expectation file, so where an expectation records such text, such as an error message in a CLI snapshot or the `message` of an archived error record, its change is listed under "Changed output" too, as the sixteenth review found that this guide had contradicted. A change of text that no expectation records, such as `Debug` output, needs no entry. Nor does a change of an expectation of a format that only repository builds hold, such as the toy format of the library's tests, which records nothing that a published build reports: plan section 9.6 lists it in the phase-gate summary alone, as the maintainer chose at the review of plan Phase 3, task 13.

### 4.2 Breaking changes

Any other change of the output is a breaking change, in particular:

- a field whose meaning, unit, time origin or precedence changes, which is a change of its rule in `fields.md`;
- a stable name that changes, or that comes to mean something else: the text of `as_str()`, an enum value or a member name of the serialized form, or a diagnostic code;
- a member that the serialized form requires and that disappears (section 5.3).

Each of these changes the serialized form too, which carries the whole output, so section 5 decides when it may come. Before 1.0 none comes: the schema keeps major version 1 through every 0.x release, and a 0.x minor release may break the Rust API but never the form (section 5.2), as the sixteenth review found that this section had allowed. A change that needs such a break waits for 1.0, where G16.1 decides whether the schema moves to 2.0 to carry it. From 1.0 it comes only in a major release, which raises the schema's major version. The one exception, before 1.0 and after it, is the replacement of a withdrawn maintenance release, which takes the form back to that of its line's last completed release (section 5.6). A value that a release loses although its documented rule still gives it is neither: it is a bug, and a patch release restores it.

### 4.3 Default limits

G3.3 confirms the first default of each limit (`api.md` section 4.5). As the maintainer chose on 2026-11-24, a later release changes a default limit as follows:

- **Raising a default** is compatible. It comes in a minor release and is listed under "Changed output", since a probe can then read further. The replacement of a withdrawn maintenance release alone raises one in a patch release, where only the withdrawn release had lowered it and no approved fix asked for that (section 2.3).
- **Lowering a default** happens only to fix a security problem, such as an input that exhausts memory within the default. That fix may come in any release, a patch release included, and is listed under "Security" and under "Changed output". No other release lowers a shipped default, a major release included, as the sixteenth review asked to state, but for a default that only a withdrawn maintenance release had raised, which its replacement takes back with the line, or, before 1.0, one that only a withdrawn version had raised, whose replacement answers to the last completed release (section 1). That replacement keeps a default that the withdrawn release had lowered for a security problem, and lists it again under both headings (section 2.3; the review of plan revision 254).

The backward scan of an Ogg link, which `0.2.0` adds, and the scan windows of transport and program streams, which `0.3.0` adds, are limits, so these rules hold for them too (the maintainer's choice at the reviews of plan revisions 265 and 269). A caller who needs the same limits in every release sets them explicitly through `Limits`. The default of every other option (`api.md` section 4.3) is part of the API, and changing it is a breaking change.

## 5. The serialized form

### 5.1 The contract

[`json-output.md`](json-output.md) is the contract of the form. Its section 9 states what a reader of each version can rely on, in both directions. Every root record carries `schema_version`, as `major.minor` (R26, `json-output.md` section 4.1).

### 5.2 The major version

The schema keeps major version 1 from 0.1.0 through every 0.x release, as the maintainer chose on 2026-11-24. A 0.x minor release may break the Rust API, but never the form: the output of each 0.x release stays readable by every retained reader of major 1, so no 0.x release makes a change that section 5.3 rules out, but the replacement of a withdrawn maintenance release, which takes back what the withdrawn one changed (section 5.6). G16.1 decides whether 1.0 moves the schema to 2.0 or keeps it at 1 (plan Phase 16, task 2). From 1.0, the major version changes only with a major crate release.

A new major version starts with the first release candidate that writes it, as `1.0.0-rc.1` would start 2.0. Its form then has its meaning: a later candidate, or `1.0.0`, adds to it as section 5.3 allows, or takes another major number, though a candidate promises nothing else, since a record does not say which candidate wrote it. A reader of the candidate reads what comes after it within that major version, while every reader of major 1 rejects it (section 5.4; the review of plan revision 258).

### 5.3 Rules for every later minor version

Each release that changes the form raises its minor number, and every later minor version follows these rules. Section 5.6 has the one release that writes an earlier version again instead:

1. It writes every member that the first version of its major requires, with its meaning: version 1.0, which 0.1.0 writes, for major 1, and the first version of any later major for that major, as the sixteenth review asked, so the rule holds if 1.0 moves the schema to 2.0.
2. It adds a member in one of two places, as the nineteenth review asked to tell apart. An optional member of a known record, with the default of its type, is one that an older reader may drop, since the record stays readable without it; a list or a plain flag is added only where its default, empty or false, is true of every record that an earlier version wrote (`json-output.md` section 5.2). A member of a new outcome or kind is one that an older reader never drops: the catch-all of rule 3 keeps it and writes it back, so the version that requires it, as an outcome `skipped` would require its `skip_reason`, reads the record again.
3. A new value requires members of its own only where its record keeps the members that it does not read. Such a record is an entry's outcome, a detection's outcome, an error record's kind, or the kind of a typed detail or of an enum that carries data. Any other new value adds only optional members.
4. It removes, renames and redefines no member and no enum value.
5. **No root record in a member that a catch-all keeps.** A new outcome carries a report, a detection or an error record only under `report`, `detection` or `error`, which every version reads and gives its own version. A new kind of a typed detail or of an enum that carries data holds no root record at all (`json-output.md` section 9).
6. **A header of another form has members of its own.** Where a later version reads a second form of header for a codec whose details an earlier version has, it writes that form's fields in new optional members, never in a member of the first form, and gives the first form's members only beside a header state that their rules allow. Beside a first form read whole, a second one that was cut short or is damaged always has a reason, against the companions where a companion holds it and against discovery where the probed file does, never against the headers. Every version reads details without a field that it knows beside any header state, but for a header that the report could not keep, whose stream has no details of any kind (`json-output.md` section 9; the reviews of plan revisions 276 to 278, for G8.1).
7. **The reader holds no record to what its own version reads.** A change that section 4.1 allows never makes a report unreadable for an older release. So a check of the reader rests only on what every writer of the major keeps: the form, the value pairs, the ranges, the references and the completeness. A check that rests on which header this version reads, on how much of a codec header its parsers keep and which fields they give together, on the sources that it knows for a field, on its choice among several sources, on its schema tables, the defaults in them among these, on where its walk finds an element, or on which versions of a codec header it reads is a test of the probe, in repository builds alone ([`consistency-check.md`](../design/consistency-check.md); the maintainer's choice at the review of plan revision 358, for G8.1, and the reviews of revisions 359, 361 and 362). So is a check that holds only of a file that keeps its specification, as that no two tracks of a Matroska file have one number and no two content encodings of a track one order: a probe reports damaged files too, and a later release can tell more of them (the gate reviews of plan revisions 366 and 368, for G8.1). The same keeps the reports of an older release readable for a newer one, whose parsers read versions at which the older one stopped.

### 5.4 Across major versions

A reader takes root records of its own major version only. An older reader gives the version error for a higher major version, always. A newer reader gives it for a lower major version too, unless the release that raised the major version documents a migration (plan section 8.8).

### 5.5 What the tests keep

- **An archive per release.** Every release archives the JSON of every fixture, whether or not the form changed, so a fix that changes a value is kept as well. A version spent half-way keeps none (plan Appendix C.7).
- **A withdrawn version's records, once.** A withdrawn version leaves no reader among those below. Before 1.0, its replacement instead reads all that the version wrote for the fixtures and gives it back with its values before it is released (the maintainer's choice at the review of plan revision 265). From 1.0 on, the two read each other's records, those that they write and those that only a reader's tests hold, so that neither has become stricter unseen (plan Appendix C.7, "A spent version", step 3; the review of plan revision 255). Section 5.6 has the one replacement whose records may differ.
- **Simulated future records.** Hand-written records of a later version, with unknown members, values and kinds, must read and write back.
- **Later values.** Reports with a value from a source that this release does not read, with a schema table corrected, or with a codec header read further than this release reads it, must read and write back, though the consistency check of this release refuses each (rule 7 of section 5.3). So must a report in which an earlier release stopped at a version of a codec header that this release reads.
- **Damaged files.** For each format, the report of a file that breaks a rule which its specification makes of several records together, such as two tracks of one number, must read and write back (rule 7 of section 5.3; the gate review of plan revision 368).
- **Values, not acceptance alone.** A record that a later or an earlier release reads comes back with every value that the reading release defines, and with everything that a catch-all of it keeps, or the test fails. Only a member of a known record that this release does not define may go, whether a later one defines it or a test made it up, and whether that record stands in one of a known outcome or of an unknown one, whose other members stay whole (plan section 8.8; the reviews of plan revisions 256 to 258).
- **Real old readers** (R27). Three kinds of release are kept as readers of the current output: the first release of the schema major, the last release of every earlier minor line, and the previous release. Since the major version stays at 1 before 1.0 (section 5.2), the reader of the first release, 0.1.0 unless that version was spent half-way and a later one shipped first (plan Phase 8), stays as long as major 1 does, and after a later major version as the reader that shows its records rejected with the version error. A release candidate that begins a major version gives way to the final version only where that writes the same one (plan Appendix C.6, step 9; the review of plan revision 260).

### 5.6 The one release that goes back

The replacement of a withdrawn maintenance release restores the form together with its line (section 2.3). Where `0.1.1` was withdrawn beside `0.2.0` and had written a member that `0.1.0` did not, `0.1.2` drops that member. This is the one exception to sections 4.2, 5.2 and 5.3, before 1.0 and after it, and no other release may use it (the maintainer's choice at the review of plan revision 252, over keeping a member that nobody approved in every later release, and over ending the line without a replacement). These rules hold for it:

- **The form is that of the last completed release.** `0.1.2` writes the members, the values and the `schema_version` that `0.1.0` writes, and reads what `0.1.0` reads, but for the fixes of section 1.1, those approved for `0.1.1` among them (section 2.3). It never makes a third form.
- **Records stay readable where the withdrawn release kept the rules.** If it only added, as section 5.3 allows, each of the two reads the other's records. `0.1.2` reads a record of `0.1.1` as any reader reads a later minor version: it leaves out the members that it does not know and keeps what a catch-all keeps. `0.1.1` reads a record of `0.1.2` as an older one, each member that it had added at its default. A program that read such a member must take it as optional, as in any older output.
- **A change that broke the rules is undone.** A member that the withdrawn release removed, renamed or began to require is as it was before. Its own records can then fail in other versions, and theirs in it, which no release can repair, and the changelog says so.
- **A withdrawn schema version gets no other meaning.** The next release that changes the form within the same major version, in any line, takes a minor number above every one of that major version that a package in the registry wrote: after a withdrawn `1.1`, the next is `1.2`. A new major version starts its own numbers, so that `2.0` can follow a `1.1` (section 5.2; the review of plan revision 253). Where a later line had already given that number a meaning, as `0.2.0` may have given `1.1`, that meaning stands, and the notes of the withdrawn release say that its records of that number differ.
- **Everything that goes is named.** The changelog and the notes of the withdrawn release list each member, value and schema version that the replacement no longer writes.

The [README's summary](#8-the-readmes-summary) leaves this case out.

## 6. The command-line tool

### 6.1 What holds

- **The options.** As the maintainer chose on 2026-11-24, they follow the rules of the Rust API. A new option comes in a minor release. An option keeps its name and its meaning, and it is removed or changed only in a breaking release, after a deprecation of at least one minor release that completed (section 2.3). What follows of withdrawn versions holds from 1.0 on, since before 1.0 the next minor version replaces one and may change what that version alone gave (section 1). Where two withdrawn versions gave an option different meanings and no completed release gave it one, the meaning that was documented first stands (the review of plan revision 262). So an option that means the wrong thing keeps its meaning while it is deprecated, also in the release that replaces a withdrawn one (plan Appendix C.7; the review of plan revision 257). A meaning that the withdrawn version changed after such a deprecation stays changed, and one that it changed without any comes back (the review of plan revision 258). An option that does something else than its documentation says has a defect, which a fix corrects (section 1.1). While an option is deprecated, using it writes a warning to standard error, in either mode and before anything else that the run writes there, as the maintainer chose at the sixteenth review, once for each deprecated option and in the order of the option table, as the maintainer chose at the seventeenth review (`cli.md` section 8.8), and the changelog gives the migration. Help writes no warning, and nor does a command line with a usage error, which keeps its three lines and its status 2.
- **The outputs.** Which output carries what, in both modes (`cli.md` sections 1 and 7).
- **The exit statuses** of R21: 0, 1 and 2, with an output failure as 1, except that a usage error keeps 2 when its document cannot be written, so `cc-media-probe --json --jsno` with a closed standard output exits with 2 (`cli.md` sections 4 and 9), as the sixteenth review asked to state.
- **The usage errors.** Which command lines are one, their status 2, and their JSON document.
- **The JSON document,** by the contract of `json-output.md`.
- **The version line.** Without `--json`, `--version` writes the program's name, a space and the version (`cli.md` section 5).

### 6.2 What is for people

The text layout, the help text and the messages are for people, not a compatibility contract (plan section 8.9, `cli.md` section 8.8). The text layout may change in any minor release. Each change is listed under "Changed output", and its snapshot tests are updated in the same change. So is a change of the help text or of a message that a snapshot records (section 4.1). A patch release changes the layout only to fix it. Programs read the JSON document.

## 7. Minimum supported Rust version

The MSRV follows R12 and D2:

- **Fixed per minor line.** The `rust-version` of both crates is the stable Rust current on the day the line's release candidate is built (plan Appendix C.6, step 2), as the maintainer chose at the sixteenth review, which found that R12 named the release day instead; R12 now says the same, amended through GS.4. That is the toolchain that CI tests on the candidate and that the preflight records, so a Rust release between the candidate and its publication changes nothing. Today it is 1.100.
- **Patch releases keep it.**
- **On `main`,** it may be raised while the next minor version is in development.
- **Tested.** CI runs the tests on the declared version and on current stable (`node scripts/test-declared-rust-version.ts`).
- **A raise is not a breaking change.** It comes only with a minor release. The Cargo SemVer guide calls such a change possibly breaking and recommends treating it as a minor change.

**On an older toolchain.** Cargo 1.84 and later, with `resolver.incompatible-rust-versions` set to `fallback`, prefers, among the versions that a dependency's requirement allows, those whose `rust-version` the project's own Rust version meets. That setting is the default of resolver 3, which edition 2024 implies. It never leaves the requirement, so `cc-media-probe = "0.3"` never resolves to a 0.2 release, and when no allowed version fits, it picks one that needs a newer Rust rather than failing, as the [Cargo resolver](https://doc.rust-lang.org/cargo/reference/resolver.html#rust-version) shows and the sixteenth review found that this section had promised otherwise. A project on an older toolchain therefore names a requirement that admits a line whose MSRV it meets, such as `"0.2"`. `cargo install` does not use that setting, so on an older toolchain the CLI is installed by naming such a release: `cargo install cc-media-probe-cli --version X.Y.Z --locked`.

G16.1 decides whether this rule continues after 1.0 (plan Phase 16, task 2).

## 8. The README's summary

G2.4 approved the following text for the [README's Stability section](../../README.md#stability) on 2026-11-25. The README's other content comes in Phase 8 (plan section 10).

> **Stability.** Before 1.0, a minor release (0.2.0, 0.3.0, …) may change the Rust API, and the changelog lists every such change; a patch release only fixes. From 1.0, both crates follow Semantic Versioning. The JSON output keeps schema version 1 through every 0.x release: a newer release only adds to it, and older readers keep reading it. What a probe reports can improve in a minor release and be fixed in any release, and the changelog lists every such change under "Changed output". The command-line tool's text output is for people; programs read `--json`.
>
> **Minimum supported Rust version.** The stable Rust current on the day a minor line's release candidate is built, 1.100 today. Patch releases keep it. See the [stability guide](https://github.com/caoccao/cc-media-probe/blob/main/docs/guide/stability.md).

## 9. Decisions for G2.4

G2.4 confirms the wording of this guide and of the README's summary: the MSRV rule of D2 and the rules for changes of output (plan Phase 2, task 10).

**Made by the maintainer on 2026-11-24:**

- **This guide before G2.3.** It is written now and takes in the findings of the review of revision 50 when they arrive. The alternatives were to confirm G2.3 first, to write the checklist of task 6 first, or to wait for the review.
- **The schema's major version stays at 1 before 1.0** (section 5.2). The alternative was to let a 0.x minor release raise it, with a gate decision and a migration.
- **Improvements and fixes are compatible** (section 4.1), including a fix that changes or removes a value. The alternative was improvements only, with such a fix held for a breaking release.
- **A patch release fixes only** (section 1.1). The alternative was any compatible change, as Cargo's reading of `z` in `0.y.z` allows.
- **Default limits are raised in a minor release and lowered only for security** (section 4.3). The alternatives were any change in a minor release, or a change only in a breaking release.
- **The CLI's options are as stable as the API** (section 6.1), and a deprecated option warns on standard error. The alternative was to treat them like the text layout.
- **A shortfall newly found is compatible** (section 4.1), and the change is listed. The alternative was to treat a report that turns incomplete as a breaking change.
- **Fixes go to the newest line only** (section 1.2), and an older line gets one only for a security problem, at the maintainer's decision. The alternatives were the newest two lines, or the newest line with no exception.

**Made by the maintainer at the sixteenth review, on 2026-11-24:**

- **A deprecated option's warning goes to standard error in either mode, before anything else** (section 6.1; `cli.md` sections 7 and 8.8). The alternatives were a `warnings` member of the document in JSON mode, and no warning in JSON mode.
- **The MSRV is the stable Rust of the day the release candidate is built** (section 7), with R12 amended through GS.4. The alternative was the day of publication, with the candidate rebuilt when a newer stable Rust came out in between.

**Made by the maintainer at the seventeenth review, on 2026-11-24:**

- **Deprecation warnings once each, in the order of the option table** (section 6.1; `cli.md` section 8.8), whatever the order or repetition of the options on the command line. The alternatives were one line per option in the order of its first occurrence, and one line per occurrence.

**Choices made without asking,** each open at G2.4:

- A new feature starts off by default, and a feature never leaves the default set in a compatible release (section 3).
- The default of every option other than a limit is part of the API (section 4.3).
- The version line of `--version` holds its form, as `cli.md` section 5 gives it (section 6.1).
- The usage summary, the read calls and the peak memory are the work of a run. They are compatible in any release and listed when an expectation changes (section 4.1).
- `Debug` output, `Display` text and messages are text for people and no compatibility contract (section 2.1). Since the sixteenth review, a change of such text that an expectation records is listed under "Changed output", as plan section 9.6 requires (section 4.1); this choice had exempted every one.
- A private dependency may change its version in a compatible release, within the allow-list and the MSRV (section 2.4).
- A patch release may change documentation (section 1.1), since the seventeenth review only where the change keeps every documented rule.
- A fix of a security problem that lowers a default is listed under "Security" as well as "Changed output" (section 4.3).
- The README's summary is the text of section 8, and `README.md` changes only after G2.4 confirms it.

**The sixteenth review.** On 2026-11-24 the maintainer's review of revision 50, read with this draft of revision 51, raised eight findings on this guide, beside four on `api.md`, six on `json-output.md` (`api.md` section 16) and one on `cli.md` (its section 13): one of priority 1, five of priority 2 and two of priority 3. Each holds, confirmed by reading this guide against the plan, `cli.md`, `json-output.md` and the [Cargo resolver](https://doc.rust-lang.org/cargo/reference/resolver.html#rust-version). The maintainer chose the answer to one of them, the day of the MSRV, through GS.4. The guide changed as follows:

| Finding | Change | Sections |
|---|---|---|
| A 0.x minor release could remove a member that the serialized form requires, while its major version stays at 1 (priority 1) | No 0.x release breaks the form; such a change waits for 1.0, and the rule of the required members holds for the first version of each major | 1, 4.2, 5.2, 5.3 |
| Calling a lowered default a breaking change let a major release lower one | A shipped default is lowered only to fix a security problem, in any release, and by no other release | 4.3 |
| Cargo's fallback was said to find an older line, which it cannot outside the requirement | The fallback prefers within the requirement and else picks a version that needs a newer Rust; a project names a requirement that admits an older line | 7 |
| The README and this guide chose the MSRV on different days, and so did R12 and D2 | The stable Rust current on the day the release candidate is built, with R12 amended through GS.4 (the maintainer's choice) | 7, 8, 9 |
| The exit statuses left out the usage error that keeps 2 when its document cannot be written | Stated | 6.1 |
| Messages were exempt from the changelog, while plan section 9.6 lists every change to an expectation file | A change of text for people that an expectation records is listed; it is never a breaking change | 4.1, 6.2, 9 |
| The README's summary and the chart sent a patch's changes to a minor release | Improvements in a minor release, fixes in any; the chart asks first for a fix or a change of documentation | 1, 8 |
| A detection was said to become `detected` | `identified`, the outcome's name | 4.1 |

The same review found that JSON mode both forbade and required a deprecated option's warning on standard error, and that this section listed the warning among the choices made without asking, though the maintainer had chosen it. The maintainer chose where it goes (section 6.1), and it moved to the maintainer's choices above.

**Choices made without asking in the sixteenth review,** each open at G2.4: every breaking kind of section 4.2 counted as a break of the serialized form, so none comes before 1.0; text for people that no expectation records, such as `Debug` output, kept without a changelog entry; and the requirement `"0.2"` given as the way to an older line.

**The seventeenth review.** On 2026-11-24 the maintainer's review of revision 52 raised two findings on this guide, both of the wording that G2.4 confirms, beside four defects of the API spike, three findings on `json-output.md` and `api.md` (`api.md` section 16) and three on `cli.md` (its section 13): one of priority 2 and one of priority 3. Each holds, confirmed by reading this guide against section 4.2, R12 and section 7. The guide changed as follows:

| Finding | Change | Sections |
|---|---|---|
| The chart sent every change of documentation to a patch release before asking whether it is compatible, though section 4.2 calls a change of a field's unit or precedence breaking | Only a correction of documentation that keeps every documented rule is a patch; a change of a rule is a change of output, wherever it is written | 1, 1.1 |
| The README's summary chose the MSRV when a release is "prepared", while R12 and section 7 name the day the release candidate is built | The same day, in the summary's words | 8 |

The same review asked to scope the trait rule of section 2.2 to type parameters, since a trait object can call a method generic only over lifetimes (`api.md` section 16), and to state the warnings of a deprecated option beside help, a usage error and a repeated option (section 6.1; `cli.md` section 13). The maintainer chose their count and order.

**Choices made without asking in the seventeenth review,** each open at G2.4: the opaque return types of the Rust Reference named in the trait rule beside type parameters, and the warnings of section 6.1 left out beside help, as `cli.md` section 8.8 states.

**The eighteenth review.** On 2026-11-24 the maintainer's review of revision 53 raised one finding on this guide, of priority 2, beside six defects of the API spike, seven findings on `json-output.md` and `api.md` (`api.md` section 16) and one on `cli.md` (its section 13). It holds, confirmed by following the chart with a proposal to lower a shipped default limit for a reason other than security: the chart led to a breaking release, where section 4.3 rules the change out in every release. The guide changed as follows:

| Finding | Change | Sections |
|---|---|---|
| The release chart offered a breaking release for a change of a default limit that section 4.3 forbids even there | The chart asks first whether the change lowers a shipped default for a reason other than security, and gives such a change no release; the text beside it says so | 1 |

The same review found that the trait rule of section 2.2 left out const parameters, which make a trait not dyn compatible as type parameters do (`api.md` section 16); the rule names them now.

**Choice made without asking in the eighteenth review,** open at G2.4: the chart's new first question names only the change of section 4.3, the one that this guide rules out in every release, rather than a general question of policy.

**The nineteenth review.** On 2026-11-24 the maintainer's review of revision 54 raised two findings on this guide, beside nine on the API and the JSON reader (`api.md` section 16) and one on `cli.md` (its section 13). Both hold. rustc 1.100.0 confirmed the first: it dispatches `fn item(&self) -> Option<Self::Item>` through `&dyn Items<Item = u8>`, which the rule would have bounded, and refuses `&mut dyn Source` with E0038 once `Source` has `fn copy_from<'other>(&mut self, other: &'other Self)`, which the rule left unbounded. The second follows from rule 3 of section 5.3: a member of a new outcome or kind may be required, so an older reader that dropped it would forward an entry that its own version no longer reads. The guide changed as follows:

| Finding | Change | Sections |
|---|---|---|
| The trait rule bounded a dispatchable method that names an associated type of `Self`, and left unbounded a method generic only over a lifetime that takes `&Self` | One test: no type or const parameter, a dispatchable receiver, no other use of `Self` and no opaque return type; every other method carries `where Self: Sized` | 2.2 |
| Rule 2 counted a member of a new outcome or kind among the members that an older reader may drop | An optional member of a known record may be dropped; a member of a new outcome or kind is kept and written back by the catch-all | 5.3 |

**Choice made without asking in the nineteenth review,** open at G2.4: the test of section 2.2 lists the receivers of the Reference, `Pin` of one of them included, rather than only the `&self` and `&mut self` that the source traits use.

**The guidelines checklist of task 6.** On 2026-11-25 the checklist found that the Rust API Guidelines ask release notes to identify every breaking change clearly (C-RELNOTES), which the changelog listed and did not mark. Section 1 now marks each one.

**Choice made without asking at the checklist,** open at G2.4: a breaking change is marked by **Breaking** at the start of its entry, under its kind of change, so the six kinds of Keep a Changelog stay as they are, rather than gathered under a seventh heading.
