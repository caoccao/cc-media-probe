# API specification

| | |
|---|---|
| **Status** | G2.2 approved the public API on 2026-11-23. G2.3 approved the amendments through revision 56 on 2026-11-25. G3.5 approved those that `detection.md` section 13 lists on 2026-12-06, which revision 129 of the plan made to sections 5.1, 6.4 and 8. See the [gate decisions](../plans/plan-init-project-log.md). Phase 4, task 3, extends sections 6.6 and 11.1 with the audio header types on 2026-12-12. The first review at revision 172 clarifies the G.711 and PCM fields in those sections. The second review at revision 173 clarifies which fields remain available in section 11.1. Revision 174 clarifies which Opus identification families supply a mapping in section 11.1. Phase 4, task 4, adds the three MPEG audio detail types in section 11.1 at revision 175. Revision 176 clarifies incomplete configurations and status improvements in section 11.1. Revision 177 clarifies ADTS and layer frame completion and compatibility for later AAC extensions. Revision 178 specifies when a complete frame can be malformed and when a later writer must include the further extension flag. Revision 179 distinguishes core and extension frequency warnings in section 11.1. Revision 180 adds the AC-3 and E-AC-3 details and ten speakers for plan Phase 4, task 5, part 5a (sections 6.6 and 16). Revision 181 adds the specific boxes' reserved bits after the part's review (section 16). Revision 182 takes `Copy` and `Default` from `EnhancedAc3Substream` after the part's second review (sections 3.3 and 16). Revision 184 makes `EnhancedAc3Details::substreams` a slice after the part's fourth review (sections 5.1 and 16). Revision 185 adds the TrueHD details and four speakers for plan Phase 4, task 5, part 5b (sections 6.6 and 16). Revision 189 adds the DTS details, with the records of an extension substream's presentations and assets, for plan Phase 4, task 5, part 5c (section 16). Revision 195 adds the AC-4 details, with the records of the presentations, substream groups, substreams and targets of its decoder specific information, and three speakers, for plan Phase 4, task 5, part 5d (sections 6.6 and 16). Revision 199 adds the VP8 and VP9 details, with the record of the VP codec configuration box that both hold, for plan Phase 4, task 6, part 6a (section 16). Revision 202 adds `CodecDetails::Av1` with the AV1 configuration record and operating points of plan Phase 4, task 6, part 6b, in section 11.1. The CI run of revision 205, the first to test in release, found an immutable static of the scope answer's identifier merged with a constant of the same bytes; section 12 keeps it in a static with interior mutability. Revision 206 adds `CodecDetails::MpegVideo`, `MotionJpeg`, `ProRes`, `Dv` and `Ffv1`, with `MotionJpegComponent`, of plan Phase 4, task 7, in section 11.1. Revision 274 adds the five subtitle codecs of plan Phase 4, task 10, in sections 11.1 and 11.8, and the image formats of an attached picture, in section 4.3. Revision 275, after the review of task 10, gives the media type that an attached picture shows the provenance `Derived` (section 4.3) and says what a cut text and a DVB segment past the end leave (section 11.8). Revision 277, after the review of plan revision 276, reads details without a known field beside every header state (section 11.1) and names the frame-rate byte of PGS `frame_rate_code()` (section 11.8). Revision 278, after the review of revision 277, says what a header that the report could not keep means for details that a container states (section 5.4). Revision 279, after the review of revision 278, says which part falls short where a stream has headers of two forms (section 5.4), and lets the per-stream header limit stop the companions (section 4.5). Revision 280, after the review of the plan at revision 279, states the unwind safety of `Prober` and of the model types (sections 3.3 and 13), what a reason of discovery says of missing streams (section 5.3), and what a header that is cut inside an opened companion gives (section 5.4). Revision 281, after the review of revision 280, lists which reasons of discovery name a stream, and says what a discovery status of a newer version means for missing streams (section 5.3), what a companion that was not read gives the companions (sections 5.4 and 13), and what a header that no companion holds gives (section 5.4). Revision 282, after the review of revision 281, has reading hold missing streams to a reason that names none (sections 4.5, 5.3 and 6.11), and says what a DV frame that was cut gives (section 5.3), which state a header has whose companion was opened and gave no byte (section 5.4), and when companions share a reason (sections 5.3 and 13). Revision 283, after the review of revision 282, holds the stream limit to a reason of discovery beside kinds and parts of a newer version too (sections 4.5 and 5.3), says when one omitted reason can stand for several things (section 5.3), what a DV frame without a valid audio source pack gives, and which part an earlier stop keeps (section 5.3), and gives a header the state of its whole search where its last companion gave no byte (section 5.4). Revision 284, after the review of revision 283, counts a refused declaration wherever the stream limit is exhausted (sections 4.5 and 5.3), holds the companions to a reason for each cause that kept one from being requested (sections 5.3 and 5.4), and a header to a companion's reason that a companion can have had (sections 5.4, 5.5 and 13), and says where a reason is not repeated (section 5.3), what a DV frame gives whose fields the report cannot keep (section 5.3), and what the external references tell of companions that share a reason (section 13). Revision 285, after the review of the plan at revision 284, lets the working memory refuse a companion before its request (sections 5.5 and 13), asks reading for the external reference of every companion that was never requested (sections 5.3, 6.12 and 13), leaves a header the fields that an earlier companion gave where a limit refused a later one (section 5.4), and gives a resolver's limit a type of its own and a DVD title set's object files an identifier each (section 13). Revision 286, after the review of revision 285, lets a companion that was refused be requested later (sections 6.12 and 13), asks for the companions' own reason where such a reference was not kept (sections 5.3 and 6.12), lets no reason of a companion never requested name a source (sections 5.5 and 6.15), and holds a companion's identity to its two members wherever it stands (sections 6.12, 6.15 and 10.1). Revision 287, after the review of revisions 285 and 286, says that companion lookup is on or off for a whole probe and that a refusal for good ends it (sections 5.3 and 13), matches a reference with an entry by both members of its identity (sections 5.3 and 6.12), never takes the primary input for the source of a companion's reason (section 6.15), and gives an error the identity of the source that it names (section 10.1). Revision 288, after the review of revisions 285 to 287, holds an error to all that its partial report says of companion lookup (section 10.2), a header's reason to a companion that was never requested whatever its state holds (sections 5.3 and 6.12), a header that was attempted to a companion that was opened (section 5.4), the refusals of companions to the requests between them (sections 5.3 and 13), and the usage's requests and sources opened to the source table (section 6.14). Revision 289, after the review of revision 288, counts every source that was opened, whatever became of it (section 6.14), holds the usage of an error to that of its partial report (sections 6.14 and 10.2) and the refusals of companions to the count of the sources opened (section 5.3), tells an open from the search that begins in it (section 5.4), gives both members of an attempted identity without an `Option` (section 6.15), and says which segments `further_segments()` lists (section 11.4). Revision 291, after the review of revisions 289 and 290, takes the source that an alias names as opened (section 6.14), asks the last request before a refusal by `SourcesOpened` to have opened its source (section 5.3), and holds a header that was searched for to the count of the sources opened (section 5.4). Revision 292, after the review of revision 291, takes a reason of what lies in a companion as saying that it was opened (section 5.4), and a limit that refuses for good as having refused one where only its counter tells (section 5.3), and leaves the open of a companion that was not found or declined to no reason (section 6.14). Revision 293, after the review of revision 292, holds the two limits of companion lookup to the part that they stop, wherever they are exhausted, and the reasons of the requests to the order of those (sections 5.3 and 13), a companion that gave a part of a header to the bytes that the usage counts (section 5.4), a source failure to a source that failed (section 5.5), and the reference of a companion that was refused to a refusal which only its limit tells and to the requests after it (section 6.12). Revision 294, after the review of revision 293, takes the order of the companions' reasons from those of every part, gives a refusal that only its limit tells its own reason, and ends lookup at a source that fails (sections 5.3 and 5.5), leaves the header of a companion that a limit of a newer version stopped to that version (section 5.4), lets the reference of a companion be lost beside a part that fell short for another cause (section 6.12), leaves an alias of an outcome of a newer version unchecked (sections 6.14 and 6.15), lets one source of a table fail (section 6.15), and says when a document's version is not known (section 11.4). Revision 295, after the review of revision 294, lets the reasons name one source that failed (section 5.5) and no answer stand behind a failure though it was only counted (section 5.3), leaves the place of a header whose state names a limit of a newer version to that version (section 5.4), puts a refusal behind what had stopped another part for its limit (section 6.12), and takes a source that was not read as one that gave no byte, whether or not its entry says so (section 6.15). Revision 296, after the review of revision 295, holds everything that a result tells of the order of its reasons to one order (section 5.3), takes a `SourceFailed` that names no source as one that says so all the same (section 5.5), has the failure of the source that an error names beside its data, whatever that one's entry says (section 10.2), and finds the last request of a companion wherever the table lists it (section 6.12). Revision 297, after the review of revision 296, gives each request one ending, that of an entry of a newer outcome among them, gives each header its own place in the order, and says which reasons a part can still have (section 5.3), has a header searched for ahead of its end (section 5.4), takes a failure that names no source as that of one which can have failed (section 5.5), and holds the companions of a partial report to a failed opening that the error alone tells (section 10.2). Revision 298, after the review of revision 297, looks for the ending of a request of a newer outcome wherever one can have had it, and holds what it finds to the aliases, to the order and to the reasons of an answer that is given (section 5.3). Revision 299, after the review of revision 298, rules no such request out for its place or for what only a newer version knows, takes the answer of a limit of that version for one, gives a second header in a companion its reason and holds what was established alone to all of it (section 5.3), says what a failure that names a stream tells (section 5.5), and counts a source that gave bytes as opened (section 6.14). Revision 300, after the review of revision 299, takes a reason that names a companion as one that says that lookup was on, says when a header that nothing tells of can have met a limit first, bounds what reading tries by the events alone (section 5.3), holds a failure that names a stream and no source to a companion that was opened (section 5.5), and counts the source through which an alias of a newer outcome was read (section 6.14). Revision 301, after the review of revision 300, holds a reason of the companions that names a stream to a companion that was opened ahead of it (sections 5.3 and 5.4), gives a header that nothing tells of the request that it needs, says what a limit of a newer version leaves open beside a failure, and holds the counts ahead of all that reading tries (section 5.3). Revision 302 clarifies how a `Completeness` read alone accounts for an opening and an omitted answer together (section 5.3). Revision 303 specifies the Matroska and WebM inventory and segment boundaries (sections 5.2 and 11.4) and counts declines after opening (sections 5.3, 5.4, 6.14, 6.15 and 13). Revision 305 clarifies when the last request spends an opening and which resolver operations count (sections 5.3, 6.14 and 13). |
| **Review history** | Approved at G2.2 on 2026-11-23, at revision 38 of the plan (`198991f`). Written in Phase 2, tasks 2 and 3, on 2026-11-22. The maintainer chose to review the specification together with the usage scenarios of task 3, which are in section 15. Writing them revised the specification where section 15.12 says, and the first five reviews revised it where section 16 lists. The maintainer approved the names at G2.1 on 2026-11-22 and the names added since at G2.2. Writing the CLI contract of task 4 added one reason after the approval, as the maintainer chose (section 5.5). The sixth review, of revision 39, the seventh, of revision 40, the eighth, of revision 41, the ninth, of revision 42, the tenth, of revision 43, the eleventh, of revision 44, and the twelfth, of revision 45, amended the approved specification where section 16 lists; G2.3 confirms the amendments with the JSON contract. Task 5 drafted that contract in [`docs/guide/json-output.md`](../guide/json-output.md) and changed section 12 where section 16 says. The thirteenth review, of the contract with this specification and `cli.md`, amended sections 3.1, 3.3, 6.3, 6.4, 6.9, 12 and 14 on the same day, and the fourteenth, on 2026-11-24, sections 5.3, 6.4, 8, 10.2, 11.3, 12 and 14. The fifteenth, of revision 49, amended sections 3.3, 5.1, 5.3, 5.5, 8, 10.2, 12 and 14 on the same day. The draft of [`docs/guide/stability.md`](../guide/stability.md), at revision 51, added a sentence to sections 4.5 and 14. The sixteenth review, of revision 50 with the drafts of revision 51, amended sections 5.3, 10.2, 12 and 14 on the same day, at revision 52. The seventeenth, of revision 52, amended sections 5.3, 12 and 14 on the same day, at revision 53. The eighteenth, of revision 53, amended the baseline above section 1 and sections 5.3, 6.12, 12 and 14 on the same day, at revision 54. The nineteenth, of revision 54, amended sections 3.3, 5.3, 6.1, 6.12, 12 and 14 on the same day, at revision 55. The Rust API Guidelines checklist of task 6, [`api-guidelines-checklist.md`](api-guidelines-checklist.md), amended sections 3.2, 3.3, 4.1, 4.5, 6.5, 11.4, 12 to 14 and 15.6 and added section 3.4 on 2026-11-25, at revision 56; section 16 lists the changes. The first slice of the skeleton of task 11, on the same day at revision 57, changed no signature and found one gap. The maintainer's review of that slice, on the same day, closed the gap with `Protection::has_sample_descriptions()`, kept no raw form of a path on a platform without an exact one, and amended sections 6.1, 6.3, 6.4, 6.9, 6.15, 10.1, 10.2, 11.1 and 12 where the skeleton had found them short; section 16 lists the changes. The maintainer's second review of the slice, on the same day, made the operating system's code text, bounded the cause chain, kept the bytes of a path on Hermit, SOLID and Xous, and bounded a timecode's nominal rate below by 1, and amended sections 6.3, 6.15, 10.2 and 12; section 16 lists the changes. The maintainer's third review of the slice, on the same day, bounded the indexes of a protection's sample descriptions and of its declarations, kept a newer state of a sample description apart from `unknown`, checked an operating system's code and a lossy path's U+FFFD in every record, and stopped the cause chain before it asks for a 33rd cause, and amended sections 6.3, 6.15, 10.2 and 12; section 16 lists the changes. The maintainer's review of revision 57, on 2026-11-26, approved the slice and amended section 6.3 to say that `Declared` can stand without a kept declaration. The second slice, on the same day, changed no signature; the maintainer moved the legacy text encoding option of section 4.3 to plan Phase 3, task 12, and section 16 lists the slice's choices. The maintainer's review of the second slice, on the same day, defined `Unknown` of section 6.3 by a missing state entry, added the rule of waking to section 9.3, and closed the question of the `tokio` feature on WebAssembly and UEFI; section 16 lists the changes. The maintainer's second review of the slice, the same day, let the rule of waking of section 9.3 allow for a poll before the wake, retried `Interrupted` from a length query (section 4.4), and had the image header read when either field of a picture is missing (section 4.3); section 16 lists the changes. The maintainer's third review, the same day, told apart a Tokio file that a dropped future owns from one passed as `&mut file` in the rule of cancellation of section 9.1, and stated the file-name hint of the Tokio `detect_file`; section 16 lists the changes. The third slice of the skeleton, the same day, implements section 12 in two parts; its first part, the strict reader and the form of every model type, adds no rule and records its choices in section 16. The maintainer's review of that part, the same day, chose the flat owner of section 6.12, a field table for exact values, that a report's references resolve, and the reasons of two header states, and amended sections 5.4, 6.2 to 6.4, 6.9, 6.10, 6.12, 6.15, 10.2, 11.2, 11.3 and 12; section 16 lists the changes. The maintainer's second review of that part, the same day, chose that a report's records that state a shortfall agree with its completeness, reduced exact values of at most 10000 digits, an enum held before the version whatever its shape, and no form for `TimecodeLabel`, and amended sections 3.1, 3.3, 5.3, 6.2 to 6.4, 6.9, 6.12, 6.15, 10.2, 11.2, 11.3, 12 and the history of section 16; section 16 lists the changes. The maintainer's third review of that part, the same day, chose that an expected companion that no entry requested rules out complete companions, that the bytes read of a usage cover those of its sources and of a partial report, that a section not requested holds nothing, and that an error's record keeps the first cause of its candidates for every known kind, and amended sections 4.3, 5.1, 5.3, 6.12, 6.15, 10.2, 11.3 and 12; section 16 lists the changes. The maintainer's fourth review of that part, the same day, chose that a reader's refusal of an enum's shape is the reader's error, that a limit of detection stopped detection first and a probe that ended at detection names no other part, that a header state's reason is kept, first or counted, and that an omitted declaration's reason is too, and amended sections 5.1, 5.3, 5.4, 6.3 to 6.6, 6.8, 6.15, 10.2 and 12; section 16 lists the changes. The maintainer's fifth review of that part, the same day, approved the plan at revision 61 and chose that a counter names the part that it stopped first only where it stopped one, while the limit that a reason names, and the limit behind an omitted reference or declaration, names its part, and amended section 5.3; section 16 lists the changes. The maintainer's sixth review of that part, the same day, chose that a counter of an activity that never ran is not exhausted, that no reason names `Diagnostics` and no record pairs it with a part, and that it is exhausted only beside an omitted diagnostic, and amended sections 5.3, 5.5 and 10.2; section 16 lists the changes. The maintainer's seventh review of that part, the same day, chose that a limit which only one activity charges stops only that activity's parts, that a companion refused by a limit names one that can stop it where it stands, and that a result whose companion lookup or prober never ran counts none of their usage, and amended sections 4.5, 5.3, 5.5, 8, 10.2 and 13; section 16 lists the changes. The second part of the third slice, the document, its entries and its writer, the same day, amended section 12 as the maintainer chose before it was written: reading checks each entry as soon as it has read it; section 16 lists the choices. The maintainer's review of that part, on 2026-11-27, amended section 12: an entry held before the document's version fails where the version was read, the writer turns its entries into their iterator only once the results have opened, and an entry holds its records behind pointers. Its second review, the same day, amended section 12: the last index is the limit of the form's numbers, beyond which JSON implementations need not agree on an integer's value. The maintainer approved revision 66 and the skeleton the same day. Tasks 12 and 13, the same day, made the scenarios of section 15 the shipped examples, revised sections 15.1 and 15.10, gave `Language` the display that section 3.3 promises, and amended section 3.3 where the run of the guidelines checklist against the code found it silent; section 16 lists the changes. The maintainer's review of tasks 12 and 13, the same day, revised the examples of sections 15.1 to 15.4, 15.9 and 15.10 and amended sections 11.1 and 14; section 16 lists the changes. Its second review, the same day, revised the example of section 15.4; section 16 lists the changes. The maintainer's third review of the G3.2 proposal, the same day, left a path that the retained-data limit cannot hold out of its entry, and amended sections 5.3 and 6.15; section 16 says so. |
| **Plan** | [Section 8](../plans/plan-init-project.md#8-public-api-design) fixes the principles and the behavior. This document fixes the types, accessors and entry points that carry them. |
| **Fields** | [`docs/guide/fields.md`](../guide/fields.md) is the normative table of every normalized field. Section 6 below gives each of its fields an accessor. |

This specification describes the public surface of the `cc-media-probe` library: what a caller can call, which types come back, and which rules keep that surface compatible from `0.1.0` to `1.0` and beyond. It decides the shape of every type that section 8 of the plan names and of every field that the field guide lists. It does not decide how the library computes a value; the plan and the field guide do that.

On 2026-11-22 the maintainer chose the baseline that this draft follows:

- **Field guide proposals.** The fifteen API proposals of the field guide (findings F1 to F8, F14, F18 and F22 to F26) are specified as written. G2.2 confirmed them as specified.
- **Async sources.** The async positional source trait is poll-based, like `AsyncRead` (section 9.3).
- **Thoroughness.** The builder has no thoroughness option in `0.1.0` (section 4.3).
- **Usage summary.** It is public (section 6.14).
- **Path-based async convenience.** Tokio gets `probe_file` and `detect_file`. They need Tokio's `fs` feature, which the maintainer approved through GS.1 on 2026-11-22 (section 9.2).

At the first review, on the same day, the maintainer made three more choices:

- **Attachments and cover art.** The two options split the attachments by role, and each applies on its own (section 4.3).
- **Companion lookup.** Blocking and async probes have an option each, so a resolver never meets an entry point that cannot call it (section 13).
- **Wide integers in JSON.** A detail integer of 64 bits is always a decimal string (section 12).

At the second review, also on 2026-11-22, the maintainer made three more:

- **Protection.** A stream without `Protection` has been examined in full and declares none. A stream whose structures were not all examined says so (section 6.3).
- **An unresolved codec.** `CodecInformation::codec()` is absent while the description of the first sample is unproven and the candidates name different codecs (section 6.4).
- **Lookup off.** An expected companion is listed only as an external reference; the source table lists requested sources only (section 13).

At the third review, the same day, the maintainer made three more:

- **The stem of a VobSub index.** It comes from the path, or else from the file-name hint. With neither, no request is made, and the companion is listed without a name (section 13).
- **Image headers of attachments.** An attachment's image header is read within the per-stream header limit, and the rest of its data is not kept (section 4.3).
- **The scope of a tag set.** `TagSet::target_scope()` says whether the set describes the whole file, the entities its lists name, or a scope the probe did not establish (section 6.9).

At the fourth review, the same day, the maintainer approved G2.1 for the names of revision 36 of the plan, and made three more choices:

- **A document written as it goes.** `document` gains a writer that takes the entries one at a time, which answers the question that G2.3 had left open (section 12).
- **An outcome that cannot be derived.** `DocumentEntry::from_report` and `from_detection` refuse a record that holds a value of a newer version that decides the outcome, and the refusal takes the outcome that the caller gives (section 12).
- **Detection as a part.** A limit that stops detection is recorded against `Part::Detection` (section 5.3).

At the fifth review, the same day, the maintainer made one more choice:

- **A candidate's check that a limit stopped.** When a limit stops one candidate's validation check while another candidate validates, the report is incomplete: `Completeness::detection()` is `Incomplete`, and the reason names the limit against `Part::Detection` (section 5.3).

On 2026-11-23 the maintainer approved G2.2 for revision 38 of the plan, which this specification follows. While the CLI contract of task 4 was written, the maintainer made one more choice:

- **A source that failed.** A part that a source failure stopped carries the reason `SourceFailed` in the error's partial report, with the source named (section 5.5).

At the sixth review, also on 2026-11-23, the maintainer made four more choices:

- **Ranked candidates.** The candidates of an ambiguous detection are ranked, checked in that order, and the first that validates is used. Only a candidate ranked ahead of it that a limit or an unavailable range left unchecked makes detection incomplete (section 5.1).
- **A full budget.** The fixed-size record keeps the first reason of each part, so an incomplete report always says why (section 5.3).
- **An entry's index.** It is the entry's position in the document, which the document writes (section 12).
- **Trees in JSON.** A tree of chapters or tags is one flat array with a parent position on each node, so the trees add no depth to a document, whose depth the schema fixes for what it defines (section 12).

At the seventh review, also on 2026-11-23, the maintainer made four more choices:

- **A kind of a newer version.** The catch-all of an enum that carries data keeps the value's other members as written and writes them back unchanged, so the version that knows the kind reads its value again (section 12).
- **No null.** The form never writes null, and a member that holds null fails as malformed input wherever it stands (section 12).
- **The primary H.264 set.** It is established only by following the chain from the first picture's slice to the set. A sole candidate gives its values by agreement, without being named primary, and a reference to a set that no candidate has is a damaged stream (section 11.5).
- **A standalone chapter or tag.** It is the flat array of its subtree, the node itself first and without a parent (section 12).

At the eighth review, also on 2026-11-23, the maintainer made four more choices:

- **The headers status.** `Completeness::headers()` keeps whether every stream's header state is final, so `is_complete()` sees the header states. Beside a state of a newer version, it is the verdict of the version that wrote the state (section 5.3).
- **A check that the input's end cut short.** When the input ends inside the check of a candidate ranked ahead of the one used, detection is incomplete, with the reason `TruncatedInput` (section 5.1).
- **References beyond the retained data.** An external reference that the retained-data limit cannot hold is not listed. The record counts it in `omitted_references()`, and the part that found it is incomplete (section 6.12).
- **The stem of a VobSub index.** One rule decides which stems are valid, the same on every platform (section 13).

At the ninth review, also on 2026-11-23, the maintainer made four more choices, and stated one rule while the revision was under way:

- **A catch-all and its enum.** The payload of a catch-all names its enum as a type parameter, as in `UnrecognizedKind<TagValue>`, so it goes back only into the enum that read it (section 1, rule 5; section 3.3).
- **Records in kept members.** A minor version puts a root record only where every reader reads it, so a document that an older version rebuilds has one version throughout (sections 12 and 14).
- **A seekable reader** is the whole input from its byte 0, wherever it stands when it is passed (section 4.1).
- **Bytes needed** is the least length of the input, from its start, that detection needs (section 8).
- **The last known good value.** A property that structures of several versions of a specification state keeps the value of the older one when the newer one is damaged or cut short (section 7).

At the tenth review, also on 2026-11-23, the maintainer made three more choices:

- **Shortfalls of protection.** Discovery records each of them and names the stream, since protection belongs to the stream's declaration (section 6.3).
- **Tag lookups.** Every lookup sees the top level only, since a nested tag is an attribute of its parent (section 6.9).
- **A high dynamic range.** Each coordinate, luminance and light level has its own provenance (section 6.5).

At the eleventh review, also on 2026-11-23, the maintainer made one more choice:

- **A companion that is the primary input.** Only the built-in resolver can find a companion to be an alias of source 0, through the identity of the file that `probe_file` opened. A custom resolver's tokens are compared with those of earlier companions only (section 13).

At the twelfth review, also on 2026-11-23, the maintainer made four more choices:

- **Reasons that disagree.** `is_complete()` reads only the statuses and the record. Reading a report fails as malformed input when its reasons, the record's first reasons and the statuses disagree part by part (section 5.3).
- **Tags of a live stream.** A tag set that a later Tags element of a live Matroska segment replaced stays in `tag_sets()`, marked by `TagSet::is_superseded()`, and no lookup sees it (section 6.9).
- **A codec of a newer version.** It displays the serialized name that the newer version wrote, or else its first raw identifier. "A codec that was not read" is only for an absent codec (section 6.4).
- **A parameter-set track.** The H.264 parameter sets of a track that an `avc1` track links through `avcp` are candidates too, read once a public source describes that track (section 11.5).

At the thirteenth review, also on 2026-11-23, the maintainer made two more choices:

- **Raw codes in hexadecimal.** `RawCodecIdentifier::value()` spells a code by its namespace: a byte code, such as a four-character code, as its bytes in lowercase hexadecimal, a text code as its text, and a coded number in canonical decimal (section 6.4).
- **`IntegerValue` written by its owner.** It has no serialized form of its own; a tag value writes it and checks its bounds (sections 3.3 and 12).

At the fourteenth review, on 2026-11-24, the maintainer made four more choices:

- **`bytes_needed` with a twin.** `Detection::bytes_needed()` beyond 2^53 − 1 is written as `bytes_needed_exact` (sections 8 and 12).
- **Only values that JSON carries.** A non-finite number or a byte string fails as malformed input, in every format and in a catch-all too (section 12).
- **`CodecNamespace::WaveSubformat`** names the `SubFormat` GUID of an extensible WAVE format in `0.1.0` (section 6.4).
- **No detail in a first reason.** Reading refuses a first reason of the record that carries a detail (section 5.3).

At the fifteenth review, also on 2026-11-24, the maintainer made four more choices:

- **The payload of a newer outcome kept.** A `Detection` of a newer outcome and an `ErrorRecord` of a newer kind keep every member that they do not read and write it back, as an entry of a newer outcome does (sections 8, 10.2 and 12).
- **Numbers of arbitrary precision.** The private map in which serde_json's `arbitrary_precision` feature hands over a number reads as the number that a build without the feature reads (section 12).
- **Fixed-size as a probe builds it.** `LimitRecord` is fixed-size as a probe builds it; read back, it keeps the values of a newer version as written (section 5.3).
- **R21 amended.** Exit status 1 also covers a standard output that could not be written (plan section 3, through GS.4; `cli.md` section 5).

At the sixteenth review, also on 2026-11-24, the maintainer made four more choices, two of them for this specification:

- **The private map a number only where no type is known.** A catch-all, a kept member and a member that no type reads take the map of serde_json's `arbitrary_precision` feature as its number; a member of a known type takes it as the object it is, before the version as after it (section 12).
- **The nearest double, stated.** Through the private map the number is the correctly rounded nearest `f64`, which a build without the feature gives only with serde_json's `float_roundtrip` feature (section 12).
- **A deprecated option's warning** goes to standard error in either mode, before anything else (`cli.md` sections 7 and 8.8), and **a minor line's MSRV** is the stable Rust current on the day its release candidate is built, R12 amended through GS.4 (`stability.md` section 7).

At the seventeenth review, also on 2026-11-24, the maintainer made two more choices, one of them for this specification:

- **The private map's name reserved.** No object of a known type, a record, an enum written as an object or a map that a type reads, has a member named `$serde_json::private::Number`; one that has it is malformed input in every build and either order. Where no type is known, the map stays its number (section 12).
- **Deprecation warnings once each,** in the order of the option table, whatever the order or repetition on the command line (`cli.md` section 8.8).

At the eighteenth review, also on 2026-11-24, the maintainer chose for this specification:

- **Members held until the outcome is known.** An entry, a detection and an error record hold a member that they do not read only until their outcome, or the error record's kind, is known, then keep it for an outcome of a newer version and pass it by as it comes for one that this version knows (section 12).

At the nineteenth review, also on 2026-11-24, the maintainer chose for this specification:

- **A number at the root.** At the root of a root record, read alone or nested, the private map that serde_json's `arbitrary_precision` gives for a number, one member `$serde_json::private::Number` with a number's text, is the number it spells, so the root is no object and fails before the version in every build, as it does without the feature (section 12).

At the guidelines checklist of task 6, on 2026-11-25, the maintainer made one choice for this specification, and kept R13's license:

- **`DeriveOutcomeError`.** The error type of the entry constructors, `UnderivableOutcome` until then, is named after the verb-object-error order of the standard library's error types (C-WORD-ORDER; section 12).

## Contents

1. [Principles](#1-principles)
2. [Naming conventions](#2-naming-conventions)
3. [Crate surface](#3-crate-surface)
4. [Entry points, options and limits](#4-entry-points-options-and-limits)
5. [Outcomes and completeness](#5-outcomes-and-completeness)
6. [The report model](#6-the-report-model)
7. [Normalized values](#7-normalized-values)
8. [Detection](#8-detection)
9. [The async surface](#9-the-async-surface)
10. [Errors](#10-errors)
11. [Typed details](#11-typed-details)
12. [Serialization](#12-serialization)
13. [Companion lookup](#13-companion-lookup)
14. [Compatibility](#14-compatibility)
15. [Usage scenarios](#15-usage-scenarios)
16. [Decisions for the gates](#16-decisions-for-the-gates)

## 1. Principles

The nine principles of plan section 8.1 hold. Seven design rules make them concrete:

1. **Accessors only.** Every public struct has private fields. A caller reads it through methods and builds it only through constructors and builders (plan section 8.10).
2. **Absent is `None`.** Every accessor of a value that a file may not state, or that may not be established, returns `Option`. A zero, an empty string or an empty list never stands for "unknown". A list accessor returns a slice. An empty slice means that no such item was found; the completeness record says whether the search was complete (section 5.3).
3. **One meaning per accessor.** A normalized accessor returns exactly the field of the field guide, in its unit, after its precedence. Raw values, observed lower bounds, values beyond the exact range and estimates each have their own place (sections 7 and 11).
4. **Wide types from the start.** Counts, sizes and byte quantities are `u64`. Signed quantities are `i64`. Fractions, rates and times are exact rationals. A later format with a larger value therefore never forces a new return type.
5. **Open sets everywhere.** Every public enum is `#[non_exhaustive]`. Every enum that is serialized has a catch-all variant `Unrecognized`, which keeps the text that a newer version wrote (section 14), in an `UnrecognizedValue<Owner>`. For an enum that carries data, the catch-all holds an `UnrecognizedKind<Owner>`: the kind's name through `as_str()`, and the value's other members as written, which only serialization reads (section 12). `Owner` is the enum itself, as in `StreamKind::Unrecognized(UnrecognizedValue<StreamKind>)`, as the maintainer chose at the ninth review. Only the reader of that enum makes such a payload, and only for a name that the enum does not know, so a payload never carries a name into another enum, where it could name a known value without that value's members. Moving one there does not compile, and matching stays `StreamKind::Unrecognized(value)`.
6. **No fields in variants.** An enum variant carries at most one value: a struct with private fields, or a value that is complete by its nature, such as a tag's text or the catch-all's text. A later release adds data as a new accessor of that struct, never as a new field of a variant.
7. **Enums by reference, with stable names.** The catch-all of rule 5 holds text, so no enum that has one is `Copy`. An accessor therefore returns a stored enum by reference: `&StreamKind`, `Option<&Provenance>`. A pattern matches through the reference without `*` or `&`, as in `matches!(stream.kind(), StreamKind::Audio)` or `Some(Provenance::Declared)`. A value that the library computes rather than stores, such as `Format::family()`, is returned by value. Every enum with a catch-all has `as_str() -> &str`: its serialized name, which is stable, or the text the catch-all keeps.

Indexes into the report's own lists, such as a stream's index, are `usize`. Fields of the typed details keep their coded width (section 11.2).

## 2. Naming conventions

The names follow the Rust API Guidelines and the code rules of the repository (R32, R35).

| Kind | Convention | Examples |
|---|---|---|
| Words | Whole words in American English; no abbreviations, no single letters, also in generic parameters and lifetimes. Proper names of formats, codecs and standards as commonly written. | `identifier`, `information`, `maximum`; `Reader`, `Source`, `'report`; `Matroska`, `H264`, `Bcp47` |
| Getters | The field name, without `get_` (C-GETTER). The name of the field guide where it has one. | `duration()`, `coded_size()`, `sample_rate()` |
| Yes-or-no facts | `is_` or `has_` with `Option<bool>` where the file may not say; plain `bool` only where the answer is always known. | `is_default()`, `has_linked_chapters()`, `is_complete()` |
| Provenance | The field's name with `_provenance`. | `duration_provenance()` |
| Estimates | `estimated_` with the field's name. | `estimated_duration()` |
| Counts | The counted thing with `_count`. | `packet_count()`, `channel_count()` |
| Builder setters | `with_` with the option's name; each consumes and returns the builder. | `with_limits()`, `with_file_name_hint()` |
| Iterators | A named type per method, after the method (C-ITER-TY). | `file_tags()` returns `FileTags<'report>` |
| Detail types | The format or codec's name with `Details`; a part of it adds the part's name. | `MatroskaDetails`, `MatroskaTrackDetails`, `H264Details` |
| Detail accessors | The specification's field name, spelled out in American English (R32, R35); the specification's spelling goes in the rustdoc. | `pic_width_in_mbs_minus1` becomes `picture_width_in_macroblocks_minus_one()` |
| Serialized names | `snake_case` member names; enum values as `snake_case` strings; a detail's `kind` as the lowercase format or codec name. | `"coded_size"`, `"top_field_first"`, `"kind": "matroska"` |
| Stable text of an enum | `as_str()`, the serialized name (rule 7) | `stream.kind().as_str()` is `"video"` |

## 3. Crate surface

### 3.1 Features

| Feature | Default | Adds |
|---|---|---|
| `zlib` | on | Inflating with `miniz_oxide`: Matroska content compression and the compressed movie box of the ISO family. Off, such data has the status "compression unavailable" (section 5.4). |
| `serde` | off | `Serialize` and `Deserialize` for every model type but the seven that section 3.3 lists, and the `document` module (section 12). |
| `tokio` | off | `asynchronous::tokio` (section 9.2). |
| `futures-io` | off | `asynchronous::futures` (section 9.2). |

Features are additive: enabling one never removes or changes an item. The async positional source trait and its entry points need no feature (section 9.3).

### 3.2 Public paths

The crate root holds what most callers need. Everything else lives in modules named after its subject.

| Path | Items |
|---|---|
| `cc_media_probe` | The ten blocking entry points (section 4.1); `Prober`, `Limits`, `Limit`; `MediaReport`, `Stream`, `StreamKind`; `Format`, `Codec`; `Detection`; `Error`, `ErrorKind` |
| `cc_media_probe::model` | Every other type of the report model (section 6) and the value types (section 6.1) |
| `cc_media_probe::completeness` | `Completeness`, `HeaderStatus`, the status and reason types, `LimitRecord` (section 5) |
| `cc_media_probe::diagnostics` | `Diagnostic`, `Severity`, `DiagnosticCode` (section 6.13) |
| `cc_media_probe::details` | `FormatDetails`, `CodecDetails` and the shared detail types; one public submodule per format and per codec, such as `details::flac`, `details::matroska` and `details::h264`, and one for the messages that several codecs give, `details::supplemental`, whose detail types `details` re-exports (section 11) |
| `cc_media_probe::source` | `PositionalSource`; `SourceEntry`, `SourceIdentifier`, `SourceOffset`, `PortablePath`, `RawPath`, `RawPathEncoding` (sections 4.4, 6.3 and 6.15) |
| `cc_media_probe::error` | `ErrorRecord`, `CandidateCheck`, `Observations`, `Reason` (section 10) |
| `cc_media_probe::asynchronous` | `AsyncPositionalSource`, `probe_source`, `detect_source`; the submodules `tokio` and `futures` behind their features (section 9) |
| `cc_media_probe::document` | `Document`, `DocumentEntry`, `EntryOutcome`, `DeriveOutcomeError`, `Generator`, `UsageError`, `SchemaVersion` (`serde` feature; section 12) |
| `cc_media_probe::companion` | From the release that ships lookup: `CompanionLookup`, `AsyncCompanionLookup`, the resolver traits and their types, including `SourceIdentityToken` and `ResolverLimit` (section 13) |

The internal module tree of plan section 7.2 may differ from these paths; the public paths are re-exports. Neither the repository-only entry points nor the fuzzing entry points are ever part of the public surface. The crate exports no macro, so the five macro guidelines of the Rust API Guidelines do not apply ([`api-guidelines-checklist.md`](api-guidelines-checklist.md)); a macro that the library uses inside itself stays private.

### 3.3 Common traits

- Every public type implements `Debug`, with a representation that is never empty (C-DEBUG, C-DEBUG-NONEMPTY).
- Every model type implements `Clone`, `PartialEq`, `Eq` and `Hash`, and so do `Limits`, `Detection`, `ErrorRecord`, `DeriveOutcomeError` and the types of `document`. A floating-point value is stored by its bits (section 6.1), so equality is exact everywhere. `Prober` implements `Clone` only, since it holds a resolver once lookup ships (section 13), and `Error` none of the four, since the `std::io::Error` that it keeps has none.
- **`Copy`**, as the guidelines checklist of task 6 fixed (C-COMMON-TRAITS): the value types that accessors return by value, `Rational`, `Seconds`, `Size`, `TimeRange`, `UtcTime`, `Guid`, `Confidence`, `TimecodeLabel`, `SourceIdentifier` and `SchemaVersion`. No enum is `Copy`: one with a catch-all holds text (rule 7), and one without keeps the room to gain a variant that carries a value (rule 6). No type that holds an enum is `Copy` either, so a `FloatingPointValue`, which holds its width, is returned by reference.
- **`Ord` and `PartialOrd`** where values have one order that a caller can rely on: `Rational` and `Seconds` by value (section 6.1), `UtcTime` by instant, `Confidence` and `SourceIdentifier` by number, and `SchemaVersion` by its major and then its minor version. No other type has them.
- **`Default`** for `Prober` and `Limits`, each with a `new()` that gives the same value (C-CTOR). No type of the report model has it, since a value that no probe made would read as a probe's result, and neither do the option enums, whose defaults belong to their options (section 4.3): the attachments and the cover art share `AttachmentHandling`.
- Every model type, `Prober`, `Limits`, `Detection` and `ErrorRecord` is `Send` and `Sync`. `Error` and `DeriveOutcomeError` are `Send`, `Sync` and `'static`, and implement `std::error::Error` (C-GOOD-ERR).
- **`UnwindSafe` and `RefUnwindSafe`** for every model type, `Prober`, `Limits`, `Detection` and `ErrorRecord`, so that a caller can take them into `std::panic::catch_unwind`, by value or by reference. The compiler gives both traits by what a type holds, and the API comparison of a release refuses a trait that a type lost (plan section 8.10), so a later field must not take them away: `Prober` keeps both when it holds a caller's resolver (section 13; the maintainer's choice at the review of plan revision 279, over a `Prober` that promises neither, and over asking both of every resolver). `Error` has neither, since the `std::io::Error` that it keeps has neither.
- `Display` exists where a single line of text is useful: `Format`, `Codec`, `CodecInformation`, `CodecCandidate`, `Confidence`, `IntegerValue`, `Rational`, `Seconds`, `Size`, `MediaType`, `Language`, `Identifier`, `Profile`, `Level`, `Tier`, `Timecode`, `Guid`, `SourceIdentifier`, `HeaderStatus`, `Completeness`, `DiagnosticCode`, `Error`, `ErrorRecord` and `DeriveOutcomeError`. Display text is for people. It is not part of the stability contract, except where its documentation says so. Stable text comes from `as_str()` (rule 7). The text of an error, the display of `Error`, `ErrorRecord` and `DeriveOutcomeError`, `ErrorRecord::message()` and a diagnostic's `message()`, begins in lowercase unless it begins with a proper name, and ends without punctuation (C-GOOD-ERR), as in `the source failed at byte 1048576` (`cli.md` section 8.6).
- **No bounds on a type's parameters** (C-STRUCT-BOUNDS). `Estimate<Value>`, `StoredValue<Value>`, the payloads of the catch-alls, the iterators of the tag lookups and the async handles declare none; each implementation carries the bounds it needs, as the derived traits do.
- **No `Deref` and no operators** (C-DEREF, C-OVERLOAD). No type implements `Deref` or `DerefMut`, and none overloads an operator of `std::ops`; a value is read through its accessors.
- With the `serde` feature, every model type implements `Serialize` and `Deserialize` (C-SERDE), except the seven below. This list is the only one: section 3.1 and section 12 refer to it. Six have no form of their own, because what holds them writes them, and one because no record holds it:
  - `PortablePath`, written as its display string with its flag and raw form beside it;
  - `IntegerValue`, which a tag value writes as `integer`, or beyond 2^53 − 1 in magnitude as the twin `integer_exact`, and reads back only from −2^63 to 2^64 − 1, as the maintainer chose at the thirteenth review. A form of its own would let a value outside both `i64` and `u64` in, which neither `to_i64()` nor `to_u64()` returns;
  - `DocumentEntry`, written with its position in the document as its `index`;
  - `UnrecognizedValue`, `UnrecognizedKind` and `UnrecognizedDetails`, the payloads of the catch-alls of a string enum, of an enum that carries data and of a typed detail (section 1, rule 5). Their enum writes the text, or the kind and the kept members, as its own value. A payload read on its own could hold a name that its enum knows, such as `error` for an `EntryOutcome`, and the enum would then write a value that no reader takes. So a payload comes only from reading its enum, as the type parameter that binds it to the enum promises;
  - `TimecodeLabel`, which `Timecode::label()` computes from a `Timecode`, whose form holds what the label needs, and which no record holds. As the maintainer chose at the second review of the third slice's first part, which found it without either trait, it gains no form, since a label read alone could not check its frames against a rate that it lacks.

  None of the seven implements the two traits. A `Chapter` or `Tag` alone implements both, as the flat array of its subtree (section 12). The options of a `Prober`, `Limits`, `AttachmentHandling` and `SectionRequest`, are not model types and have no form either, nor does `DeriveOutcomeError`, a refusal that stays with the caller who builds the entry. Every root record, and every type of `document` but `DocumentEntry`, has its form, as the run of the guidelines checklist against the code confirmed on 2026-11-27 (section 16).
- **Every entry point reads by the same rules.** A type that implements `Deserialize` follows every rule of section 12 that it follows inside a root record, whether it is read alone, such as a bare `Rational`, or as part of a report, as the thirteenth review asked: a member that holds null, a map that names a member twice and a record written as an array fail at both entry points. Only the version error is for root records alone, since no other type carries a version. Every check that needs only the type's own members runs at both entry points too, as the fifteenth review asked: a bare `Candidate` keeps its confidence within 100, a bare `Reason` holds the members of its kind (section 5.5), and a bare `Completeness` agrees with its record (section 5.3), as they do inside a detection and a report. A check that needs more than the value runs where the value is held: a stream's index against its position, and the headers status against the streams. A type has no other way in, as the nineteenth review asked: no inherent `deserialize` or `serialize` stands beside the two traits, such as Serde's derive gives a type with `serde(remote = "Self")`, through which the review read `Generator::deserialize` of the positional array `["catalog", "1"]`. A value that one of Serde's own value deserializers gives in place of a read under way, a map, a sequence, a string or a number, is read alone from that value, so a `Chapter` reads its flat array from `SeqDeserializer`, and no sequence passes for a read under way, where the review read `["unused", {"name": "catalog", "version": "1"}]` as a generator and refused `[{"titles": []}]` as a chapter (section 12).
- No operation on a tree of the report recurses on its depth. Dropping, cloning, comparing, hashing and `Debug` walk a tree of chapters or tags with an explicit stack, and so does its serialized form (plan section 7.6). A document can hold a tree of any depth (section 12), so no input can exhaust the stack. The scenarios of sections 15.4 and 15.5, which become shipped examples, print their trees with a stack of their own for the same reason.

### 3.4 Documentation

The guidelines checklist of task 6 fixed these rules for the rustdoc of every public item, which plan section 10 requires with an example and `missing_docs` denies without one:

- **The crate's front page** gives the overview, the quick start of plan section 9.7, the features of section 3.1 and links to the guides (C-CRATE-DOC).
- **An example for every public item,** within reason: one example may serve a type and its accessors, and a link to an example elsewhere may serve an item that only that example uses (C-EXAMPLE). An example that calls a probe function is compile-only until the format phases (plan Phase 2, task 12).
- **Errors with `?`.** An example, a scenario of section 15 and a program of `examples/` returns a `Result` and passes every error on with `?`, and never calls `unwrap` or `expect` (C-QUESTION-MARK), which the workspace lints deny in examples as in the library. A rustdoc example hides its `fn main` with `#`.
- **"Errors" and "Panics".** Every function that returns a `Result` lists its errors under "Errors": the kinds of section 5.1 for `probe_*`, and the source failure alone for `detect_*`. No function of the library panics (plan section 7.6). The one panic is Tokio's own, outside a runtime, which the two path functions of section 9.2 state under "Panics". No function is `unsafe` (R15), so none has a "Safety" section (C-FAILURE).
- **Links.** Prose names a type, a method or a module through an intra-doc link, which the documentation build checks with warnings denied (C-LINK).
- **Nothing hidden that a caller needs, nothing shown that a caller cannot use.** The repository-only and fuzzing entry points are not compiled into a published build (section 3.2), so the rustdoc never shows them, and an implementation that only the library uses stays private rather than `#[doc(hidden)]` (C-HIDDEN).

## 4. Entry points, options and limits

### 4.1 Blocking functions

Ten functions at the crate root probe or detect with the default options. Each has the same method on `Prober` (section 4.2).

| Function | Input | Notes |
|---|---|---|
| `probe_file(path: impl AsRef<Path>) -> Result<MediaReport, Error>` | A path | Opens only that file (R18). Its final component is the file-name hint unless the builder sets one. A file that cannot be opened is the error of kind `SourceFailed`. |
| `probe_reader<Reader: Read + Seek>(reader: Reader) -> Result<MediaReport, Error>` | Any `Read + Seek` | Taken by value (C-RW-VALUE); pass `&mut reader` to keep it. The input is the reader from its byte 0, wherever it stands (below). |
| `probe_stream<Reader: Read>(reader: Reader) -> Result<MediaReport, Error>` | Any `Read`, forward only | The sliding window of D9. Standard input uses this. The input starts where the reader stands. |
| `probe_bytes(bytes: &[u8]) -> Result<MediaReport, Error>` | In-memory data | The report owns copies of what it keeps; it does not borrow `bytes`. |
| `probe_source<Source: PositionalSource>(source: Source) -> Result<MediaReport, Error>` | The caller's own positional source | Section 4.4. |
| `detect_file`, `detect_reader`, `detect_stream`, `detect_bytes`, `detect_source` | The same five inputs | Return `Result<Detection, Error>` (section 8). The only error is a source failure. |

A report never borrows its input: `MediaReport` is `'static`. No function panics on any input (plan section 7.6).

Every entry point that takes a reader or a source takes it by value, and each also takes a mutable reference to one, since the standard library implements `Read` and `Seek` for `&mut Reader`, the library implements its source traits for `&mut Source` (sections 4.4 and 9.3), and Tokio and futures-io implement their `AsyncRead` and `AsyncSeek` for `&mut Reader` where `Reader: Unpin`. So a caller who keeps the reader or the source passes `&mut` of it, and the rustdoc of each such function says so (C-RW-VALUE).

**Where the input starts.** As the maintainer chose at the ninth review:

- **A seekable reader** is the whole input, from its byte 0, wherever it stands when it is passed. So a `Cursor` at byte 100, or a file of which the caller has already read a few bytes, gives the same report as the same reader at byte 0. Detection and probing seek to positions from byte 0, and the pinned prefix starts there. Every offset of the primary input in the report is such a position. The offsets of a companion count from that companion's own start, and a logical offset from the start of the stream that several files form (section 6.3). `size()` is the reader's length, where it lies within the exact range of section 7. That is all the guarantee says. A reader is not a path, so it has no file-name hint unless the builder sets one, and the built-in resolver has no folder to look in (section 13). The report of `probe_file` for the same bytes can therefore differ in what a hint or a companion decides. As the tenth review asked, the guarantee covers only where the input starts.
- **A forward-only reader** starts where it stands, since it cannot go back. Its offsets count from there, and its length is unknown.
- **A positional source** (section 4.4) and the bytes of `probe_bytes` start at their own position 0.
- **Afterwards.** The position of a seekable reader passed as `&mut reader` is unspecified, so a caller who uses it again seeks first. A forward-only reader is left after exactly the bytes read from it, which the primary input's entry in the source table counts (`SourceEntry::bytes_read()`, section 6.15), since every byte it delivers is counted (plan section 7.5).
- **An embedded range,** such as a file stored inside another, is probed through a positional source that serves that range from its own position 0.

The same holds for the async readers of section 9.

### 4.2 The `Prober` builder

`Prober` carries the options. It is built once and used for any number of probes, from any number of threads.

```rust
use cc_media_probe::{Limits, Prober};
use cc_media_probe::model::AttachmentHandling;

let prober = Prober::new()
    .with_limits(Limits::default().with_bytes_read(16 * 1024 * 1024))
    .with_attachments(AttachmentHandling::WithData);
let report = prober.probe_file("movie.mkv")?;
```

- `Prober::new()` and `Prober::default()` give the default options. Every setter consumes the builder and returns it (C-BUILDER). Every option also has a getter with the option's name.
- The probing methods take `&self`: `probe_file`, `probe_reader`, `probe_stream`, `probe_bytes`, `probe_source`, and the five `detect_*` methods, with the signatures of section 4.1.
- The async methods are reached through three borrowing handles: `prober.tokio()`, `prober.futures()` and `prober.asynchronous()` (section 9). The first two exist only with their features. Adding them is additive.
- `Prober` is `Clone`, `Send`, `Sync`, `UnwindSafe` and `RefUnwindSafe` (section 3.3).

### 4.3 Options

| Option | Type | Default | Effect |
|---|---|---|---|
| Format hint | `Format` | none | Orders the candidates that the bytes allow, ahead of the file-name hint. It never overrides a conclusive signature and never selects a prober for bytes that matched nothing: with no candidate it gives the "hint only" outcome (plan section 8.6). |
| File-name hint | `OsString`, set from any `impl Into<OsString>` | none; the path's final component for `probe_file` | Orders candidates as plan section 8.6 says. The name is never opened. |
| Limits | `Limits` | `Limits::default()` | Section 4.5. |
| Tags | `SectionRequest`: `Read` or `Skip` | `Read` | `Skip` leaves the tags section "not requested" (section 5.3). Skipped Matroska and WebM tags supply no stream statistics (section 6.9). |
| Chapters | `SectionRequest` | `Read` | As tags. |
| Attachments | `AttachmentHandling`: `Skip`, `MetadataOnly` or `WithData` | `MetadataOnly` | Every attachment whose role is not cover art. `Skip` leaves them out. `WithData` keeps their payloads within the retained-payload limit. |
| Cover art | `AttachmentHandling` | `MetadataOnly` | Every attachment whose role is cover art, whatever its carriage (F8), including a picture inside a tag structure while the tags option is `Skip` |
| Legacy text encoding | `TextEncoding` | `Windows1252` (G3.4, D22) | The encoding of text that a format stores without naming one, where the format allows a guess; a format that tries UTF-8 first uses it only for bytes that are not valid UTF-8. Any value can be set. Where text needs it and no in-house decoder reads it, as for `Other` or a kind of a newer version, or its decoder refuses the bytes, the text is absent, its bytes stay in the typed details, and a diagnostic names the encoding (the maintainer's choice at G3.4 on 2026-11-30). A caller names an encoding that no in-house decoder reads through `EncodingName::new`, which every build has, as the review of plan Phase 3, task 12, asked. The setter `with_legacy_text_encoding` and the getter `legacy_text_encoding` came with plan Phase 3, task 12, after G3.4, as the maintainer chose on 2026-11-26; the skeleton left them out, since a new setter is a compatible change. |
| Companion lookup | `CompanionLookup` and `AsyncCompanionLookup` | off | From the release that ships lookup; one option for the blocking entry points and one for the async ones (section 13) |

**Attachments and cover art.** The two options split the attachments by role (F8), and each applies on its own, as the maintainer chose on 2026-11-22. A picture that a tag structure carries, such as an item of the ISO item list or an ID3v2 picture frame, follows the cover-art option even when the tags option is `Skip`. The tags section then stays "not requested". The probe reads the metadata of an attachment whose role is skipped only as far as it needs to learn that role, such as a Matroska attachment's file name. Such an attachment is never listed.

**Data that is not kept.** The data of a skipped attachment, and the data of any attachment under `MetadataOnly`, is never kept. That does not mean it is never read:

- **The image header.** An embedded picture of a listed attachment may leave out its pixel size, its media type or both. When either is missing, the probe reads its image header for what is missing, as field guide section 3.9 requires of each field on its own (plan Phase 4, milestone 4C). It reads only the bytes that the image parser asks for, from the start of the data, and holds at most the per-stream header limit for that attachment, as the maintainer chose on 2026-11-22. Those bytes count toward `BytesRead` and working memory. A header that the limit cuts short leaves the width, height or media type absent, and the attachments section incomplete, with the limit named. The parser reads JPEG, PNG, GIF, BMP and WebP, told apart by their first bytes (plan Phase 4, task 10): the size of a JPEG frame, a PNG image, a GIF's logical screen, a bitmap whose rows may run from the top, and a WebP frame or canvas. The width and the height that it gives have the provenance `Bitstream`, and the media type has `Derived`, since no image states its own (field guide section 3.9); a field that the file declares stays as declared. Its warnings are `attachment.image_header`, for a header that contradicts its format, which then gives its media type alone, `attachment.image_size`, for a size that the format does not allow, a WebP canvas of more than 2^32 − 1 pixels among them, and `attachment.media_type`, for bytes of another of the five formats than the declared one. A JPEG image whose scan states its height gives its width alone, a bitmap of the header before `BITMAPINFOHEADER`, whose layout no approved source gives, its media type alone, and bytes of no format of the five give nothing. A bitmap is told from a text that begins with "BM" by the size of its header and by `biPlanes`, which "must be set to 1".
- **The rest of the data.** A seekable source passes over it without reading it.
- **On a forward-only source,** the probe has to read the data and discard it to reach what follows. Those bytes count toward the read allowance like any other (plan section 7.5).
- So a payload that is not kept, but lies before requested metadata, can still use up `BytesRead`. The part that the metadata belongs to then records that limit.

**Completeness of attachments.** The attachments section of the completeness record (section 5.3) covers the requested roles only. It is "not requested" when both options are `Skip`. Otherwise it is complete when both hold:

- every attachment of a requested role was found and listed, with every image header it needed;
- for a role whose option is `WithData`, every embedded payload was kept.

A payload that the retained-payload limit or the read limit stopped leaves that attachment's `data()` absent. It also leaves the section incomplete, with that limit named, so a requested payload that was not kept always makes `is_complete()` false. A skipped role never does.

**A section that was not requested holds nothing.** As the maintainer chose at the third review of the third slice's first part, which read a tag set beside tags "not requested", and an edition and an attachment beside chapters and attachments alike, reading refuses a report whose tags, chapters or attachments are "not requested" while `tag_sets()`, `chapter_editions()` or `attachments()` holds anything. Each section is held to its own list, so cover art requested on its own still stands beside tags that were skipped, as the paragraph on attachments and cover art says. A section that does not apply to the format, and a status of a newer version, are not checked; the format phases fix what "not applicable" leaves.

The plan's list of builder options names a "thoroughness level" without defining one. On 2026-11-22 the maintainer chose to leave it out of `0.1.0`: each format phase fixes the bounded work it does, and the limits tune it. A release can add the option when a format needs an opt-in deeper scan. A new setter is a compatible change. The scan windows of transport and program streams are no such option but two limits (section 4.5), as the maintainer chose at the review of plan revision 265.

The tags and chapters options are new in this specification. Plan section 8.3 lets a section be "not requested", which only an option can cause; the plan's list of options names only the attachments for that. G2.2 confirmed them on 2026-11-23.

### 4.4 Custom blocking sources

A source that is neither a file nor a reader, such as ranges of a remote object, implements one trait. It is kept minimal, because callers implement it (plan section 8.10).

```rust
pub trait PositionalSource {
    /// Reads at most `buffer.len()` bytes starting at `position`. Returns 0 for an empty buffer, and for a nonempty
    /// one only at or past the end. The library never asks for zero bytes.
    fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> std::io::Result<usize>;

    /// The total length, or `None` when the source does not know it.
    fn length(&mut self) -> std::io::Result<Option<u64>>;
}
```

- A short read is allowed. The library asks again for the rest.
- `ErrorKind::Interrupted` is retried, from a read as the standard library's `read_exact` retries it, and from `length()` alike, as the maintainer chose on 2026-11-26.
- Any other error ends the probe with the error of kind `SourceFailed`, which keeps it as its cause (R19), and the library asks the source nothing more. The one exception is a read of detection's: where the bytes that the library holds after the failure, those that the source delivered before it and that detection's store, the cache's blocks or a forward-only source's pinned prefix still hold, already decide every rule of detection, so that none waits for the bytes that the read failed to give, detection's outcome stands, as a validation check's does, which asks for no byte past one that decides it (`docs/design/detection.md` section 5.1; R19 through GS.4 at G3.6, on 2026-12-09). So `OggS` and a version byte of 1, which rule every entry out, give `UnknownFormat` through a forward-only source that fails after them, as through bytes in memory. A probe goes on from that outcome over the bytes held, as the procedure of section 5.1 gives, and a check of its candidates, or from plan Phase 5 its walk, that needs a byte that the library does not hold ends the probe with that failure, as the maintainer chose at the review of G3.6's items on 2026-12-09. Since the source is asked nothing more, the cache's blocks then hold the only copy of their bytes: a buffer that a read of the probe requires and that does not fit beside them takes them back one at a time, the one that holds the fewest bytes first, never one that holds a byte of that read, as the maintainer chose at the second review of those items, the same day. Bytes that the cache reused before the failure are not held. The rustdoc of `ErrorKind::SourceFailed` states the rule, and that of the source traits and of every entry point refers to it.
- **An empty buffer.** A read into an empty buffer returns 0, at any position, and says nothing about the end, as `Read::read` with an empty buffer does. The library never makes such a read: a read that the remaining allowance clamps to zero bytes is not issued (plan section 7.5). So every 0 that the library receives answers a read of at least one byte.
- A source of unknown length has ended only when a read of at least one byte returned no bytes (plan section 7.5). Such a read at position `P` says only that the source ends at or before `P`, since the trait returns 0 for any read at or past the end. The length is `P` exactly when the source also delivered the byte at `P − 1`, or when `P` is 0. As the tenth review asked, a read that returns 0 beyond a gap, such as one at byte 4096 after a prefix of 1,000 bytes, establishes no length: the source can end anywhere between them. `size()` then stays absent, and no total, clean end or proof that nothing follows rests on that read (section 5.2). A length that the source states, through `length()`, is exact without such a read.
- The library implements the trait for `&mut Source` and `Box<Source>` where `Source: PositionalSource + ?Sized`. So a caller can keep the source, or pass a `Box<dyn PositionalSource + Send>`.
- Every read is charged to the shared budget and clamped to the remaining read allowance before it is issued (plan section 7.5).

### 4.5 Limits

`Limits` is `#[non_exhaustive]` and has one counter per row of plan section 7.5. `Limits::new()` and `Limits::default()` hold the proposed defaults, as `Prober::new()` and `Prober::default()` hold the default options (C-CTOR); G3.3 confirms them. Once a default has shipped, a later release raises it only in a minor release and lowers it only to fix a security problem (`stability.md` section 4.3, the maintainer's choice on 2026-11-24). Each counter has a getter (`bytes_read()`) and a setter (`with_bytes_read(value)`). `Limits::get(limit: &Limit) -> Option<u64>` and `Limits::with(limit: &Limit, value: u64) -> Limits` reach a counter by name. `Limit` has a catch-all (rule 5), so `get` returns `None` for a limit that a newer version wrote, and `with` leaves the limits unchanged for it.

| `Limit` | Getter | Unit | Proposed default |
|---|---|---|---|
| `BytesRead` | `bytes_read()` | bytes | 64 MiB |
| `WorkingMemory` | `working_memory()` | bytes | 32 MiB |
| `HeaderBytesPerStream` | `header_bytes_per_stream()` | bytes | 1 MiB |
| `RetainedData` | `retained_data()` | bytes | 16 MiB |
| `RetainedPayloads` | `retained_payloads()` | bytes | 64 MiB |
| `DecompressedOutput` | `decompressed_output()` | bytes | 16 MiB |
| `WorkUnits` | `work_units()` | units | 2,000,000 |
| `NestingDepth` | `nesting_depth()` | levels | 64 |
| `Streams` | `streams()` | declarations | 4,096 |
| `Diagnostics` | `diagnostics()` | diagnostics | 1,000 |
| `CompanionRequests` | `companion_requests()` | requests | 256 |
| `SourcesOpened` | `sources_opened()` | sources | 64 |

The per-stream header limit bounds the bytes held for one header: a stream's codec header, that of a later sample description of its track, one of another form beside it (section 5.4), or the image header of one attachment (section 4.3). Every limit accepts any value from 0 to `u64::MAX`.

`0.3.0` adds two limits, the bytes of a transport or program stream examined from its start and from its end, whose defaults G10.1 confirms (plan section 7.5 and Phase 10; the maintainer's choice at the review of plan revision 265). Each is a new variant of `Limit` with its getter, its setter and its counter of the usage summary, all compatible additions, and a part that one cuts short names it with `LimitExhausted`.

**What a limit can stop.** As the maintainer chose at the seventh review of the third slice's first part, which read `CompanionRequests` paired with the tags and `Streams` with detection, a limit that only the prober or companion lookup charges stops only some parts (section 5.3). `Streams` stops discovery, and, where it ends a chain of links, what the links after them hold, the tags, the chapters and the attachments, with the timing, the total duration. `HeaderBytesPerStream` stops the headers; discovery, where it cut the header of a later sample description of a track (section 5.4; the review of plan revision 247, which read that reason of discovery dropped by the recorder and refused by the reader), one of another form in the probed file, or the first frame of a type-1 DV stream, which stops discovery before the headers (section 5.3; the review of plan revision 281); the companions, where it cut a header that lies in one of them: one of another form (section 5.4; the review of plan revision 278, which read that reason refused), or a stream's only one, as a DVD stream's in its object file, which stops the headers first (section 5.4; the review of plan revision 279); the tags, the chapters and the attachments of a comment header; and the timing that a codec's header would have proven. Where one cut stops two parts, the first of the two is `first_stopped()` only for a limit that had stopped no part before (section 5.3; the review of plan revision 282). Neither stops detection, and `Streams` stops neither the companions nor the headers, which are those of the streams kept (the review of plan revision 269, which read such reports of later phases refused). `Streams` stops a part by refusing a stream's declaration, which discovery then lacks, so that `first_stopped()` gives discovery for it and no other part, and no report has a part that it stopped beside complete discovery (the review of plan revision 270). Nothing else exhausts it, so `exhausted(&Limit::Streams)` is true only beside that `first_stopped()`, where another limit can be exhausted and have stopped no part (section 5.3; the review of plan revision 281). Beside a part of a newer version, which `first_stopped()` can give for it, discovery lacks the declaration all the same, so that an exhausted stream limit always has a reason of discovery without a stream (section 5.3; the review of plan revision 282). Each declaration that it refuses is counted, so that `omitted_declarations()` is above 0 beside it (the review of plan revision 283). `RetainedPayloads` stops the attachments, and `CompanionRequests` and `SourcesOpened` the companions. Every other limit can stop any part, except `Diagnostics`, which stops none. Reading checks this wherever a limit stands against a part: in the record's `first_stopped()`, in every `PartReason`, in the reason of a header state of this version, which stands against the headers, in a candidate's cause and a detection's `insufficient_reason()`, which stand against detection, and in a source entry's reason, which stands against the companions (section 13). A limit or a part of a newer version is not checked. The same `Limit` enum names the counters of the usage summary (section 6.14), the fixed-size record (section 5.3) and the reasons (section 5.5).

## 5. Outcomes and completeness

### 5.1 The ordered procedure

One procedure decides between an error and a report; the first rule that applies wins (plan section 8.3). Each ending maps to one `ErrorKind`, or to `Ok`.

**A failure that detection's outcome survives.** A source's failure ends the probe with `SourceFailed`, save the one exception of section 4.4: a read of detection's after which the bytes that the library holds decide every rule. Detection's outcome then stands, and the procedure goes on from it over those bytes, asking the source nothing more, as the second review of G3.6's items asked of this section, which sent every failure to `SourceFailed`. So `OggS` and a version byte of 1 from a forward-only source that fails after them give `UnknownFormat`, as bytes in memory do, and AMR's magic `#!AMR` and a line feed give `UnsupportedFormat`, since a detect-only candidate has no check. A validation check, or from plan Phase 5 the walk, that needs a byte that the library does not hold ends the probe there with `SourceFailed`, whose cause is the error of that read, the one that failed first, after the checks that finished before it, whose causes the record keeps ahead of it (section 5.3).

```mermaid
flowchart TD
  START(["probe_*"]) --> S1{"Did any source fail<br/>with an I/O error?"}
  S1 -->|yes| SV{"A read of detection's, after which<br/>the bytes held decide every rule?"}
  SV -->|no| EIO["ErrorKind::SourceFailed"]
  SV -->|"yes: its outcome stands, and<br/>the source is asked nothing more"| S2
  S1 -->|no| S2{"Detection outcome"}
  S2 -->|"after such a failure,<br/>a check lacks a byte"| EIO
  S2 -->|"unknown, hint only,<br/>every candidate rejected"| EUNK["ErrorKind::UnknownFormat"]
  S2 -->|"insufficient data, or none validated<br/>and at least one not checkable"| ENDET["ErrorKind::FormatNotDetermined"]
  S2 -->|"detect-only format, or a family<br/>whose walker needs the type"| WAIT{"An entry with a check waits<br/>at a limit or the pinned prefix?"}
  WAIT -->|yes| ENDET
  WAIT -->|no| EUNS["ErrorKind::UnsupportedFormat"]
  S2 -->|"identified, validated candidate,<br/>or a family with an independent walker"| S3{"The prober"}
  S3 -->|"all stream information<br/>behind a disabled feature"| EFEAT["ErrorKind::FeatureDisabled"]
  S3 -->|"stopped before the<br/>stream inventory"| EINV["ErrorKind::NoStreamInventory"]
  S3 -->|"inventory reached"| OK(["Ok(MediaReport)"])
  S3 -->|"after such a failure,<br/>the walk lacks a byte"| EWALK["ErrorKind::SourceFailed"]
```

| Ending | Result | What it carries |
|---|---|---|
| A source failed, save a read of detection's after which the bytes held decide every rule; or, after such a read, a validation check or the walk needed a byte that the library does not hold | `ErrorKind::SourceFailed` | The `std::io::Error` of the read that failed as its source; the source's identifier; the partial report or observations, the causes of the checks that finished before it among them (R19) |
| Nothing matched, a hint only, or every candidate rejected, with no entry with a check waiting at a limit or the pinned prefix | `ErrorKind::UnknownFormat` | The hint, or the rejected candidates, each at the confidence at which detection matched it |
| Too few bytes to decide | `ErrorKind::FormatNotDetermined` | `reason()` says whether the input ended (`TruncatedInput`) or names the limit that was reached, with the record naming `Part::Detection` as the part that limit stopped (section 5.3). Where only the pinned prefix of a forward-only source kept detection's rules, there is no `reason()`, and the candidates are every entry and family whose rule waits there, each `NotCheckable` at the confidence 50 with `RangeUnavailable`, detect-only ones included, since the cause is detection's own; the record names it as the first reason of detection (G3.5; `detection.md` section 5.6) |
| No candidate validated and at least one could not be checked, whether or not others were rejected | `ErrorKind::FormatNotDetermined` | The candidates that were not rejected, each in the state `NotCheckable` with its own cause (plan section 8.3): `RangeUnavailable` for bytes outside the readable range, `TruncatedInput` for a check that the input's end cut short, or the limit by name; a candidate without a check has no reason, and its format's `support()` is detect-only. Each candidate keeps the confidence at which detection matched it, whatever stopped its check, and an entry with a check that a limit or the pinned prefix keeps waiting joins them, at the confidence 50 with its cause (G3.5; `detection.md` sections 4 and 5.5). Each candidate carries its own cause, so the error's `reason()` is absent. Neither an end of the input nor a limit needs to have occurred; where a limit stopped a check, the record names `Part::Detection` as the part it stopped. |
| A detect-only format, or a family whose walker depends on the specific type | `ErrorKind::UnsupportedFormat` | The format or family (R20) |
| The same, beside an entry with a check that a limit or the pinned prefix keeps waiting, which could still have been used | `ErrorKind::FormatNotDetermined` | The waiting entry `NotCheckable` at the confidence 50 with its cause, and the identified format or family `NotCheckable` without one, in the rank below; no `reason()` (G3.5; `detection.md` section 5.5) |
| All stream information behind a disabled feature | `ErrorKind::FeatureDisabled` | The feature, through the reason `FeatureDisabled` that names it, and the format; and, as for a probe stopped before the stream inventory, the observations made so far and where reading stopped (plan Phase 3, task 14) |
| The probe stopped before the stream inventory | `ErrorKind::NoStreamInventory` | The format, the reason, and the observations made so far, such as the track identifiers and raw ticks of an ISO media segment (R20) |
| The stream inventory was reached | `Ok(MediaReport)` | Diagnostics and completeness; nothing short of a source failure turns it into an error |

**The rank of the candidates.** As the maintainer chose at the sixth review, the candidates of an ambiguous detection are ranked, so no two of them tie:

1. a higher confidence first;
2. then the format that the format hint names (section 4.3);
3. then the format that the file-name hint names;
4. then the order of the release's detection inventory (`formats.md`, plan section 4.4), at which alone a family comes after every entry, the ISO family before the RIFF family, while the hints of steps 2 and 3 rank a family as they rank an entry, so that `Detection::candidates()` and `ErrorRecord::candidates()` give one order (G3.5; `detection.md` section 9).

Each candidate is a different format, so the rank decides between formats and every pair differs at the fourth step at the latest. Reading refuses a list that names a format twice, in a `Detection` and in an `ErrorRecord`, as the fifteenth review asked: two copies of one format would tie on every step and name one possible format. As the third review of the third slice's first part asked, which read rejected candidates of the confidences 10 and then 90 in an `ErrorRecord`, and an outranked candidate ahead of the validated one, reading also refuses there a confidence that rises, as a `Detection` refuses it, and an order that no checks in the rank below give: one candidate validated at most, the candidates ahead of it rejected or not checkable, and those behind it outranked. A candidate of a state of a newer version may have validated, so an outranked one may follow it, as long as no candidate of a known check stands between them: the fourth review of that part read a newer state, an outranked candidate and a validated one, and a newer state, a rejected candidate and an outranked one, which a probe that stops at its first winner never gives, so reading refuses both. That review also read an unsupported Matroska file whose one validated candidate was MP4, so an error's `format()` is the format of the candidate that validated, when both are of this version.

The probe checks the candidates in that order and uses the first that validates (plan section 8.3), never the first that has a check: a check that the input's end, a limit or the pinned prefix stopped never validates (G3.5). It does not check the candidates ranked behind that one: their state is `Outranked`, which says that a candidate ranked ahead of them validated, so their check never ran. They neither validated nor were rejected, and nothing stopped them, so they leave detection complete. A candidate ranked ahead of the one used that could not be checked decides whether detection is complete:

- **A limit stopped its check, or its check needs bytes outside the readable range,** such as beyond the pinned prefix of a forward-only source. A full check could have chosen it, so the report is incomplete, with the limit or `RangeUnavailable` named against `Part::Detection` (section 5.3).
- **The input ended inside its check.** The check found no contradiction before the end, so the input may be a file of that format that was cut short, which the report would then misdescribe. As the maintainer chose at the eighth review, the report is incomplete, with `TruncatedInput` named against `Part::Detection`, as a header that the input's end cut short is not final either (section 5.4). No counter stopped the check, so no counter is exhausted. The record keeps the reason as the first reason of detection, and `--strict` exits with 1 (`cli.md` section 6.3).
- **It has no check,** as a detect-only format does. This version can do nothing more for it, so detection stays complete, as it does for a codec whose parser is pending.
- **Detection did not decide it.** An entry whose rule a limit or the pinned prefix kept waiting beside an identification, a validated candidate or the ISO family, and whose highest level could rank it ahead of the candidate used, counts as such a candidate: with a check, detection is incomplete with its cause as the first reason of detection, and `--strict` exits with 1; without one, detection stays complete. An entry that the input's end kept waiting is not listed, since no longer input is there to decide it (G3.5; `detection.md` section 5.5).

A diagnostic lists the candidates that were not used, each with its state: `Rejected` or `NotCheckable` with its cause for one ranked ahead, and `Outranked` for one ranked behind. It is kept within the diagnostics limit, and lists an entry that detection did not decide `NotCheckable` with its cause. `Detection::candidates()` lists the candidates in the same rank (section 8).

**The validation checks** are those of `detection.md` section 10 (G3.5). The Matroska and WebM check reads the EBML header whole, each child inside it and the `DocType` up to its first null octet, then the root's elements past any `Void` element to the `Segment`'s whole element header, its size of any value, and rejects any other element and every ID that RFC 8794, section 5, forbids, as RFC 9559, section 4.2, updates it. The ISO check chains the top-level boxes by their sizes, each header whole, a `largesize` and a `uuid` box's `usertype` included, to the header of a `moov` or `moof` whose end is an offset, or to the input's exact end. The AVI check reads the chunks after the form type past any `JUNK` chunk to an `hdrl` list that holds the `avih` chunk's whole header. Each is bounded by the limits and its structure alone, compares each byte as soon as it holds it, and judges a size field held in part by its least value, the bytes lacked taken as zeros.

### 5.2 Stream inventory

The three classes of plan section 8.3 decide when the inventory is reached: a declared structure that lists the streams, a single-stream file whose primary structure was validated, or the first stream-carrying unit of an observed format. Each format's class and threshold are part of its entry in `formats.md`. The API exposes the class as `MediaReport::inventory_class() -> &InventoryClass`, with the values `Declared`, `SingleStream` and `Observed`. A report can list zero streams when the inventory declares none or when the probe reaches it but stops before identifying the first stream.

**Matroska and WebM.** The declared inventory is reached when the probe accepts the `Tracks` ID and size in the first `Segment` (plan Phase 5, task 13). The header must be correctly placed and give a known size that fits any declared segment bounds. A readable size encoding wider than `EBMLMaxSizeLength` still counts, with the existing warning once per file. A seek reference, an incomplete header, a malformed or unknown size or an overrun is insufficient. A cut before that point gives `ErrorKind::NoStreamInventory`. A cut after it gives `Ok(MediaReport)` with incomplete discovery, even with zero streams if the first `TrackEntry` header was never completed. A fully read `Tracks` missing the required `TrackEntry` gives a warning and incomplete discovery with `DamagedStructure`. An I/O failure still gives `SourceFailed`, with a partial report only after the threshold.

An observed format can also reach its inventory with no unit at all, where its entry says so. An FLV file that ends cleanly after its header reports zero streams, while a program stream without a map needs one elementary-stream packet (plan section 8.3). A clean end means that the end of the input was observed at the point where the next unit would start, and how it is observed depends on the source (plan section 7.5):

- **Known length.** The end is where the source's known length ends, as for the slice of `probe_bytes`, a file, or a positional source that states its length. No further read is needed. A header-only FLV file therefore gives its zero-stream report even when its last header byte used up the read allowance.
- **Unknown length.** The end is observed only when a read at that point returned no bytes, after the source had delivered the byte before it, so the end lies exactly there (section 4.4). A limit that stops the read at the same byte is not an end. That probe stopped before its inventory, with the error of kind `NoStreamInventory`, which names the limit.

### 5.3 Completeness

`MediaReport::completeness() -> &Completeness` tells what was established, what was not, and why (R23). Every shortfall is recorded against the part it stopped, so none can exist without changing `is_complete()`.

| Accessor | Returns | Values |
|---|---|---|
| `is_complete()` | `bool` | The definition of plan section 8.3, which `--strict` uses. True exactly when no part fell short: every status below is complete, final or not applicable as that definition says, the headers status among them, which says whether every stream's header state is final (below), no status holds a value of a newer version, and the record holds no first reason, which a part of a newer version that fell short also leaves (below). It reads the statuses and the record, which every limit leaves in place, and never depends on `reasons()`, which a full budget can leave empty, or on the streams. Reading a report checks that `reasons()` agrees with them (below). `Display`, the quick start and an entry's outcome (section 12) use this same test. |
| `detection()` | `&DetectionStatus` | `Complete`, `Incomplete` (below) |
| `discovery()` | `&DiscoveryStatus` | `Complete`, `Incomplete` |
| `headers()` | `&HeadersStatus` | `Complete` when every stream's header state is final, as in a report of no streams; `Incomplete` when one is not (below) |
| `tags()`, `chapters()`, `attachments()` | `&SectionStatus` | `Complete` (including proven empty), `Incomplete`, `NotRequested`, `NotApplicable` |
| `timing()` | `&TimingStatus` | `Established`, `NotAvailableByDesign`, `CutShort`, `NotApplicable` |
| `companions()` | `&CompanionStatus` | `NotApplicable`, `Complete`, `NotEnabled`, `CutShort` |
| `reasons()` | `&[PartReason]` | Each with `part() -> &Part`, `stream() -> Option<usize>` for a stream's headers, and for discovery where a reported stream's declaration fell short, as when its protection was not established or one of its content encodings was cut short (section 6.3), or an external reference that it owns was not kept (section 6.12), or a sample description that it uses after the first sample's, or a header of another form in the probed file, was not read whole (section 5.4), and for the companions where a header of that stream lies in one that was opened, and fell short there (section 5.4), `source_identifier() -> Option<SourceIdentifier>` for a companion's request, a header whose search ended in a companion or a source that failed, which names its entry in the source table (section 6.15), and `reason() -> &Reason` (section 5.5). Kept within the retained-data limit, in the order recorded; the record keeps the first reason of each part whatever the limits (below). |
| `record()` | `&LimitRecord` | The fixed-size record below |

Each status is a stored enum with a catch-all, so its getter returns it by reference (section 1, rule 7), as `matches!(report.completeness().chapters(), SectionStatus::Complete)` in section 15.5 shows.

**A reason of discovery tells whether streams may be missing.** One that names a stream concerns that stream alone, which the report holds, and never means that a stream is missing. One that names no stream says that streams may be missing. Where one cut does both, as an input that ends inside a track's declaration with more tracks to come, discovery has both reasons.

| What discovery lacks | Its reason |
|---|---|
| Streams that the report may lack: declarations that were cut off or refused, a part of the input that was not examined, a program's map that was not read whole (section 6.11), or the audio inside a type-1 DV stream of an AVI file, which only the stream's first frame shows (plan Phase 7, task 11) | Names no stream, and never the one that would have led to them, as the DV stream, which is reported |
| Something of a reported stream: an identity that its declaration lacks or stores damaged, that another stream has too or by which no packet can name the stream (section 11.4; plan section 7.4), a track flag with a value that it cannot have (section 11.4), its protection (section 6.3), the header of a later sample description or one of another form in the probed file (section 5.4), or an external reference that it owns and that the report could not keep (section 6.12) | Names that stream |

So a caller who asks only for the inventory reads `reasons()` for a reason of discovery without a stream, and takes a reason that was omitted, `omitted_reasons()` above 0, as one that could be such a reason. A discovery status of a newer version says that streams may be missing too, whatever reasons stand beside it, since it can stand without one (below) and only the version that wrote it knows what it says (the reviews of plan revisions 279 and 280, for G8.1).

**What reading holds of it.** The review of plan revision 281 read three reports that say themselves that streams are missing, each beside a reason of one stream alone, so that such a caller learned of none. Reading refuses them, since the form is frozen at G8.1 and a caller could not tell them from a whole inventory. Each of these needs a reason of discovery that names no stream, which is kept in `reasons()`, is the first reason of discovery, or was counted in `omitted_reasons()` beyond the first reasons that `reasons()` lacks:

- **A declaration that was not kept,** `omitted_declarations()` above 0: the reason is `LimitExhausted` naming the limit that refused it, `Streams`, `RetainedData`, `WorkingMemory` or one of a newer version, or it is of a newer kind, which can stand for any limit.
- **A program whose map was not read whole,** `Incomplete` or `NotFound` (section 6.11): the reason is whatever stopped the map.
- **What the typed details of a format lack** and a probe never leaves out without a reason, as the media type of a Matroska file of audio alone. Section 8 of the JSON guide lists these for each format, with those that a reason of one stream explains (the review of plan revision 309). A reason that was omitted settles no more there than one that is given: two things that no one cause can hide need two of them, and whatever a given reason rules out, one that something else in the report states rules out too (that of revision 310).
- **The stream limit,** `exhausted(&Limit::Streams)`, which refuses declarations and nothing else (section 4.5): `omitted_declarations()` counts at least one, and the reason names `Streams`, or is of a newer kind, as for any declaration that was not kept. A reason of discovery that names `Streams` never names a stream, and discovery has its first reason beside the exhausted limit, whatever part `first_stopped()` gives. The review of plan revision 282 read two reports that a newer version's value had let through: the limit beside a reason of a newer kind that named a stream, and the limit paired with a part of a newer version beside complete discovery. That of revision 283 read the limit beside no omitted declaration.

The same holds of three kinds of reason that speak of the whole input, `EndOfInputNotObserved`, `FurtherSegmentsNotExamined` and `MediaSegmentWithoutInitializationData`: against discovery they name no stream, alone too, since none of them keeps anything of a reported stream from being read (sections 5.4, 6.3 and 6.12). The rules hold beside a discovery status of a newer version as well. Every other reason of a stream reads as before, since nothing in it says that a stream is missing.

**What the first frame of a DV stream shows.** The first frame of a type-1 DV stream holds the stream's own header and alone shows the streams of its audio, by an audio source pack (plan Phase 7, tasks 7 and 11). So whether such a pack was read decides discovery, and how the frame's reading ended decides the headers (the reviews of plan revisions 281 and 282, for G7.2):

| The first frame | Discovery | The headers |
|---|---|---|
| An audio source pack was read | `Complete`, with the streams of the audio embedded in the DV stream. A limit that keeps one of their declarations out, as `Streams` does, leaves it `Incomplete`, with the limit named and no stream | As the frame's reading ended: a final state, where the report keeps the header's fields (below), or the cause of a cut or of damage after the pack, which is then a shortfall of the headers alone |
| The input, a limit, damage or a source failure ended its reading before such a pack | `Incomplete`: that cause, without a stream, since the audio may be missing | `Incomplete`: the same cause, with the DV stream, whose state is that of any header that ended so, such as `NotFoundWithinBudget` (section 5.4) |
| It was read as far as this version reads it, and gave no valid audio source pack | `Incomplete`: `UnsupportedStructure`, without a stream | No shortfall where the report keeps the header's fields, since the state is final: `PartiallyParsedByDesign`, or `Identified` with `UnsupportedVersion` for a system that this version does not read. Where it cannot keep them, a shortfall of their own (below) |

- **No frame shows that there is no audio.** The header block's flag `TF1` says that the data of this frame's audio blocks are invalid (SMPTE ST 314, section 4.3.2), and a frame whose audio blocks hold no source pack says nothing. A later frame can hold one, which this version does not look for, whatever the options and the limits. So the reason of the third row is a structure that this version does not support, and not damage or a cut, and the details keep the flags. A later version that looks further only completes such a report.
- **A header whose fields the report cannot keep** follows section 5.4 in every row, as the review of plan revision 283 asked ("A header that the report cannot keep"). A frame that was read as far as this version reads it then leaves the stream `PartiallyParsedForLackOfBytes` for the limit that refused the fields, `RetainedData` or `WorkingMemory`, so that the headers are `Incomplete` for that limit, whatever the frame showed of the audio. Beside a frame without a valid pack, discovery and the headers then fall short together, each for its own cause.
- **A pack that was read shows the audio,** whatever its `AUDIO MODE` says of the contents of a channel, which the details keep.
- **A limit that is the cause of both** has its reason against discovery and then against the headers, in the order of the parts, and `first_stopped()` gives discovery for it, the per-stream header limit among them, unless the limit had stopped another part before, as detection or the header of another stream: that part stays the first (the review of plan revision 282).

A raw DV stream follows the same table (plan Phase 12, task 5).

`Part` names what a reason stopped: `Detection`, `Discovery`, `Headers`, `Tags`, `Chapters`, `Attachments`, `Timing` and `Companions`. The header statuses of the streams count as well (section 5.4). `Completeness` does not repeat them; its headers status sums them up. `Display` writes a one-line summary, such as "incomplete: discovery stopped by the stream limit".

**The headers status.** A stream's header state belongs to the stream, and `Completeness` holds no stream. As the maintainer chose at the eighth review, `Completeness` therefore keeps the status of the headers part among its fixed-size data, as it keeps the status of every other part (below):

- **Values.** `HeadersStatus::Complete` when every stream's header state is final (section 5.4), as in a report of no streams, and `Incomplete` when at least one is not. The library sets it as it builds the report. It is fixed-size, so every limit leaves it in place, and `is_complete()` reads it.
- **Reading a report** checks it against the streams. `complete` beside a header state that this version knows and that is not final fails as malformed input. So does `incomplete` while every state is known and final.
- **Beside a headers status of a newer version,** a stream whose header state this version knows and that is not final still records a shortfall of the headers, which the newer status cannot erase, as the fourteenth review found: the record must hold the first reason of the headers, and the entry's outcome is `partial`.
- **Beside a state of a newer version,** either value reads. `HeaderStatus::is_final()` takes such a state as not final, but only the version that wrote it knows, and that version wrote the headers status from it. The status is that version's verdict: `incomplete` gives `partial`, and `complete` gives `ok`. A headers status of a newer version leaves the outcome open, as any status of a newer version does (section 12).

**Reasons, first reasons and statuses agree.** `is_complete()` reads the statuses and the record, and `reasons()` never decides it. A report whose reasons say otherwise would contradict itself, as the twelfth review found: two reports with the same complete statuses and the same empty record, one of which lists a reason of the tags. So, as the maintainer chose at that review, reading a report checks the three against each other, part by part:

- **A reason in `reasons()`** needs a first reason of its part in the record, since the record keeps one for every part that fell short, whatever the limits.
- **A part that this version knows** has a first reason exactly when its status records a shortfall: `Incomplete` for detection, discovery, the headers and the three sections, `CutShort` for the timing, and `NotEnabled` or `CutShort` for the companions. Its other values record none.
- **A part or a status of a newer version.** A part that this version does not know has no status here, so its first reason alone says that it fell short. Beside a status of a newer version, either case reads, since only the version that wrote the status knows whether it records a shortfall, except for the headers beside a known header state that is not final (above).
- **The record agrees with itself,** as the fourteenth review asked: a part that `first_stopped()` names for a limit has its first reason, so a report whose statuses are all complete never says that a limit stopped one of its parts; a reason of the kind `LimitExhausted` that names a limit, in `reasons()` and among the first reasons, names one that `exhausted()` holds; the limits and the parts that this version knows keep their declared order in the record; and a first reason carries no detail, as the maintainer chose, so one with a detail is malformed. Since the fifteenth review the rule of the limit holds for `CompanionLimited` too, which names its limit (section 13), and for an error's own `reason()` (section 10.2). As the fourth review of the third slice's first part asked, which read a declaration omitted beside complete discovery and no exhausted limit, each omitted count stands beside the limit that alone keeps its item from being stored (plan section 7.5): an omitted reason beside `RetainedData` exhausted, an omitted diagnostic beside `Diagnostics` or `RetainedData` exhausted, and an omitted declaration beside the first reason of discovery and `Streams` or `RetainedData` exhausted. A limit of a newer version stands beside any of the four counts as `RetainedData` does, since only its version knows what it keeps from being stored (the review of plan revision 269). As the maintainer chose at the review of plan Phase 3, task 7, which read a stream, a diagnostic and a companion that a probe read whole and dropped uncounted where its own storage did not fit, `WorkingMemory` stands wherever `RetainedData` does in these rules and in those of an omitted reference below: a buffer that the working memory cannot hold, the walk's own or a list of the report, keeps an item from being stored too, and ends the activity with that limit named. And a limit that a reason of detection names, among the first reasons and in `reasons()`, stopped detection first, since detection comes first, so `first_stopped()` names `Part::Detection` for it, as the maintainer chose at that review. As the maintainer chose at the fifth review of that part, which read a report whose parts all completed refused once its diagnostics limit was exhausted and one diagnostic omitted, `first_stopped()` names a part only for a counter that stopped one, so `exhausted()` can hold a counter for which it gives `None`: a counter that only kept a diagnostic or a reason from being stored stopped no part, and neither did one that only kept a path out of a source entry (section 6.15), as the maintainer chose at the third review of the G3.2 proposal, or a reason's detail out of its reason, as the second review of plan Phase 3, task 13, led to (section 16). Beside a diagnostic omitted alone the report can be complete, while a reason is omitted only beside the first reason of a part that fell short for a cause of its own, so that report is partial, as the sixth review noted. As the maintainer chose at that review, which read discovery stopped by the diagnostics limit, `Diagnostics` never names a part, so `first_stopped(&Limit::Diagnostics)` is always `None`, and `exhausted(&Limit::Diagnostics)` is true only beside a diagnostic that the limit kept from being stored, so beside `omitted_diagnostics()` above 0; the retained data can keep one too, so the converse does not hold. And a counter that only the prober or companion lookup charges is not exhausted where that activity never ran: `CompanionRequests` and `SourcesOpened`, which only companion lookup charges (plan section 7.5), beside `companions()` of `NotApplicable` or `NotEnabled`, as that review read the companion requests exhausted beside companions not applicable; a status of a newer version is not checked, and an error holds the same of its probe's activities (section 10.2). A limit that a reason names stopped the reason's part, so `first_stopped()` names a part for it wherever the reason stands: among the first reasons, in `reasons()`, as the reason of a header state of this version or of a source entry, and as an error's `reason()` or a candidate's cause. The converse holds in a `Completeness`, as the review of plan revision 271 asked, which read `Streams` said to have stopped discovery beside the input's end as discovery's only reason, with none omitted: a reason of the part that `first_stopped()` names for a limit names that limit, in `reasons()`, as the part's `first_reason()`, or counted in `omitted_reasons()` beyond the first reasons that `reasons()` lacks or changes, one for each such limit; a reason of a newer kind can stand for any limit that stopped its part, and a header's `CompanionLimited` for none that stopped the headers, since its limit stopped the companions (section 5.4; found while fixing the review of plan revision 283). A record alone, as in an error without a partial report, keeps only first reasons and cannot tell. A header state of a newer version is held to no rule of the record, its limit's counter included, since only its version knows what its reason records (section 5.4), as the sixth review of that part asked to state. So does `RetainedData` or `WorkingMemory` beside an omitted reference, and `Streams`, `RetainedData` or `WorkingMemory` beside an omitted declaration, which stopped the part that found it. As the maintainer chose at the seventh review of that part, which read `CompanionRequests` paired with the tags and a report whose `Streams` the record said had stopped detection, a limit that only the prober or companion lookup charges stops only a part that it can stop, and `Streams` stops discovery first, wherever it stops a part (section 4.5), so `first_stopped()` names such a part for it, and a reason names it only against such a part. And `companions()` of `NotApplicable` or `NotEnabled` stands beside a usage that counts no companion request and no companion source opened (section 6.14), as that review read requests counted beside companions not applicable; a status of a newer version is not checked.
- **One cause, one reason** (the review of plan revision 281, for G14.3 and G15.2). A cause stands against a part once, so `reasons()` holds, or `omitted_reasons()` counts, each combination of part, stream, source, kind, limit and feature once, however often a probe meets it, with the detail that came first. Two streams or two sources are two causes, and two companions that nothing in their reasons tells apart share one (section 13), as two checks of candidates that one limit stopped do. A cause that strikes several parts at once is recorded against each in the order of `Part`, and a limit that it names is paired with the first of them, unless it had stopped another part before, which stays its pair (the review of plan revision 282). This is the writer's rule: a reason that is repeated contradicts nothing, so reading accepts it, but for one of the headers that names a stream whose header state holds a reason, both known to this version. There reading takes the state's own reason once, and once the reason of a limit that then refused the fields (section 5.4, "What reading holds of it"; the review of plan revision 283).
- **The omitted count covers what `reasons()` lacks or changes,** as the fifteenth and sixteenth reviews asked. `reasons()` keeps the reasons in the order recorded, and each one that it does not keep is counted in `omitted_reasons()` (below). So each `first_reason()` that `reasons()` lacks or changes was counted, on its own: one whose part has no reason in `reasons()`, and one whose part's first reason in `reasons()` differs from it in its part, stream, source, kind, limit or feature, since that part's first reason was then not kept; only the detail, which the record drops, may differ. A first reason that was not kept stands nowhere in `reasons()`: the review of plan revision 245 read a first reason of the headers of stream 0 below stream 1's, with one reason omitted, which reading took as omitted and kept at once, so reading now refuses, for every part, a first reason kept below another reason of its part. A part or a reason of a newer version is not compared so, since only its version knows what tells two of them apart. `omitted_reasons()` is at least the number of such first reasons, so when it is 0, the first reason of each part in `reasons()` is that part's `first_reason()`. A reason omitted belongs to a part that fell short, so an `omitted_reasons()` above 0 needs at least one first reason. Both values belong to `LimitRecord`, so it checks that rule itself wherever it is read: alone, in a `Completeness`, and in an `ErrorRecord` without a partial report, where the seventeenth review found it unchecked. The sixteenth review read one reason omitted beside complete statuses and no first reason, which `is_complete()` took as complete, and two parts whose first kept reasons both differed with one reason omitted. The CLI relies on these rules: it prints the record's reason of a part that `reasons()` does not cover, and counts it among the reasons not printed (`cli.md` section 8.4).
- **One omitted reason stands for no more than it can be** (the review of plan revision 282, for G8.1, which read one stand for a program's missing map and for `WorkUnits` that had stopped the timing). `omitted_reasons()` is at least the fewest reasons that give everything which the kept and the first reasons leave open:
  - each first reason that `reasons()` lacks or changes (above);
  - each reason of a source entry or of a header state (sections 5.4 and 6.15);
  - each limit that `first_stopped()` pairs with a part, whose reason names both;
  - from Phase 5, task 10, damage from ambiguous targets and each stream's storage shortfalls for tag statistics (section 6.9). A stream's omitted storage reason can also account for that limit stopping `Tags` first, under the same order rules as a stream's reason of discovery;
  - the stream limit, an omitted declaration and a program's map (above), and an omitted reference, whose reason is the companions' where it is that of a companion which was never requested, and another part's where only another part can have found it (section 6.12; the reviews of plan revisions 285 and 293);
  - each cause for which a companion was never requested, which gives the companions a reason without a source (section 13), as the review of plan revision 283 asked. It read a companion that a resolver had declined beside one that `RetainedData` had refused, whose reference that limit left out too, with the header's reason and one more omitted, where the companions had two: `CompanionLimited` for the refusal and `LimitExhausted` for the reference. Five things state such a cause:
    - the reason of a header state (section 5.4), and a reason of the headers, kept or first, that names no source, whatever the state of its stream holds: `NotAttempted` can have no reason, and a state of a newer version is not checked (the review of plan revision 287, which read such a reason beside no companion that had it and no reference). A state's `CompanionLimited` is a request's where the header's own reason, kept or first, names its source, and, where that reason was not kept, where an entry gives the same one;
    - companions that are `NotEnabled`: `CompanionsNotEnabled`, whatever other reason they have;
    - an expected companion without a name, beside companions that were `CutShort`: `CompanionNameUnavailable`;
    - one with a name that no entry requested, beside such companions: `CompanionLimited`, whose limit the reference does not tell. The record does: a limit that can refuse a companion before its request (section 13), or one of a newer version, is among those that `first_stopped()` pairs with a part, as every limit that a reason names is (the review of plan revision 284). Of several of a newer version it can be any, in whatever order the record has them, so it is one that stopped the companions and that no other reason names, where there is one (that of revision 299, which had such a report refused in one order and taken in the other).

    - `CompanionRequests` or `SourcesOpened` exhausted where no entry can have met it (below): `CompanionLimited` naming that limit. A `LimitExhausted` that names it is not that reason, as the review of plan revision 293 asked, which read one beside no reason omitted.

    For the last four a reason of a newer kind without a source can stand.

  Several of them share a reason only where one reason can be each of them. A header state's reason that names `WorkUnits` is also the one of `WorkUnits` paired with the headers. One reason of discovery, `LimitExhausted` naming `RetainedData` without a stream, can be that of the pair, of a reference that is no companion's, of a declaration and of a program at once. A limit that stopped the timing says nothing of discovery, so it needs a reason of its own. The reason of a companion that `RetainedData` or `WorkingMemory` refused and that of a reference which the same limit left out can each be the one of that limit paired with the companions, but never both, since they are of two kinds.
- **Companion lookup was on or off** (the review of plan revision 286, for G8.1). One option decides it for the whole probe (section 13), so nothing that a probe returns says both. `CompanionsNotEnabled` says that it was off. The reason of any other companion, a reason of any part that names a companion's source, one of the companions that names a stream, whose header lies in one that was opened (section 5.4), a request in the source table, a companion request or a companion source counted in the usage, and one of their two limits exhausted say that it was on, whatever the status of the companions. What a part or a kind of a newer version says of a source, only that version knows (the review of plan revision 299, which read a completeness whose companions had a status of a newer version, with `CompanionsNotEnabled` beside a reason of the tags that named source 1; that of revision 300, which read it beside a `DamagedStructure` of the companions that named stream 0). The review read a `CompanionsNotEnabled` beside a `CompanionNameUnavailable`, and beside a `CompanionLimited` that named `WorkingMemory`. Reading refuses them wherever they stand together: among the first reasons of a record, in a `Completeness`, in a report with its header states, and in an error record with its own reason and everything that its partial report says (section 10.2). The review of plan revision 287 read two more: an error beside a partial report that contradicted it, and a report whose record exhausted `CompanionRequests` while a header state alone said that lookup was off. The companions fell short for the cause of every reason that is a companion's, `NotEnabled` for `CompanionsNotEnabled` and `CutShort` for the others, or, of a newer status, with their first reason. Only a header's reason was held to that before.
- **A refusal for good is the last,** as the maintainer chose at that review. Once `CompanionRequests` or `SourcesOpened` refused a companion before its request, no later one gets past it (section 13). So one of the two at most has such a refusal, among the reasons of the companions and the header states. And after it, in the order recorded (below), stands no refusal by another limit before a request, and no `CompanionNotFound`, `CompanionDeclined` or `CompanionLimited` of a request, unless it is repeated from before. A name that could not be built can follow, since the name comes before every limit, and so can what became of a companion that was opened before. A limit of a newer version is not checked, since that version can check it ahead of the others. Where such a refusal is the companions' first reason, nothing came before it either, so it stands beside no entry for a request that returned no companion, and beside no header with another refusal, though their reasons were only counted (the review of plan revision 287, which read it beside a companion that was not found).
- **A request stands between a refusal that can pass and one for good,** as the maintainer chose at the review of plan revision 287, for G8.1, which found two tests with both and no request. `RetainedData` or `WorkingMemory` refuses a companion only where the counts of the requests and of the sources opened had room (section 13), so one of these two can refuse a later companion only once a request took that room: any request for `CompanionRequests`, and one whose source was opened for `SourcesOpened`. A report and an error record with both refusals therefore have such an entry in the source table, with an identifier above every one that a reason names ahead of the first refusal, since requests take their identifiers in order.
- **The last request opened its source where `SourcesOpened` refuses for good.** That limit refuses once as many sources were opened as it allows, and each request is made only while fewer were (section 13), so the last request is the one that reached it, and no further request follows it, even if the built-in resolver immediately closed the source with `DeclinedAfterOpen`. A report and an error record that say so therefore have a last entry whose source was opened, or no request, where the limit was 0. Apply section 6.14 first. An entry known to have opened its source can spend the final opening even when its reason is of a newer kind. For example, a single `DeclinedAfterOpen` with a newer reason requires `sources_opened()` of 1. Only when the opening remains uncertain must the count exceed the number of known openings. An entry known to have opened no source cannot spend the final opening. The review of plan revision 288 read such an entry beside a usage that counted none, and that of revision 289 found a request after the last source that the limit allows, both for G8.1. A refusal by `CompanionRequests` follows the last request too, since it takes as many as the limit allows. So a last entry that `Failed` was opened beside it, since a source that fails at its opening ends the probe (below; the review of plan revision 293).
- **A refusal for good is told by its limit too.** `CompanionRequests` and `SourcesOpened` are exhausted only where one refused a companion before its request, or where a resolver answered a request with it (section 13), which the request's entry keeps. So where the record has one of them exhausted and no entry can have met it, it refused a companion, though its reason was only counted among the omitted ones, and the rules above hold for it, as does that of its reference (section 6.12). An entry whose reason names another limit, one of a newer version too, did not meet it, while a reason of a newer kind and an outcome of a newer version leave it open (the review of plan revision 292). This was first asked by that of revision 291, for G8.1, which read the same lookup refused with the reason kept and taken with it counted. A reason of the companions of a newer kind can stand for such a refusal, so beside one nothing is taken from the limit alone.
- **Either limit stopped the companions wherever it is exhausted,** since nothing else exhausts it. So each has its `first_stopped()`, and the companions have their first reason and a reason that names the limit, kept, first or counted, whatever part of a newer version met it first, as discovery has for the stream limit. The review of plan revision 292 read `SourcesOpened` exhausted beside complete companions, for G8.1.
- **The requests are answered in their order,** each before the next is made, and the reason of one that gave no companion is recorded with its answer (section 13; the review of plan revision 292, for G8.1). So in the order recorded (below), a reason of the companions for a request follows no reason of any part that names a later source, unless it is repeated from before. And no request gave no companion before the last source that the companions' first reason or one ahead of it names, since its reason would have come first. When a reason of a newer kind, or of a limit of a newer version, was recorded, only that version knows, so neither is checked. The review read the reason of request 2 ahead of that of request 1. Nothing else of lookup comes between a request and its answer, so no limit refused another companion there. The reason of a header that lies in the companion can say so, where it stands ahead of the companions' own (the wider search over the courses of lookup, at the review of plan revision 295).
- **A source that fails ends lookup** (R19; the review of plan revision 293, for G8.1, which read a request after a companion that had failed at its opening). So in the order recorded, no refusal before a request and no reason of a request follows a `SourceFailed` of any part, unless it is repeated from before. And where a `SourceFailed` is the companions' first reason or stands ahead of it, none came before the failure either, since it would have been the first, so no entry and no header gives one, though its reason was only counted (the review of plan revision 294). The source that failed gave no other answer, so no reason of a request names it, whatever outcome its entry has (that of revision 295). A `CompanionLimited` that names a limit of a newer version is not held to its place behind a failure: when a probe of that version checks the limit and what it records as it ends, only that version knows. So one without a source can follow a `SourceFailed` where one for `WorkingMemory` cannot, and is held to its reference alone (section 6.12; the review of revision 300, which found the rule stated for every limit and read for those of this version). What else a probe records as it ends can follow, such as a reference that the report could not keep.
- **The order recorded is that of every part.** `reasons()` holds the reasons of all parts in one order, and one that names a source says that the source was requested before it, whatever its part. So the reason of a header, or of the timing, counts with those of the companions in the rules above and in that of a reference (section 6.12). A part's first reason that `reasons()` holds stands where it stands there, and one that it lacks came before each of its part that it holds. The review of plan revision 293 found the companions' own reasons compared alone, and their first one taken as the first of all: it read a header cut inside source 2 ahead of the reason of request 1, and a companion refused after a header was read out of source 1 whose only reference was that of source 1. In the order of the requests, a reason and a part of a newer version are not taken into account.
- **A limit is paired with the part of the first reason that names it,** in that order, as a probe pairs it when it records the reason. So where a kept reason of another part names the limit ahead of every kept one of the paired part, a reason of the paired part was counted ahead of it, in `omitted_reasons()` with the others, and reading refuses the pair where that part's first reason stands behind the other. Each limit has such a reason of its own: the review of plan revision 295 read one stand for two limits. And since a cause stands against a part once (above), it is another than each that is given: it names no source where none of those does, or a companion that was opened by then, or for discovery a stream, or for the companions a stream and such a source, or it is that of a companion which the limit refused. The stream can be any that the report has, since a second header of one whose first was read whole can have ended in that companion (section 5.4; the review of plan revision 298, for G8.1, which found such a report refused). For the headers it can also be the one that refused the fields of a stream's header (section 5.4), which follows that header's own. Where every such reason is given, or the companion that it would name cannot be among the `sources_opened()`, the part can have no other, and reading refuses the pair (the review of plan revision 296, which read such pairs, and one refused whose second reason of a header was counted). What one limit took no other has: a header loses its fields to one limit, and a request that one limit answered was neither read nor answered by another. So where two limits need such a reason, each needs its own (the review of plan revision 297, which read one header that had lost its fields to two limits). The reason of a header whose companion a limit refused is the companions' here (section 5.4). A completeness that is read alone does not tell of the streams, so there one more of them can have had such a reason ahead of the companions, whose own is given or was counted too. It stands behind the request that it is of, and names a limit that can stop a companion, before its request or after it (section 13; the review of plan revision 299, which read a header of the work units, and one of a request ahead of the answer of the request before). Where the limit stops a companion only once it was requested, as `BytesRead` does, and no reason names a request that it answered, one more was made, ahead of the header, whose own answer stands ahead of the next request. The sources take their numbers in the order of the requests, so there is none ahead of request 1 (that of revision 300, which read a header that ended for the bytes of a companion ahead of the first request). What a limit, a part or a reason of a newer version says of it, only that version knows, but a reason of a newer kind stands where it was recorded, so it is the one by which a limit stopped its part only where it stands ahead of the other part's (the wider search at the review of plan revision 298). The search over the courses of lookup found it, for G8.1 (the review of plan revision 293).
- **One order holds all of it.** The review of plan revision 295, for G8.1, found results in which no two of the rules above contradict each other and all of them together do, as those before it had found others. So reading asks one question of the order. It takes every event that a result tells of: each reason, given or counted, each request and its answer, each companion that a limit refused, the first stop of each limit and the failure of a source. Of each two of which one of these rules says so, it takes which came first. It refuses the result where a chain of them leads back to its start, however long it is, since no probe can then have met them all. A refusal that was only counted, among them, came no earlier than its limit had stopped the part that it is paired with, so it did not follow a failure that had come before that, and it followed whatever the first reason of that part that names the limit stands behind, one of the headers too. The reason that the state of a header holds has a place in the order as well where it was only counted: behind the first of the headers, behind the failure or the request that it is of, and ahead of the reason that then refused the header's fields (the review of plan revision 296, which read a companion refused behind a header that a failed source had ended). So has the answer of a request that nothing but a limit tells: behind the companions' first reason, ahead of the next request and of the failure of a source, with no refusal between the request and it (the review of plan revision 297, which read one behind a failure). A completeness, and the record in it, are held to as much where they are read alone, whatever they leave open: some report can hold them (the review of plan revision 298, which read one in which a companion was limited by a limit of a newer version and failed).
- **Distinct requests need distinct numbers.** A `Completeness` read alone can leave a source unnamed. Several stream headers can share one opened companion (section 5.4). A request that returned no companion needs a different number, even when its answer is counted in `omitted_reasons()`. For example, if both requests must precede request 2, the record is impossible. Before request 3 there is room for both.
- **A request has one ending,** and so has one whose outcome a newer version wrote, though only that version knows it. The review of plan revision 296, for G8.1, read reports in which such an entry had been opened for one rule and was not found for another. So one request gives one answer, a companion that was not found, declined or limited for a reason of this version was not read, and `sources_opened()` counts an entry of a newer outcome by the answer that a reason gives it. For a newer outcome, `CompanionDeclined` alone allows either opening count (section 6.14). Neither was one that an `alias_of()` of an opened entry names, which was open when that one was requested, nor one that is an alias itself, which was found. The probed file can be such an entry too, which then opened or failed. A `reason()` that such an entry holds settles nothing, since only the newer version knows what it says beside its outcome (the review of plan revision 297). What a report needs of a request that it does not name, one of them gave, each for one need alone: the answer for which the state of a header or an error's `reason()` says that a companion was not read, the exhaustion of `CompanionRequests` or `SourcesOpened` where neither refused a companion, and the failure that a `SourceFailed` without a source tells. The answer can be that of a limit of a newer version, which can have stopped the companion at any time, so that it can have been read, and which did not fail (the review of plan revision 298). So one such entry stands for one of the two limits, and the other refused a companion, with its reason and its reference. And the companions have the reason of that answer beside the header's own. Where a known entry gave the same answer behind the end of the header, one of a newer outcome ahead of it can have given it to the header, or a limit refused a companion before (the review of plan revision 297, which found such a report refused). Any entry of a newer outcome can have been the one, wherever it stands: only the order of everything rules one out, and a reason that only a newer version knows says nothing of when the companion that it names was requested (the review of plan revision 298, which found reports refused whose one entry had not been tried). Of a row of requests whose entries say the same, and that nothing else names, the first ones serve whatever the others do, so reading tries no more of each row than there are needs. It looks for a way in which the requests can have ended so, one after another, so that it holds one at a time (the review of plan revision 299, which found 4,096 made at once, in 242 MB for a report of 24 KB). It orders at most 200,000 events for all of them, or 8 tries of a larger report. A report for which that leaves some untried is taken. What holds in every way is asked ahead of them all, so what contradicts it is refused however many ways there are: `omitted_reasons()` counts every reason that a request, a header or a companion has in each of them, whether an entry or a reason of another part names the request, and every one that the order of all that is given needs beside those; `sources_opened()` leaves room for every answer that rules out an opening; it leaves one opened where a header was searched for in a companion, and the bytes for what was read; and the first request that can have been opened for such a header was made ahead of its end (the review of plan revision 300, which read a count that lacked the answer that a header's reason named, and a header that was partly read beside no source opened).
- **Where it is checked.** Every rule above that needs only the completeness is checked wherever a `Completeness` is read, also on its own, as the fifteenth review asked (section 3.3). The rules that need the streams, of the headers status against the header states, are checked by the report that holds both.
- **Records that state a shortfall.** As the maintainer chose at the second review of the third slice's first part, which read a tag set of an incomplete scope and a companion refused by a limit beside a report that `is_complete()` took as complete, a report's statuses agree with every record that this specification ties to one: a tag set whose scope is `Incomplete` stands beside incomplete tags (section 6.9); a companion's entry in the source table says that lookup was on and a request was made, so the companions are `Complete` or `CutShort`, and `CutShort` when a request returned no companion, including either decline, a missing companion or a refusal by a limit (section 13); an expected companion that the report lists rules out `NotApplicable`; and the reason of an entry that names a limit finds its counter among the exhausted limits, as every reason does. A status of a newer version is not checked. A protection that was not examined in full is no such record: an encoding that this version cannot undo leaves it so by design, with no shortfall (section 6.3). As the maintainer chose at the third review of that part, which read a nameless expected companion beside complete companions, an expected companion that no entry requested, since no entry's attempted identity is its identifier and its location (section 6.12), rules out `Complete` too: lookup was off, no name could be built, or a limit refused it before its request (section 13); a nameless one matches no entry. The converse holds since the review of plan revision 284: a report that says that a companion was never requested has an external reference for it, listed or counted (section 6.12). That review also read a tag set of an incomplete scope beside tags of a newer status and no first reason, so a shortfall that one of these records states, an incomplete scope, a request that returned no companion or an expected companion that no entry requested, needs its part's first reason beside a status of a newer version, which cannot erase it, as a known header state that is not final does. The reasons of the entries agree with the completeness too (section 6.15). The fourth review of that part read a protection declaration of the scope `Unread` beside complete discovery, so such a declaration, which records an interruption of the structure that held it, is such a record too: it leaves discovery incomplete (section 6.3). As the maintainer chose at that review, which read a header stopped by the read limit beside no exhausted limit and only the input's end among the reasons of the headers, the reason of a known header state agrees with the record as an entry's does: a limit that it names is exhausted, and it is kept among the reasons of the headers with its stream, is the first reason of the headers, or was counted among the omitted reasons (section 5.4). And, as the maintainer chose there, a report keeps, gives first or counts the reason of discovery that names the limit of an omitted declaration, as it does for an omitted reference; one omitted reason of discovery naming `RetainedData` can stand for both.

A report that breaks one of these fails as malformed input: read on its own, as the partial report of an error record, or inside a document, which then fails as a whole, whatever outcome its entry states. So two reports that read with the same statuses and the same record never differ in `is_complete()`, an entry's outcome or `--strict`, whatever their `reasons()` hold.

**Detection** is a part of its own, as the maintainer chose on 2026-11-22: detection, with the validation checks of the candidates (section 8; plan section 8.3). A limit that stops it is recorded against it, in an error or in a report:

- **A limit that ends detection** gives an error from `probe_*`. With `BytesRead` at 0, for example, `probe_bytes` reads nothing and ends with `ErrorKind::FormatNotDetermined`. `detect_*` returns a `Detection` instead, whose outcome is `InsufficientData` and whose `insufficient_reason()` names the limit (section 8); a detection result has no completeness record. The error's `reason()` names `BytesRead`, `record().exhausted(&Limit::BytesRead)` is true, and `record().first_stopped(&Limit::BytesRead)` is `Some(&Part::Detection)`, since stream discovery never began. Section 15.9 prints such an error.
- **A limit that stops the check of a candidate ranked ahead of the one used** gives a report, once the used candidate's probe reaches its inventory (section 5.1). The candidate that was not checked might have validated and been chosen instead, so the report is incomplete, as the maintainer chose at the fifth review. `detection()` is `Incomplete` whatever the limits. Each such check gives a `PartReason` whose `part()` is `Part::Detection` and whose reason names its limit; `reasons()` holds it within the retained-data limit (below). The record keeps the first of them, whatever the limits, as the first reason of detection: one slot, so when two checks stopped for different reasons, only the first is sure to survive a full budget. `record().first_stopped(&limit)` is `Some(&Part::Detection)` for each counter that stopped a check, since detection comes first. If the same limit stops discovery later, discovery has its own status and reason, and the record still names detection. The diagnostic that lists the other candidates names the one that was not checked, within the diagnostics limit. The nesting depth can do this, when the structure of the candidate ranked first is deeper than the limit and the other's is not.
- **A check that needs bytes outside the readable range** does the same, with the reason `RangeUnavailable` in place of the limit, and no counter in the record.
- **A check that the input's end cut short** does the same too, with the reason `TruncatedInput`, and no counter in the record (section 5.1).

`detection()` is `Complete` when no candidate ranked ahead of the one used was left unchecked by a limit, an unavailable range or the input's end, as in every report whose detection was not ambiguous.

**The fixed-size data.** Two things exist under any limits and are never charged to a counter (plan section 7.5): the status of each part, which `Completeness` holds and its getters above return, and the record. `LimitRecord` holds:

- `exhausted(limit: &Limit) -> bool` for every counter, true for `Diagnostics` only beside `omitted_diagnostics()` above 0, for `Streams` only beside its `first_stopped()`, the first reason of discovery and `omitted_declarations()` above 0 (section 4.5), for `CompanionRequests` and `SourcesOpened` only beside their `first_stopped()` and the first reason of the companions (below), and for a counter of one activity only where that activity can have run (above);
- `first_stopped(limit: &Limit) -> Option<&Part>`, the part that a counter stopped first, or `None` where it stopped none, as a counter that only kept a diagnostic, a reason or a source entry's path from being stored, such as the diagnostics limit beside a report whose parts all completed, as the maintainer chose at the fifth review of the third slice's first part, and always for `Diagnostics`, which stops no part (sixth review); for a counter that only the prober or companion lookup charges, a part that it can stop (section 4.5; seventh review);
- `first_reason(part: &Part) -> Option<&PartReason>`, the first reason recorded against each part, with its kind, limit, feature, stream and source, and without its detail text;
- `omitted_diagnostics() -> u64`, the diagnostics counted but not stored;
- `omitted_declarations() -> u64`, the stream declarations seen but not retained;
- `omitted_reasons() -> u64`, the reasons recorded but not kept in `reasons()`;
- `omitted_references() -> u64`, the external references found but not kept in `MediaReport::external_references()`; above 0 only beside `RetainedData` or `WorkingMemory` exhausted, which `first_stopped()` names a part for, and the first reason of a part that finds references, and, in a completeness, beside that part's reason `LimitExhausted` naming that limit, kept, first or counted among the omitted reasons (section 6.12).

**The fixed-size data of an error.** An error carries a record too, through `Error::record()` (section 10). The statuses are a report's, so as the tenth review asked:

- **An error without a partial report** has no statuses: no report exists whose parts could have one, and nothing reports a status for a part that never started. Its record says what stopped the probe. `first_reason(part)` names the reason of each part that a stop reached, as `Part::Detection` for the error of section 15.9, and is absent for a part that never started. `first_stopped(limit)`, `exhausted(limit)` and the four omitted counts hold as in a report. Where one reason stopped the probe, the error's `reason()` gives it. As the eleventh review asked, the causes can lie elsewhere instead: in the error of kind `FormatNotDetermined` whose candidates did not validate and at least one could not be checked (section 5.1), each candidate carries its own cause, so `reason()` is absent, and a caller reads the causes from `candidates()`, in their rank. The record's first reason of detection is then the cause of the first candidate in that rank that has one, and is absent when none has one, as for candidates without a check. Reading checks it, as the maintainer chose at the third review of the third slice's first part, which read such an error whose candidate was cut short by the input's end beside an empty record, and for every known kind: whenever a candidate has a cause, the first reason of detection is the first such cause in the rank, since the probe checks the candidates before anything else of detection can fall short (section 5.1); an undetermined format of too few bytes has its `reason()` as that first reason; and one whose candidates have no cause has none. A kind of a newer version is not checked. The fourth review of that part read an unknown format whose every candidate was rejected beside a first reason of detection, which section 16 had ruled out for every known kind while reading held only an undetermined format to it. So every known kind whose candidates have no cause, but too few bytes, has no first reason of detection, except a source failure, whose source can fail while detection reads: its first reason of detection is the first cause that struck detection: that of the earliest check that recorded a cause before the failure, whatever the cause, a limit that stopped it, an unavailable range or the input's end, with a limit that it names paired with `Part::Detection`, and `SourceFailed` only where no check recorded a cause, as the third and fourth reviews of plan Phase 3, task 13, asked (section 16). As the maintainer chose at the fourth review of the third slice's first part, which read an undetermined format of too few bytes whose read limit the record said had stopped discovery first, a limit that a candidate's cause or an undetermined format's `reason()` names stopped detection first, and an unknown, undetermined or unsupported format, whose probe ended at detection before discovery began, names no other part in its record: every part of `first_stopped()` and of the first reasons is detection. As the maintainer chose at the seventh review of that part, which read a primary file that could not be opened, so does a source failure before detection found a format, whose probe never ran its prober either (section 10.2). An observed request that returned no companion needs the first reason of the companions, which the record keeps whatever the limits, as that review asked, which read a source failure with a companion not found among its observations beside no first reason (section 6.15).
- **An error that carries a partial report** has that report's `Completeness`, with the status of every part, and the error's record is that report's record. Reading an `ErrorRecord` checks it, and refuses one whose record differs from its partial report's, as the fourteenth review asked.

**When the budget is full.** Every limit can be zero, and the retained-data and diagnostics limits can already be full when a part falls short (plan section 7.5). As the maintainer chose at the sixth review, the record then still says why each part fell short:

- **Kept whatever the limits:** the status of each part, the headers status among them, the first reason of each part, the counters and the four omitted counts. They are fixed-size: one slot per counter and one per part, and a reason without its text. That holds for the record that a probe builds, which knows only its own version's limits and parts. A record read back keeps each limit and part of a newer version as written, so its size is bounded by the input that it was read from, as that of every value read is, and no longer fixed, as the maintainer chose at the fifteenth review.
- **Kept only within their limits:** the entries of `reasons()`, charged to the retained data, with a reason that cannot be charged counted in `omitted_reasons()`; the detail text of a reason, such as a resolver's decline text (section 13); and the diagnostics, among them the one that names an unchecked candidate.

Wherever this specification says that `reasons()` holds a reason, or that a reason or a source entry keeps a detail, it means within these limits; at a full budget, what survives is the first list. So `reasons()` can be empty while `is_complete()` is false, and the record still names the reason of each part that fell short. A part with several reasons keeps only its first in the record, and a stream's header state keeps its own reason (section 5.4). The CLI prints the record's reason for a part that `reasons()` does not cover, and the number of reasons that remain unprinted (`cli.md` section 8.4).

### 5.4 Header status

`Stream::header_status() -> &HeaderStatus` gives the outcome of header parsing for one stream.

| `HeaderState` | Final | Meaning |
|---|---|---|
| `Parsed` | yes | Every header field read |
| `PartiallyParsedByDesign` | yes | Some fields lie behind decoding, as implicit spectral-band replication does |
| `Identified` | yes | `identification() -> Option<&Identification>` says why: `IdentificationOnly` (by design), `UnknownCodec`, `PendingParser` (a pair of a later phase), `UnsupportedCompression` (below) or `UnsupportedVersion`, a codec configuration of a version that this version does not read, whose version the codec's details keep (plan section 7.4; the maintainer's choice at plan Phase 4, task 1), `ExternalMedia`, a header in media that the container places in another file (below; the review of plan revision 265), or `NoPackets` or `NoHeader`, a stream without a header ("A stream without a header", below) |
| `Protected` | yes | The bytes that hold the codec header are encrypted: the configuration itself, or the packets that carry an in-band header. Protection sets no other state. A clear configuration beside protected packets is parsed like any other, so its state is its parser's outcome, from `Parsed` to `Malformed`, and `Stream::protection()` reports the packets' protection separately (F22). Packets that are declared encrypted give this state to a header that they alone could hold also where nothing says whose they are, as beside a `TrackNumber` that several tracks have (section 11.4): none of them could be read (the gate review of plan revision 370). |
| `NotFoundWithinBudget` | no | No header field was read before the input, a limit, the reach of a forward-only source, a companion that was not read or a source failure ended the search. `reason()` says which: truncated input; the limit by name; a companion's reason (below); `RangeUnavailable`, when the header's bytes had already left the window of a forward-only source, as for a stream discovered after its in-band header passed (plan sections 7.4 and 7.6); or `SourceFailed`, in the partial report of an error (below). Truncated input is an input that was cut, or a header that began in a packet and that no later one completes; a whole input whose packets hold no header is none ("A stream without a header", below). |
| `PartiallyParsedForLackOfBytes` | no | Some fields read before the input, a limit, the reach of a forward-only source, a companion that was not read or a source failure ended the search, or before bytes that only a disabled feature reads; `reason()` says which, with the same reasons or `FeatureDisabled` (below). Also a header read as far as this version reads it, whose fields the report could not keep, for the limit that refused them (below) |
| `Malformed` | no | The bytes contradict the syntax, or a reference that the specification requires to resolve has nothing to resolve to, as an H.264 slice that names a parameter set that no candidate has (section 11.5), or the encodings over the bytes repeat an order, so that nothing says how to undo them (section 6.3). So is a header that lies only in packets of which nothing says whose they are, since several streams have the identifier that the packets name, or the stream has none that one can name (section 11.4; plan section 7.4), and one that was not found where damage kept the probe from a place that could hold it. `reason()` is `DamagedStructure`. |
| `CompressionUnavailable` | no | The `zlib` feature is off, and no header field was read |
| `NotAttempted` | no | The probe stopped before the stream's turn. In the partial report of an error, `reason()` is `SourceFailed` when the failure stopped it. Also a header that lies in a companion, where none that could hold it was opened to be read, as while lookup is off; `reason()` is then the companion's (below). |

**A configuration record and its first access unit.** The header of an H.264 or an H.265 stream whose container gives both a configuration record and samples lies in two places: the record, and the first picture's activation, which the first access unit shows (sections 11.5 and 11.6). So an `hvc1` stream takes the states of an `avc1` one, though its record holds every set, since only its first slice tells the primary set (the review of plan revision 247). As the maintainer chose at the review of plan revision 241, the activation is required header work once the container has a sample to read it from, whatever the binding, and no optional addition to the record:

| What the probe read | State | `reason()` |
|---|---|---|
| The record whole, where the container has no sample, as in an initialization segment | `Parsed` | None |
| The record whole, and the first access unit to its first slice, or to the end at which its walk ends by design (section 11.5) | `Parsed` | None |
| The record whole, while something else ended the walk of the first access unit | `PartiallyParsedForLackOfBytes` | What ended it: the limit by name, `TruncatedInput`, `RangeUnavailable` or `SourceFailed` |
| The record whole, while damage kept the first access unit, or a part of it that the header needs, from the probe, wherever it breaks off, and whatever a later sample holds | `PartiallyParsedForLackOfBytes` | `TruncatedInput` ("A stream without a header", below; the reviews of plan revisions 371 and 372) |
| The record whole and clear, while the first access unit lies in bytes compressed with zlib and the `zlib` feature is off | `PartiallyParsedForLackOfBytes` | `FeatureDisabled` naming `Zlib` |
| The record whole and clear, while the inflate of the first access unit would exceed the decompressed output | `PartiallyParsedForLackOfBytes` | `LimitExhausted` naming `DecompressedOutput` |
| The record whole and clear, while no build of this version can read the first access unit, which is encrypted, compressed with an algorithm that this version cannot undo, under encodings that repeat an order (section 6.3), or in another file, which the library never opens, or while nothing says which samples are the stream's, as where another track has its number (section 11.4) | `Parsed` | None |
| The record whole, beside an access unit whose walk is malformed or whose activation damages the stream | `Malformed` | `DamagedStructure` |

The rows stand in the order of the work, and the last outranks each before it: bytes read that already damage the stream make it `Malformed`, whatever then ended the walk, and no limit is `exhausted()` for it, since the header needed nothing that the limit withheld (the review of plan revision 242). As the maintainer chose at that review, compression does not hide a record that was read: `CompressionUnavailable` says that no header field was read, and `PartiallyParsedForLackOfBytes` that some were, for zlib as for a limit, over a state `CompressionUnavailable` beside the record's fields, which would no longer tell the two apart, and over a header parsed from the record alone. Samples that no build of this version can read are no samples to read, as those of an initialization segment are none, so that the state is final: the stream's protection says that they are encrypted (section 6.3), a diagnostic names the algorithm, discovery has the damage of a repeated order or of a number that several tracks have, and an external reference of the stream names the other file (below); the maintainer chose this over `PartiallyParsedByDesign`, and over a state that is not final for want of what no caller can change.

The state `PartiallyParsedForLackOfBytes` is not final, so it counts as that of any other header cut short (section 5.3): the headers status is `Incomplete`, `first_reason(&Part::Headers)` keeps the reason where it is the first, a limit is `exhausted()` and `first_stopped()` names `Part::Headers` for it where it stopped no part before, `is_complete()` is false, and `--strict` exits with 1. The normalized fields are those that the record and the sets read give without the activation, as for an initialization segment, and the details keep the sets that the walk read. An `avc3` stream whose first sample's slice lies beyond the per-stream header limit is such a stream, and so is an `avc1` one, whose record holds every set, but whose primary set only the activation tells.

**A stream without a header.** Where a codec has its header in the packets alone, as VP9, MPEG audio and AC-3 have in Matroska, a stream can have none: it has no packet, as an empty subtitle track and the tracks of an initialization segment, or its packets hold none, as those of a VP9 stream without a key frame. As the maintainer chose at the gate review of plan revision 370, over a report that stays incomplete for a reason of its own, the state is final once the probe observed the end of what can hold the stream's packets and examined every place before it (plan section 7.4):

| What the probe saw | State | `identification()` or `reason()` |
|---|---|---|
| No packet of the stream, every place examined | `Identified` | `NoPackets` |
| Packets of which none holds a header, every place examined | `Identified` | `NoHeader` |
| A header that began in a packet and that no later one completes | `PartiallyParsedForLackOfBytes` where a field stands, otherwise `NotFoundWithinBudget` | `TruncatedInput` |
| A place that the input's cut, a limit or a forward-only source's window kept from it | The same | `TruncatedInput`, the limit by name, or `RangeUnavailable` |
| A place that damage kept from it, and no field read | `Malformed` | `DamagedStructure` |
| The same place, and a field read, from a packet or from a configuration record | `PartiallyParsedForLackOfBytes` | `TruncatedInput` |

Nothing was cut short in the first two rows, so `is_complete()` can be true and `--strict` exits with 0, as for an H.264 track without a sample, whose record is the header. The two are apart because they tell a caller different things: that a stream is announced and absent, or that it is there and cannot be decoded from its start. A packet without a byte is a packet too.

Two places of the last two rows are of one stream alone (the review of plan revision 371). One is a packet whose compression is damaged, where the codec's parser still wanted bytes of it. Damage behind what the parser needed hides nothing. Such a packet breaks off and does not end there, so the few bytes ahead of the damage make no header malformed, and none whole, and a later packet can still give it (the review of plan revision 372). The other is a packet ahead of its stream's declaration, in a format whose declarations come first: the probe passes over it with a warning. Where a format lets packets come ahead of the declaration, as Matroska does and as a transport stream that starts in the middle has them, nothing is damaged, and the probe goes back for them. Where they have left the window of a forward-only source, the fourth row holds, for `RangeUnavailable`.

A field stands as long as the header that it is of. For most codecs a packet starts a header of its own, so the fields of one that an earlier packet began are dropped with it, as the profile of a VP9 key frame is that its packet cut, once an interframe follows. What a codec spreads over several packets stays, such as FLAC's streaminfo block (the review of plan revision 372).

What the container declares of the stream stands beside either state, the features in the private data of a VP9 track among it. A stream whose packets are declared encrypted, or compressed in a way that this version never undoes, has the state of that declaration, whether or not it has a packet.

**A track of several descriptions.** An ISO track can use more than one sample description, each with a codec configuration of its own (plan Phase 6, tasks 7 and 8). As the maintainer chose at the review of plan revision 245, the stream's header state describes the description that its codec fields describe, the first sample's, or the fallback of a track without samples (section 6.4), and no other:

| Description | Where its header status stands | What a status that is not final does |
|---|---|---|
| The one that the codec fields describe | The stream's `header_status()` | The headers fall short, as this section says |
| A later one in use | Its entry in the track's details, beside its index | Discovery falls short: a `PartReason` of `Part::Discovery` names the stream and the status's reason, once for each cause, the per-stream header limit among them (section 4.5), and a diagnostic names the description |
| One declared and not used, or not observed in use | None: its header is not read | Nothing |

So a stream whose first description was read whole is `Parsed`, with every field that it established, while a limit that cut a later description leaves `discovery()` incomplete, `is_complete()` false and `--strict` at 1. The reason is discovery's, as that of a protection that was not established is (section 5.3), since a later description belongs to the stream's declaration, and a final header state has no reason of the headers (below). A fragmented file is no exception: its movie box, read whole, completes the inventory of tracks, to which no fragment adds one, while a damaged later description that a fragment selects leaves discovery incomplete all the same; one that only unexamined fragments could select was not observed in use and does nothing (plan section 8.3 and Phase 6, task 11; the review of plan revision 255). Phase 6 names the accessor with the rest of these details.

**A stream with headers of two forms.** A later version can read a second form of header beside the one that the codec's details began with, as the first sub-picture packet of a VobSub stream beside its index (plan Phase 14, task 8). The stream's header state then describes the first form, and what kept the second from being read, by a cause that would leave a header state not final, is a shortfall of the part that holds it (the reviews of plan revisions 277 and 278):

| Where the second form lies | What falls short |
|---|---|
| In a companion that was opened | The companions, which are `CutShort`: a `PartReason` of `Part::Companions` for each stream whose form fell short names the source, and the stream too, since one companion can hold headers of several streams, as a VobSub data file of several languages does (the review of plan revision 279) |
| In a companion that was not read, as a data file that was not found | The companions, with the one reason that every companion that was not read gives them (section 13): it names the request's source where one was made, and no stream, however many streams have a header in it (the review of plan revision 280) |
| In the probed file itself, as in the stream's packets | Discovery, as for a later sample description: a `PartReason` of `Part::Discovery` names the stream |

Reading takes every reason of `Part::Companions` that names a stream for the first of these, but for one of a newer version: a companion was opened ahead of it, and gave a byte where the reason is of a structure, `DamagedStructure`, `UnsupportedStructure` or `FeatureDisabled`. It never names the primary input, since a header there is discovery's or the headers' own. One that leaves its source out needs such a companion all the same, whichever it was (the review of plan revision 300, which read one beside lookup that was off, and one that named source 0).

The reason is never one of the headers, of which a final state has none (below), and it stands whatever the cause: the input's end, damage, or a limit, the per-stream header limit among them (section 4.5). So a stream whose first form was read whole is `Parsed`, while `is_complete()` is false and `--strict` exits with 1. A diagnostic can say more, but never stands in for the reason, as no shortfall can exist without changing `is_complete()` (section 5.3). The members of the second form are `json-output.md` section 9's.

**Which quantities the header supplies.** `Parsed`, `PartiallyParsedByDesign` and `PartiallyParsedForLackOfBytes` contribute only valid fields or components established by the retained, intact syntax. A limit that ended the search need not have refused those fields. `Malformed` supplies no normalized quantities, even when the details keep exact values from the prefix. Those values and the codec's own diagnostics describe what was read, not what takes precedence. Neither an unsupported version nor a header that gave no fields displaces a container declaration (section 7).

**A header that the report cannot keep.** The normalized fields and the codec details that a header gives are retained data (plan section 7.5). A report keeps them whole or not at all: where the retained-data limit cannot hold a part of them, or the allocator refuses it, the stream has no codec details and no field that its header alone gives, while what its container declares of it stands in the normalized fields, and `usage()` counts nothing for what was not kept. The codec details are one record, so that a member which the container states, as the page numbers of a DVB stream in Matroska's private data (plan Phase 5, task 7), goes with the rest (the review of plan revision 277, over keeping such members alone). As the maintainer chose at the review of plan revision 243, the state then depends on how the header ended:

| How the header ended | State | `reason()` | Reasons of `Part::Headers` for the stream |
|---|---|---|---|
| Final: parsed, partially parsed by design, or of a version that this version does not read | `PartiallyParsedForLackOfBytes` | `LimitExhausted` naming `RetainedData`, or `WorkingMemory` where the allocator refused | That one |
| Cut short, or malformed | As it ended | As it ended, such as `LimitExhausted` naming `WorkUnits` | Its own, then `LimitExhausted` naming the limit that refused the fields |

So the limit that ended a header stays `exhausted()`, and its reason the stream's, whatever the retained data holds, and a report that lacks what a header gave is never complete. A `Parsed` state beside incomplete headers, the maintainer's alternative, is one that reading refuses (section 5.3), since the headers are complete exactly when every state is final. A header that the working memory cut short, and whose fields the allocator then refused, has one reason of the headers, since both name the same cause.

**What reading holds of it.** The review of plan revision 244 read three reports that contradict the table: a `Parsed` stream beside a reason of its own headers, a stream with its codec details beside the limit that had refused them, and that limit before the reason that had ended the search. So reading a report holds each stream whose state this version knows to the table:

- **A final state has no reason of the headers.** No `PartReason` of `Part::Headers`, kept or first, names the stream, since its header fell short of nothing.
- **A state's own reason comes first.** It is the first reason of the headers where that names the stream, and in `reasons()` it comes before any other of the stream's headers, and once. Where the record's first reason of the headers is kept, it comes before every other reason of the headers, whichever stream each names, as that of every part does (section 5.3; the review of revision 245).
- **One reason more can follow it:** `LimitExhausted` naming `RetainedData` or `WorkingMemory`, once, beside the state `PartiallyParsedForLackOfBytes` or `Malformed`, since no other state that is not final gave a field to refuse, and never beside a state whose own reason is `LimitExhausted` naming `RetainedData`, which says so itself.
- **Nothing that was refused stands.** A stream with that second reason, and one whose state `PartiallyParsedForLackOfBytes` has the reason `LimitExhausted` naming `RetainedData`, which a stream read alone tells too, has no `codec_details()` and no field of the provenance `Bitstream` (section 6.1). The retained data ends no header's search, so `LimitExhausted` naming it says that the fields were refused; the working memory can end one whose fields were kept, so a state that names it alone does not tell.
- **A companion that was refused took no field with it** (the review of plan revision 284, for G8.1). `CompanionLimited` naming either limit says that the companion in which the search would have gone on was refused, and nothing of the fields. So a header of which one object file gave a part, and whose next one `RetainedData` refused, keeps its codec details and its normalized fields. Where the report could not keep those either, `LimitExhausted` follows as the second reason, and none stands.

What does not tell is not compared: a reason that names no stream, a state or a reason of a newer version, a stream whose state holds no reason, a field without a provenance, and a second reason that the retained data could not hold, which is counted among the omitted ones.

**A source that fails during a header.** A source failure after the inventory gives an error that carries the partial report (section 5.5). In that report, each stream whose header the failure stopped has the state that its parser had reached: `NotFoundWithinBudget` when no header field was read, `PartiallyParsedForLackOfBytes` when some were, with the fields read kept in the details (section 11.2), and `NotAttempted` when its header was not begun. A header is begun with the first read that asks for its own bytes or for what leads to them, such as the cluster around its block. A failure ahead of that, as in the declaration of a later track, leaves it `NotAttempted`, or as its configuration record left it. Each has the reason `SourceFailed` in its own header status, whatever the limits, since the stream holds it. Within the retained-data limit, `reasons()` also holds a `PartReason` of `Part::Headers` for each, with the stream and the source that failed; the record keeps the first reason of the headers, and the error keeps the source's identifier and the I/O error (section 10.1). A report that a probe returns never holds these, since a source failure always gives an error.

**Compression the library cannot undo.** A Matroska track can compress its codec private data, or the blocks that carry an in-band header, with `bzlib` or `lzo1x`. RFC 9559 discourages both and lets a reader leave them unsupported (5.1.4.1.31.6), and this version cannot undo them, with or without `zlib` (plan section 6.2). When such an algorithm covers the bytes that hold the codec header:

- the stream is reported from its container fields;
- its state is `Identified`, with the identification `UnsupportedCompression`;
- a diagnostic names the algorithm, and the content encoding stays in the details (section 11.4).

When it covers only the blocks of a track whose codec private data is a configuration record, clear or undone, that was read whole, the record holds the header: the state is its parser's, and the diagnostic names the algorithm all the same (the maintainer's choice at the review of plan revision 242).

The state is final, as `PendingParser` is: the probe did everything this version can do, so it does not make `is_complete()` false. `CompressionUnavailable` is different. It stays for `zlib`, which enabling the feature would undo, so it is not final, and for a stream of which no header field was read: one whose configuration record was read, and whose first access unit alone lies in bytes compressed so, is `PartiallyParsedForLackOfBytes` (above).

**Media in another file.** A track of the ISO family or of QuickTime names, for each sample description, the data reference that its samples follow, and one without the flag "media data is in the same file as the Movie Box" places them in another file (ISO/IEC 14496-12, section 8.7.2.3; the QuickTime data reference atoms, whose flag says the same). The library never opens it (R18; plan section 7.7), so the review of plan revision 265 asked what the header state is where the codec header is only in the samples, as for MPEG audio:

- the report lists the file as an external reference that the stream owns, with the description's index (section 6.12);
- the state is `Identified`, with the identification `ExternalMedia`, for a header that lies in those samples alone. It is final, as `UnsupportedCompression` is: no option and no limit makes this version open the file, so the header does not make `is_complete()` false;
- a header that the sample description holds is read as in any track, and its state is its parser's. For an H.264 or an H.265 track the configuration record is then the whole header, as the table above says;
- no offset of such a description is read in the probed file, since it counts from the start of the other one.

A later description of the track in use follows the same rule in the track's details, where a final status is no shortfall ("A track of several descriptions", above).

**A header in a companion.** The header of a stream can lie in a companion file, as the codec headers of a DVD title set lie in its object files, while the information file declares the streams (plan Phase 15). As the maintainer chose at the review of plan revision 265, a companion that was not read is then the reason of the header too, whichever way the companion fell short:

| What became of the companion | The companions status | The header's `reason()` |
|---|---|---|
| Lookup is off, so that no request was made | `NotEnabled` | `CompanionsNotEnabled` |
| The resolver did not find it, or declined it | `CutShort` | `CompanionNotFound` or `CompanionDeclined` |
| A limit refused it, before its request or after it | `CutShort` | `CompanionLimited` naming the limit |
| No name could be built for it | `CutShort` | `CompanionNameUnavailable` |
| It was opened, and the search for the header ended inside it, at a cut, at damage or at a limit | `CutShort` | What ended the search, as for a header in the probed file: `TruncatedInput`, `LimitExhausted` with the limit named, or `DamagedStructure` |
| Every companion of the search was read to its end, and none holds a header of the stream | `Complete`, where nothing else of the companions fell short | None: the state is `Identified`, `NoPackets` or `NoHeader`, as in the probed file ("A stream without a header", above) |
| The same, and a header began in the last one that nothing completes | `Complete`, where nothing else of the companions fell short | `TruncatedInput` |

- **The state** is `NotAttempted` where no companion of the header's search was opened to be read, which is always so while lookup is off. Opening one for reading begins the search, even if it supplies zero bytes. Two cases count toward `sources_opened()` without starting a search. The built-in resolver can reject the opened file during verification (`DeclinedAfterOpen`, `CompanionDeclined`), or working memory can refuse the identity token (`LimitReached`, `CompanionLimited` naming `WorkingMemory`). Both close the file immediately (sections 6.14 and 13). An alias is read through the source that was open before. So where a stream's bytes run through several companions, and an earlier one was opened for reading, the state is `NotFoundWithinBudget`, or `PartiallyParsedForLackOfBytes` once a field was read. None of them is final, since the caller can enable lookup, supply the file or raise the limit. Reading holds both, as the review of plan revision 287 asked, for G8.1, which read a header partly parsed while lookup was off: `CompanionsNotEnabled` stands beside `NotAttempted` alone, also in a status read alone, and, as the maintainer chose, either of the two other states with a companion's reason needs an entry of a companion that is `Opened` or `Failed`, whose outcome is of a newer version, or that is `LimitReached` for a reason of one, which can have stopped it at any time (the review of plan revision 293), and that was opened by what the entries and `sources_opened()` say together (section 6.14; the review of plan revision 289, for G8.1, which read a header searched for in a companion that failed beside a usage that counted no source opened). Where that count has one source left for a companion of which the entry does not tell it, it answers this rule and that of the last request (section 5.3) only where one companion can answer both. The search ended with the header's reason, so the companion that it began in, and one that gave a part of the header, was requested before that stands in the order of section 5.3 (the review of plan revision 296, for G8.1, which read a part of a header beside one companion that was opened, requested behind the missing one that had ended the search).
- **The reason** is that of the first companion that the search needed and did not get. `reasons()` holds it against `Part::Headers` with the stream, and with the source identifier of the request where one was made, as the companions' own reason has it (section 6.15).
- **The limit** that refused a companion stopped the companions, so `first_stopped()` names `Part::Companions` for `CompanionRequests` and `SourcesOpened`, never `Part::Headers`, and for `RetainedData` too, unless it had stopped another part before. Where it had stopped the headers, by refusing the fields of another stream's header, the headers have that reason as well.
- **A companion that was opened** gives both parts one cause, so that every writer reports one file alike (the review of plan revision 279, for G15.2). The stream's state is that of any header that ended so, `NotFoundWithinBudget`, `PartiallyParsedForLackOfBytes` or `Malformed`, and `reasons()` holds its reason against `Part::Headers` and then against `Part::Companions`, each with the stream and the source identifier of the companion that the search ended in. `first_stopped()` names `Part::Headers` for a limit that is the cause, unless an earlier part had met it, since the headers come first of the two. Where the companion was read to its end and the search goes on in the next one, neither falls short for that end. A header that was read whole, and whose fields the report could not keep, is a shortfall of the headers alone (below), since its companion lacked nothing.
- **An opened companion of which no byte was read** follows the last three rows of the table like any other (the reviews of plan revisions 281 and 282, for G15.2). The header's state is that of its whole search, whichever companion ended it. An empty file was read to its end, which cuts no packet but one that the companion before it began. So where it cut none and nothing else of the companions fell short, they are `Complete`, and the header is `Identified`, `NoPackets` or `NoHeader`, or `PartiallyParsedForLackOfBytes` for `TruncatedInput` where a companion before this one held a part of it, with this companion named, where the search ended. Without a field read, the next two cases are `NotFoundWithinBudget`. A file that a limit left unread, with `BytesRead` or `HeaderBytesPerStream` already spent or set to 0, gives the headers and the companions `LimitExhausted` naming that limit. A source that failed at its first read gives the header `SourceFailed`, in the partial report of the error. `NotAttempted` stands beside neither `TruncatedInput` nor `LimitExhausted`, here as for any header ("What a state holds", below).
- **A header that no companion holds** is final, as that of an audio stream which a DVD information file declares and its object files lack (the maintainer's choice at the gate review of plan revision 370, in place of the shortfall that the review of revision 280 had asked for, for G15.2). Every companion was read as far as this version reads it, and nothing in one was cut short or is damaged, so neither the companions nor the headers lack anything. The stream's state is `Identified`, `NoPackets` or `NoHeader`. Only a header that began in the last companion, and that nothing completes, is a shortfall, of the headers alone: its reason `TruncatedInput` names the stream and the source identifier of that companion, where the search ended. Reading takes that reason beside `NotFoundWithinBudget` too, whether or not a companion holds anything of the header, since a report does not tell. An end that cuts a packet, whichever stream the packet belongs to, is a cut inside that companion, as in the row before. And a packet that a VobSub index places in its data file and that is not there is no such case: the index, a header read whole, leaves the headers no shortfall, so the companions hold it ("A stream with headers of two forms", above).
- **Reading a report** holds the two parts to the table: a header with `CompanionsNotEnabled` stands beside companions that are `NotEnabled`, and one with another companion's reason beside companions that are `CutShort`. A companions status of a newer version needs its first reason instead. The companion's reason is one that a companion of the report can have had, as the review of plan revision 283 asked, which read a header whose companion was not found beside no request, the header's own reason counted among the omitted ones: `CompanionNotFound` and `CompanionDeclined` stand beside an entry with that reason, since every request has one (section 13), and `CompanionLimited` beside such an entry or as the refusal of a companion before its request, naming a limit that can refuse one there. An entry whose outcome is of a newer version can have given any of them. And the companions have the same reason, kept, first or counted (section 5.3), and an external reference where no request was made (section 6.12). Which part has the reason in the last two rows is the writer's alone: a reason such as `TruncatedInput` that names no companion does not tell where the header lay, so reading takes it against either part or both. One that names a companion's source does, as the review of plan revision 291 asked, for G8.1, which read a header cut inside a companion that was `NotFound`:
  - every reason that names a companion's source and is neither that of a request nor `SourceFailed` says how far that source was read, so its companion was opened to be read, which `NotFound`, `Declined`, `DeclinedAfterOpen` and `LimitReached` for a reason of this version rule out, and which counts among the `sources_opened()`. An offset that a diagnostic or an error names in a companion says the same;
  - `DamagedStructure`, `UnsupportedStructure` and `FeatureDisabled` say that it gave the bytes of what they speak of, so its `bytes_read()` are not 0;
  - a header that is `PartiallyParsedForLackOfBytes` or `Malformed`, and that lies in a companion by its own reason or by the source that a reason of the headers names for its stream, had a part of it read, so one companion that was opened has `bytes_read()` other than 0, an alias those of the source that it names. A reason of a newer kind, or one that names a limit of a newer version, does not say where a header lies, whatever source it names (the review of plan revision 292). The review of revision 291 read one beside a first object file of no bytes and a second that was not found, whose state is `NotFoundWithinBudget`.
  - the companions together gave no more than the budget counted (plan section 7.5): one whose entry has no `bytes_read()` can have given what the usage's `bytes_read()` has beyond those of the other entries, and each companion that gave a byte by one of the last two rules takes one at least. The review of plan revision 292 read a header partly parsed out of a companion where the probed file had given every byte, and structures read in two companions beside a usage of one byte.

The maintainer chose this over a new kind of reason, which would not have said what to enable, and over a final state, which would have called headers complete that one option establishes.

`HeaderStatus` has `state()`, `identification()`, `reason() -> Option<&Reason>`, `is_final() -> bool` and `is_parsed() -> bool`. A state that a newer version wrote, `HeaderState::Unrecognized`, is not final for `is_final()`; the headers status of section 5.3 carries the verdict of the version that wrote it.

**What a state holds.** As the maintainer chose at the review of the third slice's first part, which read a parsed header with an identification and a reason, reading refuses a status whose identification or reason its state does not allow, read alone as inside a report:

| State | `identification()` | `reason()` |
|---|---|---|
| `Parsed`, `PartiallyParsedByDesign`, `Protected` | None | None |
| `Identified` | Present | None |
| `NotFoundWithinBudget` | None | `TruncatedInput`, `LimitExhausted`, `RangeUnavailable`, `SourceFailed` or the reason of a companion while lookup was on: `CompanionNotFound`, `CompanionDeclined`, `CompanionLimited` or `CompanionNameUnavailable` |
| `PartiallyParsedForLackOfBytes` | None | The same, or `FeatureDisabled` naming `Zlib` |
| `Malformed` | None | `DamagedStructure` |
| `CompressionUnavailable` | None | None, or `FeatureDisabled` naming `Zlib` |
| `NotAttempted` | None | None, `SourceFailed` or a companion's reason, `CompanionsNotEnabled` too |

A reason, a feature or an identification of a newer version reads wherever a known one does, and a state of a newer version holds any of them. `Display` writes the state with its reason, such as "not found within the budget (per-stream header limit)".

**What a state says of the stream and the report.** As the fourth review of the third slice's first part asked, a state agrees with what stands beside it. A stream's codec that misses a description, `has_every_candidate()` false, has a state that is not final, since the missing description cuts the headers short (section 6.4), and a state `Protected` stands beside a protection, whose absence says that the stream declares none (section 6.3); both need only the stream, so a stream read alone is checked too. Inside a report, the reason of a known state names a limit that the record holds as exhausted, and is kept among the reasons of the headers with the stream, is the first reason of the headers, or was counted among the omitted reasons, as the maintainer chose (section 5.3). The reasons of the headers that name a stream follow its state, and a stream whose header the report could not keep holds nothing that the header alone gives ("What reading holds of it", above). A state of a newer version is not checked.

### 5.5 Reasons

`Reason` is a struct, so that a later reason can carry more data without a breaking change. It has `kind() -> &ReasonKind`, `limit() -> Option<&Limit>`, `feature() -> Option<&Feature>` and `detail() -> Option<&str>`. `ReasonKind` is the open set of plan section 8.3:

- `RangeUnavailable`, `TruncatedInput`, `LimitExhausted`, `EndOfInputNotObserved`;
- `FeatureDisabled`, `CompanionsNotEnabled`, `CompanionNotFound`, `CompanionDeclined`, `CompanionLimited`, `CompanionNameUnavailable`;
- `UnsupportedStructure`, `DamagedStructure`;
- `FurtherSegmentsNotExamined`, `MediaSegmentWithoutInitializationData`;
- `SourceFailed`.

**The members of each kind.** As the fifteenth review asked, a reason of a known kind has exactly the members that its kind defines, and reading refuses one that lacks them or has another kind's, alone and wherever it stands: `LimitExhausted` has `limit()`, the limit exhausted; `CompanionLimited` has `limit()`, the first limit that refused the companion (section 13); `FeatureDisabled` has `feature()`; and every other kind has neither. As the maintainer chose at the sixth review of the third slice's first part, which read discovery stopped by the diagnostics limit, neither of the two kinds names `Limit::Diagnostics`, which only bounds the diagnostics stored and stops no part, so reading refuses one that does, alone and wherever it stands, a detection's `insufficient_reason()` included. As the maintainer chose at its seventh review, which read a `CompanionLimited` naming `Streams` without a source identifier, a `CompanionLimited` names a limit that can stop a companion where it stands (section 13). Without a source identifier, before its request, that is `CompanionRequests`, `SourcesOpened`, `RetainedData` or, since the review of plan revision 284, `WorkingMemory`. With one, after its request, as the reason of a source entry always is, it is `CompanionRequests`, `SourcesOpened` or `BytesRead`, which a resolver's `limit_reached` names, or `WorkingMemory`, which cannot hold the source's identity token. `CompanionsNotEnabled` and `CompanionNameUnavailable` say that no request was made, so neither names a source (section 6.15; the review of plan revision 285). Reading refuses a `PartReason` or a source entry that breaks this, and, since the review of plan revision 283, a reason alone and in a header state too where its limit can stop a companion at neither point, as `WorkUnits`; a limit of a newer version is not checked. And the limit that either kind names can stop the reason's part (section 4.5). `CompanionRequests` and `SourcesOpened` refuse a companion and stop nothing else, so of the two kinds only `CompanionLimited` names one of them against a part of this version (section 13; the review of plan revision 293). A reason of a newer kind may have either, since only its version knows. `detail()` is optional for every kind. `json-output.md` section 7.2 tabulates the rule.

**A source that failed.** A source failure after the inventory ends the probe with an error of kind `SourceFailed`, which carries the report established so far (R19, section 10.1). In that partial report, each part that the failure stopped is incomplete with the reason `SourceFailed`, and `PartReason::source_identifier()` names the source that failed, the primary input or a companion. A stream whose header read it stopped has a header state with the same reason (section 5.4). The error keeps the I/O error itself. So the rule of section 5.3 holds in a partial report too: every shortfall names its reason. A report that a probe returns never holds this reason, since a source failure always gives an error. The maintainer chose this on 2026-11-23, while the CLI contract was written; it adds a variant to an open set, which is compatible. Reading holds the reason to it, as the review of plan revision 292 asked, for G8.1, which read one that named a companion that was not found: the entry of the source that a `SourceFailed` names is `Failed`, or of an outcome of a newer version, and where the reason names none, or stands in a header's state, one such entry is there. A reason of a part of a newer version is not checked.

**One source fails at the most.** The first that does ends the probe, so no source is read, requested or refused after it (R19; plan section 7.7). Reading holds a result to it, as the review of plan revision 293 asked, for G8.1, which read two failed companions in one report, and a companion that failed at its opening ahead of another request:

- one entry of a source table at the most is `Failed` (section 6.15), and in an error record it is the one that the error names. Beside an error of a known kind other than `SourceFailed`, none is;
- the reasons `SourceFailed` name one source at the most, the `Failed` one where the table has it and the error's in an error record, and none stands beside an error of another known kind. This holds whatever outcome the entries have, since this version knows what the reason says (the review of plan revision 294, which read two of them of which one entry had an outcome of a newer version). One that names no source says that a source failed all the same, so it stands beside no error of another known kind either, and neither does one that is such an error's own `reason()` or that of a candidate (the review of plan revision 295). It is that of an entry which can have failed, of a newer outcome where none is `Failed`, and the rules here hold for that one (that of revision 296, which read a request behind the only entry that could have, with no source opened);
- a companion that `Failed` ahead of another request, or ahead of a refusal for good, failed after its opening, so `sources_opened()` counts it (sections 5.3 and 6.14);
- a companion that failed at its opening, which `sources_opened()` tells where it leaves none for it, was not read. So the companions are not `Complete`, and `SourceFailed` with its source is among their reasons, kept, first or counted. In an error record without a partial report, the companions have a first reason. A `SourceFailed` of the companions that names a stream is none of these: it is that of a header which was read in the companion (section 5.4), so that one had been opened (the review of plan revision 298). It says so whether or not it names the source, so it stands beside no companion that failed at its opening and beside no failure of the probed file (that of revision 299, which read one without its source beside a companion that was not opened);
- lookup is over at the failure, in the order of the reasons (section 5.3).

A companion that was read as far as this version reads it can fail after that, as a query of its length can, so that no part fell short for it. So a `Failed` entry whose source was opened needs no reason.

A format phase adds the reasons it needs; adding a variant is compatible. `Feature` names a Cargo feature that gates parsing. In `0.1.0` that is only `Zlib`: the serialization and async features never make information unavailable. A later feature that gates parsing adds its variant.

## 6. The report model

### 6.1 Value types

These types hold the values of the normalized fields. They are in `model`, except `Seconds` and `Rational`, which the root also re-exports.

| Type | Holds | Accessors and rules |
|---|---|---|
| `Rational` | An exact fraction | `numerator() -> i64`, `denominator() -> u64`. Always reduced, with a denominator of at least 1, and both parts at most 2^53 − 1 in magnitude (R24). `Rational::new(numerator, denominator) -> Option<Rational>` reduces and returns `None` for a zero denominator or a part out of range. `to_f64()`, `to_integer() -> Option<i64>`. `Ord` compares by value. `Display` writes `48000` or `30000/1001`. |
| `Seconds` | A time on a presentation timeline, or a length of time | `as_rational() -> Rational`. `to_duration() -> Option<std::time::Duration>`, rounded to the nanosecond with ties away from zero, and `None` when negative. `Ord` compares by value. `Display` writes the exact decimal when it terminates within nine digits, otherwise the fraction, followed by " s". |
| `Size` | A width and a height in whole pixels | `width() -> u64`, `height() -> u64`. Both are at most 2^53 − 1 (R24), as a normalized dimension is (section 7). `Size::new(width, height) -> Option<Size>` returns `None` when either is beyond that, and a size reads back only in that range (section 12). `Display` writes `1920x1080`. |
| `Identifier` | A value whose meaning is identity | `as_str() -> &str`. An integer in decimal, a binary value in lowercase hexadecimal (R24). |
| `MediaType` | A media type | `as_str() -> &str`, as `video/mp4`. |
| `Language` | A language as the file writes it, and its BCP 47 form | `tag() -> Option<&str>`, the BCP 47 tag. It is absent for `und`, while `mis`, `mul` and `zxx` stay as written (field guide section 2). `as_written() -> &str`. `code_system() -> &LanguageCodeSystem`: `Bcp47`, `Iso639Alpha3`, `MatroskaLegacy`, `QuickTimePacked` and the others that formats define. |
| `LocalizedText` | A text with the languages and countries it applies to | `text() -> &str`, `languages() -> &[Language]`, `countries() -> &[String]` (ISO 3166 codes as written) |
| `Provenance` | Where a value came from | `Declared`, `Bitstream`, `Derived` (plan section 8.4). A default that a specification states is `Declared` (F1). A provenance is present exactly when its value is, and reading refuses one without the other, as the nineteenth review asked (section 12). |
| `Estimate<Value>` | An estimated value and how it was made | `value() -> Value`, for the `Copy` types it holds (`Seconds`, `Rational`); `method() -> &EstimateMethod`: `ConstantBitRateOverSize`, `DeliveryClockSpan`, `EndpointTimestamps`, `LastUnitStart`, `IndexSizeTotals` (plan section 8.4, R25) |
| `UtcTime` | An instant in UTC, from the start of year 0 to the end of year 9999 | `seconds_since_unix_epoch() -> i64`, `nanoseconds() -> u32`, `to_system_time() -> Option<SystemTime>`, which is absent where the platform's `SystemTime` cannot hold the instant exactly, beyond its range or finer than its precision, such as one nanosecond on Windows, which counts in 100-nanosecond intervals. Serialized as RFC 3339 text with the suffix `Z`. RFC 3339 writes a year in four digits (section 5.6), so the type holds no instant that it cannot write. A stated instant outside that range is implausible (section 7). |
| `FloatingPointValue` | A floating-point number exactly as stored | `bits() -> u64`, `width() -> &FloatingPointWidth` (`Single`, `Double`), `to_f64()`, `to_rational() -> Option<Rational>` (`None` when not finite or out of range). Used in the details and in tag values; normalized fields never hold one (F2). |
| `Guid` | A 16-byte GUID | `bytes() -> [u8; 16]`; `Display` in the registry form with hyphens |
| `TimeRange` | A start and an end | `start() -> Seconds`, `end() -> Seconds` |

### 6.2 `MediaReport`

| Accessor | Returns | Field guide (section 3.1) and notes |
|---|---|---|
| `format()` | `&Format` | `format`; the family for a family-only detection (section 6.4) |
| `media_type()` | `Option<&MediaType>` | `media_type`. F3 lets an approved specification of the format name a type that the IANA registry lacks, as plan section 8.2 says since G2.2 approved it. |
| `size()` | `Option<u64>` | `size`, in bytes, from the source |
| `duration()`, `duration_provenance()` | `Option<Seconds>`, `Option<&Provenance>` | `duration` |
| `bit_rate()`, `bit_rate_provenance()` | `Option<Rational>`, `Option<&Provenance>` | `bit_rate`, in bits per second |
| `estimated_duration()` | `Option<&Estimate<Seconds>>` | R25 |
| `estimated_bit_rate()` | `Option<&Estimate<Rational>>` | R25 |
| `creation_time()` | `Option<UtcTime>` | `creation_time`, only from a source that states UTC (F4) |
| `streams()`, `stream(index)` | `&[Stream]`, `Option<&Stream>` | In index order |
| `programs()` | `&[Program]` | Section 6.11 |
| `chapter_editions()` | `&[ChapterEdition]` | Section 6.8 |
| `tag_sets()` | `&[TagSet]` | Section 6.9, with the lookups `file_tags()`, `stream_tags(index)`, `tags_with_key(key)` and `tag(key)` |
| `attachments()` | `&[Attachment]` | Section 6.10 |
| `external_references()` | `&[ExternalReference]` | Section 6.12 |
| `diagnostics()` | `&[Diagnostic]` | Section 6.13 |
| `completeness()` | `&Completeness` | Section 5.3 |
| `inventory_class()` | `&InventoryClass` | Section 5.2 |
| `usage()` | `&Usage` | Section 6.14 |
| `sources()` | `&[SourceEntry]` | Section 6.15 |
| `format_details()` | `Option<&FormatDetails>` | Section 11 |

**What a report names exists in it.** As the maintainer chose at the review of the third slice's first part, which read a report without sources and a stream embedded in the stream 9 of a report of one stream, reading a report checks every reference between its members. The source table names each source once and holds the primary input (section 6.15). Every stream index names a stream of the report: `embedded_in()`, which is another stream, a program's `streams()`, a diagnostic's `stream()` and the `stream()` of a part's reason, kept or first. Every source identifier names an entry of the table: a diagnostic's, a reason's, an offset's of a declaration range and an entry's `alias_of()`. Every resolved location names an entity of the report, a chapter by a path that `ChapterEdition::chapter_at` resolves: a tag target's, a reference owner's and the owner of an entry of the typed details. A location of a kind of a newer version is not checked. The observations of an error hold a table by the same rule, and no stream (section 10.2). As the second review of that part asked, the references also identify what they say: a chain of `embedded_in()` ends, so no stream is embedded, through its carriers, in itself; an alias names an earlier source that is no alias (section 6.15); a resolved target of `MatroskaUniqueIdentifier` names the entity whose unique identifier it holds (section 6.9); and a reference owned by a sample description stands in a report of a format with sample descriptions, within the count that the stream's protection declares when that count is known (section 6.12). A format of a newer version is not checked.

### 6.3 `Stream`

| Accessor | Returns | Field guide (section 3.2) and notes |
|---|---|---|
| `index()` | `usize` | `index` |
| `native_identifier()` | `Option<&Identifier>` | `native_identifier`; absent for an embedded stream (F14). Streams of a damaged file can have one in common (section 11.4), while `index()` is always the stream's own |
| `unique_identifier()` | `Option<&Identifier>` | `unique_identifier` |
| `kind()` | `&StreamKind` | `kind`: `Video`, `Audio`, `Subtitle`, `Buttons`, `Data`, `Unknown` |
| `codec()` | `&CodecInformation` | Section 6.4 |
| `header_status()` | `&HeaderStatus` | Section 5.4 |
| `protection()` | `Option<&Protection>` | `protection` (F22), below |
| `language()` | `Option<&Language>` | `language`, the primary language |
| `languages()` | `&[StreamLanguage]` | `languages` (F24): each with `language() -> &Language` and `roles() -> &[LanguageRole]` (`CleanEffects`, `HearingImpaired`, `VisuallyImpairedCommentary` and the roles that formats define) |
| `title()`, `titles()` | `Option<&str>`, `&[LocalizedText]` | `title`, `titles` |
| `duration()`, `duration_provenance()` | `Option<Seconds>`, `Option<&Provenance>` | `duration` |
| `start_time()`, `start_time_provenance()` | `Option<Seconds>`, `Option<&Provenance>` | `start_time`, an offset from the report's zero |
| `bit_rate()`, `bit_rate_provenance()` | `Option<Rational>`, `Option<&Provenance>` | `bit_rate` |
| `estimated_duration()`, `estimated_bit_rate()` | `Option<&Estimate<…>>` | R25 |
| `packet_count()`, `frame_count()`, `sample_count()` | `Option<u64>` | With `_provenance()` each |
| `disposition()` | `&Disposition` | `is_default()`, `is_enabled()`, `is_forced()`, `is_hearing_impaired()`, `is_visually_impaired()`, `has_text_descriptions()`, `is_original_language()`, `is_commentary()`, each `Option<bool>`: absent when the format states nothing, never assumed false |
| `declaration_range()` | `Option<&DeclarationRange>` | `declaration_range`: `first_offset()` and `last_offset()`, each an `Option<&SourceOffset>`, and `start()` and `end()`, each optional. A `SourceOffset` names its source, as every byte offset does (plan section 7.7): `source_identifier() -> SourceIdentifier`, `offset() -> u64` from that source's start, and `logical_offset() -> Option<u64>` where several files form one stream. The two endpoints can lie in different sources, as in the object files of a DVD title set. No format of `0.1.0` uses it. |
| `embedded_in()` | `Option<usize>` | `embedded_in` (F14) |
| `start_timecode()` | `Option<&Timecode>` | `start_timecode` (F23), below |
| `video()`, `audio()`, `subtitle()` | `Option<&VideoInformation>`, … | Present exactly when the kind is video, audio or subtitle; all fields inside may still be absent |
| `codec_details()` | `Option<&CodecDetails>` | Section 11 |

**`Protection`** (F22) says what a stream declares protected, and where. A declaration establishes a protection mechanism for its scope. It does not say that every byte in that scope is encrypted, because a scheme can leave samples, or parts of them, clear (field guide, `protection`). A track can also hold a clear sample description beside a protected one, so each scheme stays with the scope it covers.

**Absence is proof**, as the maintainer chose on 2026-11-22. `Stream::protection()` is absent only when every structure of the stream that can declare protection was examined and none does. A probe can stop before such a structure, or fail to keep a declaration within the retained-data limit. Its `Protection` then says so, even when it holds no declaration. `Protection` has:

- `declarations() -> &[ProtectionDeclaration]`, in stored order. It is empty only when `is_fully_examined()` is false, and reading refuses a protection examined in full without a declaration, since such a stream has no protection, as the review of the third slice's first part asked.
- `is_fully_examined() -> bool`: whether every structure that can declare protection was examined and every declaration kept. A declaration of the scope `Unread` says that a structure was cut short, so, as the fourth review of the third slice's first part asked, which read one beside a protection examined in full, reading refuses that pair.
- `has_sample_descriptions() -> bool`, whether the stream's format has sample descriptions: true in the ISO family and false for a Matroska track, as the maintainer chose at the review of the skeleton's first slice. The format decides it, so it is known even when the probe read nothing of the stream's protection, and it survives reading a `Protection` alone. Without sample descriptions, the count is absent, the list is empty, and no declaration has the scope `SampleDescription`; reading refuses a `Protection` that says otherwise, alone or inside a report, since the check needs only its own members (section 3.3). Inside a report, reading also checks the flag against the report's format, as the second review of the skeleton's first slice asked: it is true for a format of the ISO base media family, `IsoBaseMedia` itself included, and false for every other format of this version, such as `Matroska`, `WebM` and `Avi`. A report of a format that a newer version wrote is not checked.
- `sample_description_count() -> Option<u64>`, the number of sample descriptions that the file declares, such as the `entry_count` of an ISO `stsd` box. It is absent for a format without sample descriptions, and when the count was not read.
- `sample_descriptions() -> &[SampleDescriptionProtection]`, the descriptions whose state was established and kept, in index order. The list is sparse: a description that it does not hold is unknown, so no entry is ever made for an unknown one. Like every list of the report, it is charged to the retained-data limit. A file that declares more descriptions than the limit can hold therefore gives a shorter list, and `is_fully_examined()` is then false. Each entry has:
  - `index() -> u64`, the index as the file numbers it, from 1 in the ISO family, where ISO/IEC 14496-12 numbers the sample entries of an `stsd` box from 1 to its `entry_count`. As the third review of the skeleton's first slice asked, the indexes of the list rise strictly from 1 and lie within `sample_description_count()` when that is present, so `sample_description_state()` never contradicts the list, and reading refuses another list (section 12). An entry read alone refuses the index 0 and the state `Unknown` itself, as the review of the third slice's first part asked;
  - `state() -> &SampleDescriptionState`, which is `Clear` (examined, and it declares no protection) or `Declared` (a declaration names its index). As the review of 2026-11-26 asked to state, a caller can receive `Declared` with no declaration in `declarations()` that names the index: the retained-data limit can drop the declaration and keep the state, and `is_fully_examined()` is then false. This version writes only these two in the list, and reading refuses `Unknown` there, which the list never holds, while it keeps a state that a newer version wrote, as every enum's catch-all keeps one (section 1, rule 5). The converse is not so: a description kept as `Clear` declares nothing, and the protection holds both records, so no limit explains a declaration of its index beside it. As the fourth review of that part asked, which read description 1 as `Clear` beside a declaration of description 1, reading refuses it.
- `sample_description_state(index: u64) -> Option<&SampleDescriptionState>`, the state of one description:
  - the state of its entry, where the list holds that index;
  - `Unknown` for any other index from 1 to the declared count, and for any index from 1 on while the count of a stream with sample descriptions is unknown: the list holds no state entry for such an index, whether the description was not read or its state, clear or declared, was not kept. As the review of 2026-11-26 asked, `Unknown` is defined by that missing entry, not by a dropped declaration;
  - `None` for an index outside the declared count, and for every index where `has_sample_descriptions()` is false, so a Matroska track cut short before its protection was examined gives `None`, as one examined in full does.
- `is_configuration_clear() -> Option<bool>`, whether the configuration that the header status describes is clear. One declaration is enough to protect it, so, as the tenth review asked, the value is:
  - `Some(false)` when a kept declaration covers the configuration, whatever else stays unknown;
  - `Some(true)` when every structure that could cover it was examined and none does;
  - `None` otherwise: no kept declaration covers it, and a structure that the probe could not examine, keep or read could.

  Reading checks the value against the declarations, as the second review of the third slice's first part asked, which read a declaration of the scope `CodecPrivateData` beside `Some(true)`: such a declaration covers the configuration, so the value is `Some(false)`, and a declaration of the scope `Unread` could cover it, so the value is not `Some(true)`.

**What falls short, and where it is recorded.** As the maintainer chose at the tenth review, protection belongs to the stream's declaration: a Matroska `TrackEntry` holds its `ContentEncodings`, and an ISO sample entry holds its `sinf`. So discovery records every shortfall of protection, as it records a declaration that it could not keep (plan section 8.3). This covers each of these causes:

- the input's end, a limit, the reach of a forward-only source or a source failure kept the probe from examining a structure that can declare protection in full;
- the retained-data limit kept it from keeping a declaration, or the state of a sample description;
- the settings that a "next" encoding covers stayed undecoded although this build could decode them: the feature that would undo their compression is off, the decompression limit stopped their inflate, or their data do not inflate, which makes them damaged (below);
- an order that two encodings of a track have, or one whose length no number has, leaves open which encoding covers settings or comes first (**A repeated order** below).

Then:

- discovery is incomplete;
- its `PartReason` names the stream with `stream()`, and a reason of `TruncatedInput`, `RangeUnavailable`, `LimitExhausted` with the limit named, `FeatureDisabled` with the feature named, `DamagedStructure` for covered data that do not inflate, as the twelfth review asked, and for an order that is repeated or whose length no number has, or `SourceFailed`;
- the record keeps the first reason of discovery, and the counter's `first_stopped()` names discovery unless an earlier part met it first.

**A source that fails during protection.** As the eleventh review asked, a source failure is one of these causes. It ends the probe with an error, and the partial report of that error (section 5.5) has discovery incomplete with the reason `SourceFailed`. That `PartReason` names the stream with `stream()` and the source that failed with `source_identifier()`, so the partial report says both which stream's protection was left unknown and which source failed. The error keeps the I/O error (section 10.1). A report that a probe returns never holds this reason.

So `is_complete()`, an entry's outcome and `--strict` agree, since each reads the discovery status. `is_fully_examined()` is false for each such cause, unless what the probe did read already settles the protection that the unread part could declare, as an encryption algorithm read as 0 does (below). Discovery records the cut all the same, since the declaration was not read in full. `is_fully_examined()` can also be false by design, for a declaration that this version cannot read at all, as an encryption under a "next" encryption below. Nothing fell short there, so no part records it, and the report can still be complete, as plan section 8.3 lets a file with an encrypted stream be.

A `ProtectionDeclaration` has:

- `scheme() -> Option<&ProtectionScheme>`, the scheme as written with its namespace. A `ProtectionScheme` has `namespace() -> &ProtectionSchemeNamespace` and `value() -> &str`, spelled as a raw code is (section 6.4), as the thirteenth review asked. The namespaces of `0.1.0` are `IsoSchemeType`, the `scheme_type` of an ISO `schm` box, four bytes in lowercase hexadecimal, and `MatroskaContentEncryptionAlgorithm`, a `ContentEncAlgo` in canonical decimal, such as `"5"` for AES (RFC 9559 section 5.1.4.1.31.9). G5.2 and G6.2 confirm them, and later phases add theirs;
- `scope() -> &ProtectionScope`, which is one of:
  - `Packets`, every packet of the stream;
  - `CodecPrivateData`;
  - `SampleDescription`, the packets that use one sample description;
  - `EncodingSettings`, the settings of another content encoding;
  - `Other`, a scope that the file states and this version does not know;
  - `Unread`, a scope that the probe could not read, because the input, a limit, the reach of a forward-only source or a source failure ended the structure before it (below);
- `sample_description_index() -> Option<u64>`, for the scope `SampleDescription`. It counts from 1 and lies within the protection's `sample_description_count()` when that is present, since an index outside names no description; as the maintainer chose at the third review of the skeleton's first slice, reading refuses another, as it refuses such an entry of `sample_descriptions()`. Reading does not compare an entry's state with the declarations, since the retained-data limit can drop a declaration whose description's state is kept;
- `has_next_encoding() -> Option<bool>`, for the scope `EncodingSettings`: whether the track has a next encoding, whose settings the declaration protects. It is `Some(true)` where that encoding was established, `Some(false)` where the encodings were read whole and none is next, and absent where neither was established. The next encoding is the one with the next order down (RFC 9559 section 5.1.4.1.31.2), so an encoding that a cut left unread, or whose order it did, can be it. So it is established only where the `ContentEncodings` were read whole, or where an encoding was read whose order is one less, since no other can lie between them. Without this flag an absent order would say both that there is none and that it is not known (the maintainer's choice at the review of plan revision 316). It is absent too from each such declaration of a track that repeats an order, and where the length of an order is one that no number has, unless an encoding has the order directly below (**A repeated order** below; the reviews of plan revisions 366 and 367). Where the flag is absent, discovery has the reason that kept the encodings from being read, or `DamagedStructure` for such an order, with the stream. `is_fully_examined()` is false then as well, unless what was read settles the protection: a next encoding whose type is a compression declares none, so where nothing else can follow it, a cut ahead of its order leaves this flag alone open (the review of plan revision 317);
- `encoding_order() -> Option<u64>`, for the scope `EncodingSettings`. It is the `ContentEncodingOrder` of the next encoding, whose `ContentCompression` or `ContentEncryption` the declaration protects, and is present exactly where `has_next_encoding()` is `Some(true)`. It can be any 64-bit integer (RFC 9559 section 5.1.4.1.31.2). Reading judges each declaration by itself. Which orders the declarations of one track can have together follows from orders that are unique, which a damaged file can break, so only [the consistency check](consistency-check.md) asks for that (its section 6; the gate review of plan revision 366). The serialized form writes one beyond 2^53 − 1 as `encoding_order_exact`, a decimal string (`json-output.md` section 5.5; the maintainer's choice at the review of plan revision 314).

**Matroska.** Only an encryption declares protection: a `ContentEncoding` whose `ContentEncodingType` is 1, with a nonzero `ContentEncAlgo` (RFC 9559 5.1.4.1.31.4 and 5.1.4.1.31.9; field guide section 4.1).

- Its `ContentEncodingScope` is a bit field (5.1.4.1.31.3, Table 21), so such an encoding gives one declaration for each bit it sets, each with the same scheme.
- RFC 9559 discourages the "next" scope and still permits it, so it is read (plan Phase 5, task 8).
- A bit that a later registration defines, and that this version does not know, gives a declaration of the scope `Other`, and the bit stays in the details.
- A compression, header stripping included, declares no protection, and neither does an encryption whose algorithm is 0, "not encrypted". Both stay in the details (section 11.4), so a clear track that is only compressed has no `Protection`.
- **An encoding whose settings a "next" encoding covers.** The "next" bit covers only the data inside the next encoding's `ContentCompression` or `ContentEncryption` (Table 21). Its `ContentEncodingType` and `ContentEncodingScope` are siblings of those elements, so the probe reads them whatever covers the rest. Plan Phase 5, task 8 decodes the covered settings first, before that encoding is used. As the eleventh review asked, what the probe can then read depends on the encoding whose "next" bit covers them, called the first encoding here:
  - **Settings that this build recovers.** The first encoding is a compression that this build undoes, zlib with the `zlib` feature on or header stripping, which needs no feature (plan Phase 5, task 8), or an encryption whose algorithm is 0, which changes nothing (Table 24). The probe undoes it on the covered data, charged to the budget as every transformation is, and reads the next encoding's settings as those of any encoding: an encryption with a nonzero algorithm declares protection for its own scope, and the details keep its algorithm. Section 11.4 has the place of the notes and the warnings of elements that a compression held. An inflate that the decompression limit stops leaves the settings unread, a shortfall with `LimitExhausted` naming `DecompressedOutput`. It is that of the stream alone: the track entry was read whole, the probe goes on to the tracks behind it, and discovery has no reason without a stream for it, unlike a limit that ends the walk inside an entry (plan Phase 5, task 8; the review of plan revision 314). Covered data that do not inflate are damaged, a shortfall with `DamagedStructure` and a diagnostic.
  - **A disabled feature.** The first encoding is a zlib compression, and the `zlib` feature is off. Enabling the feature would read the settings, so their loss is a shortfall, as `CompressionUnavailable` is not final (section 5.4): discovery is incomplete for the stream, with `FeatureDisabled` naming `Zlib`.
  - **An encoding that this version cannot undo.** The first encoding is an encryption with a nonzero algorithm, which this version never undoes, or a compression by bzlib or lzo1x (section 5.4). No option of this version would read the settings, so nothing falls short, and no part records it.

  Where the settings stay undecoded, in the last two cases or after a recovery that failed, where a cut left the first encoding's type or algorithm unread (below), or where an order that is repeated or not known leaves open which encoding covers them (**A repeated order** below), the details keep the next encoding's order, type and scope, with its algorithm absent (section 11.4). What the settings would decide stays unknown:
  - **An encryption** declares protection only with a nonzero `ContentEncAlgo`, which the covered data holds. So it gives no declaration, and `is_fully_examined()` is false: by design under an encoding that this version cannot undo, and as the recorded shortfall otherwise. A first encoding that is itself an encryption declares protection of its own only as any encryption does, with a nonzero `ContentEncAlgo` that the probe read, as the twelfth review asked: its declaration is of the scope `EncodingSettings`, with this encoding's order where `has_next_encoding()` is `Some(true)`, and still says that the settings are protected. A first encoding of type encryption whose algorithm a cut left unread gives no declaration, since its algorithm can still be 0 (below), and one whose algorithm is 0 is a recovery (above). A compression declares nothing of its own. Where the covered encoding's scope includes `CodecPrivate`, `is_configuration_clear()` is absent, unless another declaration already covers the configuration. Then it is `Some(false)`, as the tenth review asked. A first encoding whose scope sets both `Private` and `Next` is such a case: its own declaration of the scope `CodecPrivateData` protects the configuration, whatever the next encoding would add (Table 21).
  - **A compression** declares no protection whatever its algorithm, so `Protection` is as complete as the other encodings leave it. Its algorithm is unknown, so the bytes it covers cannot be undone. Where its scope covers the bytes that hold the codec header, Phase 5 fixes the header state. The diagnostic cannot name the algorithm, which the probe never read. It says that the algorithm lies under the encoding before it, and names only what the probe observed: each encoding's order where it was read, and the first encoding's algorithm, or the feature that would undo it, where those are known. A field of the first encoding that a cut left unread is named as unread, never given a value, as the twelfth review asked.
- **Each field as observed.** As the tenth review asked, the probe keeps every field of an encoding that it read, whatever it could not read, and the details keep them (section 11.4). A diagnostic names each field that it could not read, with the encoding's order where that was read. As the twelfth review asked, two cases are kept apart:
  - **A field that a cut left unread.** The input, a limit, the reach of a forward-only source or a source failure ended the `ContentEncoding` before it, so the element that holds the field was interrupted while it was read. The rules below apply, and the reason is the cut's.
  - **Settings that stayed undecoded.** The element that holds them, a `ContentCompression` or `ContentEncryption` that a "next" encoding covers, was read in full, and its payload could not be interpreted: the feature that would undo the first encoding is off (`FeatureDisabled`), the decompression limit stopped the inflate (`LimitExhausted` naming `DecompressedOutput`), the data do not inflate (`DamagedStructure`), an order that is repeated, or whose length no number has, leaves open whether the first encoding covers them (`DamagedStructure`), this version cannot undo the first encoding, which records nothing (above), or a cut left the first encoding's type or algorithm unread, which is that encoding's cut, recorded with its reason. The fields inside the payload are absent, and the diagnostic says why they could not be decoded. No field of the covered element was cut off.

  A field that an encoding read in full omits takes its default (section 11.3): `ContentEncodingType` 0, a compression, and `ContentEncodingScope` 1, the block (5.1.4.1.31.3 and 5.1.4.1.31.4). So:
  - **The type was read, and the scope was not.** A compression still declares no protection, so `Protection` is as complete as the other encodings leave it. The bytes it covers are unknown, so Phase 5 fixes the header state of a stream whose codec header it might cover. An encryption whose nonzero algorithm was read gives a declaration of the scope `Unread`, with its scheme. `is_fully_examined()` is then false, and `is_configuration_clear()` is absent unless another declaration covers the configuration. An encryption whose algorithm was not read gives no declaration, since its algorithm can still be 0.
  - **The scope was read, and the type was not.** Unless an algorithm of 0 settles it (below), the encoding could be an encryption, so it gives no declaration, and `is_fully_examined()` is false. The details keep the scope. Where it includes `CodecPrivate`, `is_configuration_clear()` is absent unless another declaration covers the configuration.
  - **Neither was read.** The encoding gives no declaration. Unless an algorithm of 0 settles it (below), `is_fully_examined()` is false, and `is_configuration_clear()` is absent unless another declaration covers the configuration.
  - **An algorithm of 0 read before the cut.** EBML fixes no order among the children of a master element (RFC 8794 fixes only where a `CRC-32` element stands), so a `ContentEncryption` can come before its sibling `ContentEncodingType`. As the eleventh review asked, an encoding whose `ContentEncryption` was read with a `ContentEncAlgo` of 0, or read in full without one, which then takes its default 0 (5.1.4.1.31.9), declares no protection whatever its type: as an encryption its data are not encrypted (Table 24), and as a compression it ignores its `ContentEncryption` (5.1.4.1.31.8). So, whether its type, its scope or both were cut off, it gives no declaration, and it leaves `is_fully_examined()` and `is_configuration_clear()` to the other encodings and to the rest of what the cut left unread, such as a later encoding of the same `ContentEncodings`. An encoding whose type was not read can still be a compression, so Phase 5 fixes the header state of a stream whose codec header it might cover.

  In each case the cut is a shortfall, which discovery records with the stream (above), and a diagnostic names each unread field.
- **A repeated order.** The orders of a track have to be unique (5.1.4.1.31.2), but a damaged file can repeat one, as where two encodings both leave theirs out, whose default is 0. Nothing then says which of them comes first, and the probe does not guess (plan Phase 5, task 8; the gate review of plan revision 366):
  - The details keep every encoding. A warning stands at the first one in the file that repeats an order, and discovery has `DamagedStructure` with the stream.
  - No declaration of the scope `EncodingSettings` in the track has `has_next_encoding()`.
  - Data are undone only where no two of the encodings that cover them have one order. An encryption whose algorithm was read as 0 does not count, since it changes no byte.
  - An encoding with the "next" bit covers the settings of one clear next encoding only where no other one has its order and only one has the next order down. Otherwise the settings of each encoding that can be the next one stay undecoded, unless the covering encoding is an encryption whose algorithm was read as 0. So of two encryptions with the "next" bit and one order neither declares anything, and `is_fully_examined()` is false.
  - An order whose length no number has is not known, as one that a cut left unread, and leaves the same open, but for a next encoding with the order directly below (`has_next_encoding()` above).

A later format that protects a range of packets adds an accessor to `ProtectionDeclaration` (rule 6).

**`Timecode`** (F23): `frame_number() -> i64`, `rate() -> Rational`, `nominal_frames_per_second() -> u64`, `is_drop_frame() -> bool`, `wraps_at_24_hours() -> bool`, and `label() -> TimecodeLabel` with `is_negative()`, `hours()`, `minutes()`, `seconds()` and `frames()`. `Display` writes `01:00:00:00`, with `;` before the frames of a drop-frame timecode. `nominal_frames_per_second()` is at least 1, so that the label counts at the rate that the accessor gives, as the second review of the skeleton's first slice asked, where `label()` had counted a rate of 0 as 1: a source that declares a nominal rate of 0 has no start timecode, and a diagnostic says why, and reading refuses a timecode whose rate is 0 (section 12).

### 6.4 Codec and format identity

**`CodecInformation`**, from `Stream::codec()`:

| Accessor | Returns | Field guide (section 3.3) and notes |
|---|---|---|
| `codec()` | `Option<&Codec>` | `codec`; absent only while the codec is unresolved, when the description that the fields describe is established and the probe could not read or keep it, or when the input never named a codec (below) |
| `candidates()` | `&[CodecCandidate]` | While the description of the first sample is unproven, each description that could hold it and that the probe read and kept, in index order; empty otherwise (below) |
| `has_every_candidate()` | `bool` | Whether the probe read and kept every description that the fields need: false when one is missing, including the one that the first sample is known to use and the fallback of a track without samples, and true otherwise (below) |
| `name()` | `Option<&str>` | `name`: the library's name for a known codec; absent for an unknown or unresolved one |
| `raw_identifiers()` | `&[RawCodecIdentifier]` | `raw_identifiers`: those of the reported description, and while it is unproven, every candidate's, in candidate order. Each has `namespace() -> &CodecNamespace` (`MatroskaCodecIdentifier`, `RiffFourCharacterCode`, `WaveFormatTag`, `WaveSubformat`, `IsoSampleEntry`, `Mpeg4ObjectType`, `QuickTimeCode` and the namespaces of later phases) and `value() -> &str`, the code as written in the spelling of its namespace (below) |
| `profile()`, `profile_provenance()` | `Option<&Profile>`, `Option<&Provenance>` | `profile` |
| `level()`, `level_provenance()` | `Option<&Level>`, `Option<&Provenance>` | `level` |
| `tier()`, `tier_provenance()` | `Option<&Tier>`, `Option<&Provenance>` | `tier` |
| `codec_string()` | `Option<&str>` | `codec_string` (F5) |

**The spelling of a raw code.** As the maintainer chose at the thirteenth review, `value()` spells each code by its namespace, so a code has exactly one spelling and keeps every byte:

- a text code, a Matroska `CodecID`, is its text, as in `V_MPEG4/ISO/AVC`, once the null octets that may end an EBML string are removed (RFC 8794 section 13), so `A_OPUS` followed by a null octet is `A_OPUS` and names Opus, as the fourteenth review found;
- a code of bytes, the four bytes of an ISO sample entry, a QuickTime code or a RIFF four-character code, or the 16 bytes of the `SubFormat` GUID of an extensible WAVE format, `WaveSubformat`, which the maintainer chose at the fourteenth review to name in `0.1.0`, is those bytes as stored in lowercase hexadecimal, two digits a byte: `61766331` for `avc1`, and `00000000` for the code of an uncompressed RIFF bitmap, which no text would keep;
- a coded number, a WAVE format tag of 16 bits or an MPEG-4 object type of 8 bits, is canonical decimal, as in `85`.

A namespace that a later phase adds spells its codes by the same three rules.

Two raw identifiers are therefore equal exactly when their namespaces and values are, which is the test of two candidates of `Codec::Unknown` below. What remains of a `CodecID` holds printable ASCII only (RFC 8794 section 7.4). A remainder with any other byte is damaged: its value has U+FFFD in place of each such byte and the typed details keep the stored bytes, in `codec_identifier_data()` of the track (section 11.4), and since a Matroska track has no sample descriptions, it never decides whether two candidates name one codec. A code of a namespace that a newer version wrote is kept as written. Reading checks the spelling of every known namespace (section 12): a `MatroskaCodecIdentifier` holds printable ASCII and U+FFFD only, the one text that its decoder writes, so an emoji or a null there fails.

**Which description the codec fields describe.** An ISO track can declare several sample descriptions. Plan Phase 6, task 7 decides which one the codec fields describe, in three cases:

- **The first sample's description is established.** The fields describe it, and `candidates()` is empty. The probe may still have failed to read that description, or to keep it within the retained-data limit, as when the first fragment selects description 2 after the limit kept only description 1. No other description can hold the first sample, so a kept one is no candidate and lends nothing. `codec()`, `name()` and every field that the description supplies are absent, `candidates()` is empty, `has_every_candidate()` is false, and the details keep the index (below).
- **The track is proven to have no sample,** as an initialization segment on its own is once the probe has examined all of it: empty sample tables, and no fragment up to the end of the input. The fields describe the first declared description, as a fallback that the details label, and `candidates()` is empty. Nothing is unresolved: no sample exists that could select another description. The probe can still have failed to keep that description within the retained-data limit, while the sample tables proved the track empty. Then `codec()`, `name()` and every field that the description supplies are absent, `candidates()` is empty and `has_every_candidate()` is false, as for a known description that was lost; the details still label the fallback.
- **Otherwise the first sample's description is unproven.** A description may have been observed in use while the first sample's selection was not, or the probe stopped before it could establish either, as a read limit that ends before the first fragment does. The fields that depend on the first sample are unresolved. `candidates()` lists each description that could hold the first sample, and the details say which descriptions were observed in use. A stopped probe has not observed a description in use, yet the first sample can still select any declared one, so no fallback applies.

Any declared description can hold the first sample until the selection is established. A probe can fail to read a description, because the input or a limit cut the sample descriptions short, or fail to keep one within the retained-data limit. `candidates()` then lacks it, and `has_every_candidate()` is false.

**The index in the details.** The ISO family's details keep the selection once it is established, whether or not the probe kept the description it selects. `IsoBaseMediaDetails::track(stream_index)` gives a track's details. Their `first_sample_description_index() -> Option<u32>` is the `sample_description_index` that selects the first sample's description, at its coded width: from the sample-to-chunk table, the track-extends default or a track-fragment override (ISO/IEC 14496-12:2015, 8.7.4, 8.8.3 and 8.8.7). It is absent while the selection is unproven, and for a track proven to have no sample, whose fallback the details label. So three cases that all have no codec, no candidates and `has_every_candidate()` false read apart in the details: a known description that was lost has its index, a lost fallback of a track without samples has its label, and an unresolved selection whose candidates were all lost has neither. In each, the stream's headers are cut short with the limit or the truncation named (section 5.4). Phase 6 designs the rest of these details.

A `CodecCandidate` has `sample_description_index() -> u64`, `codec() -> &Codec` and `raw_identifiers() -> &[RawCodecIdentifier]`. Its identifiers are its own, so a protected entry's code and the code of its original format stay with their description. In the third case, as the maintainer chose on 2026-11-22, a missing codec is `None`, as every missing value is (section 1, rule 2):

- **Every candidate is listed, and they name one codec.** `codec()` is that codec, and only the fields on which the candidates differ stay absent. Two candidates of `Codec::Unknown` name one codec only when their raw identifiers are the same as well.
- **Otherwise.** `codec()` and `name()` are absent. Profile, level, tier, codec string and every field that a codec header supplies stay absent. So two different codecs that this version does not know never merge into one, and a description that the probe did not read never counts as agreeing.

**Reading checks the agreement**, as the review of the third slice's first part asked, which read H.264 candidates beside the codec Opus: the candidates rise strictly in `sample_description_index()`, each from 1, read alone too; beside candidates, `codec()` is their one codec exactly when `has_every_candidate()` is true and they name one, and absent otherwise; without candidates, a codec is absent while `has_every_candidate()` is false; and without a codec, no profile, level, tier or codec string is present. The raw identifiers agree too, as the second review of that part asked, which read one H.264 candidate with the ISO code of `avc1` beside no raw identifier: beside candidates, `raw_identifiers()` is every candidate's, in candidate order, and without candidates and without a codec it is empty, since the input named no codec or the description that names it was not read or kept. As the fourth review of that part asked, which read an MP4 stream without every candidate beside a parsed header, and a candidate of description 2 in a Matroska stream and in an MP4 stream that declares one description: a codec that misses a description has a header state that is not final, since the missing description cuts the headers short (section 5.4), read alone too; and inside a report, a candidate stands in a format with sample descriptions and names one within the count that the stream's protection declares, when that count is known, as a reference owned by a sample description does (section 6.12), while a stream of a format without them has every candidate, since it has none. A format of a newer version is not checked.

`Codec::Unknown` keeps its one meaning: the file named a codec that this version does not know.

`Profile`, `Level` and `Tier` are the same shape for every codec: `name() -> Option<&str>`, the specification's name such as "High", "3.1" or "1b"; and `code() -> Option<&str>`, the coded value as written, such as `100`. `Display` writes the name, or the code without one. The codec-specific values stay in the codec details.

**`Codec`** has one variant for each codec of plan section 4.2 that a registry of `0.1.0` names, parsed or identified only, named as commonly written. The codec registry of plan Phase 4, task 2, fixed the list on 2026-12-11, one variant per codec of a family that section 4.2 lists as one row, as the maintainer chose then:

- video: `H264`, `H265`, `H266`, `Av1`, `Vp8`, `Vp9`, `Mpeg1Video`, `Mpeg2Video`, `Mpeg4Visual`, `H263`, `Vc1`, `Theora`, `Dirac`, `ProRes`, `Dv`, `Ffv1`, `MotionJpeg`, `WindowsMediaVideo7`, `WindowsMediaVideo8`, `RealVideo1`, `RealVideoG2`, `RealVideo8`, `RealVideo9` and `UncompressedVideo`;
- audio: `Aac`, `MpegAudio`, `Ac3`, `EnhancedAc3`, `Ac4`, `Dts`, `DtsUhd`, `TrueHd`, `MeridianLosslessPacking`, `Flac`, `Opus`, `Vorbis`, `Alac`, `Pcm`, whose samples are linear or the A-law and µ-law of ITU-T G.711, `Amr`, `AmrWideband`, `Evrc`, `Qcelp`, `Smv`, `WavPack`, `Tta`, `Speex`, `WindowsMediaAudio`, `WindowsMediaAudioProfessional`, `WindowsMediaAudioLossless`, `WindowsMediaAudioVoice`, `RealAudio1`, `RealAudio2`, `Cook`, `Sipro`, `Atrac3` and `RealAudioLossless`;
- subtitles: `WebVtt`, `PlainText`, the text cues of Matroska's `S_TEXT/UTF8` and `S_TEXT/ASCII`, `SubStationAlpha`, `AdvancedSubStationAlpha`, `Usf`, `Kate`, `ThreeGppTimedText`, `QuickTimeText`, `Ttml`, `Pgs`, `VobSub`, `DvbSubtitle`, `HdmvTextSubtitle`, `Cea608` and `Cea708`;
- buttons: `VobButtons`.

Each later phase adds its codecs, such as `SubRip` with the SubRip files of plan Phase 14. A code of a codec outside section 4.2, such as a legacy four-character code, gives `Codec::Unknown` with the code kept. Two variants are special:

- `Codec::Unknown`: the file names a codec that this version does not know. `raw_identifiers()` keeps what it wrote.
- `Codec::Unrecognized(UnrecognizedValue)`: a serialized name that a newer version wrote. The library never produces it itself.

`Codec` has `name() -> Option<&str>`, the library's name, which is absent for `Unknown` and `Unrecognized`; `CodecInformation::name()` returns the same. `kind() -> Option<StreamKind>` is the kind a codec implies when the container states none. `CodecInformation` displays the codec's name, or for a codec that a newer version wrote, the serialized name that it wrote, as the maintainer chose at the twelfth review. Without either, it displays the first raw identifier as written, so a listing shows an unknown codec by what the file called it, in the spelling of its namespace, such as `66757431` for the ISO code `fut1` (section 15.1). A codec of a newer version can have no raw identifier, as a codec identified from its content has none, so its own name keeps it from reading as unread: `Unrecognized("future_codec")` displays `future_codec`. An `Unknown` codec without a raw identifier, which the library never produces and a record of another writer can hold, displays "an unknown codec". "A codec that was not read" is only for an absent codec (below). An unresolved codec displays each candidate in the same way, by its codec's name or serialized name, or else its own first raw identifier, separated by " or ", such as "H.264 or H.265". When a candidate is missing, the display ends with "or a description that was not read". With no candidate kept, as for a known description or a fallback that was lost, the display is "a description that was not read".

**A codec that the input never named.** A Matroska track entry cut short before its `CodecID` is still reported (section 11.4), and so is any stream of a format without sample descriptions whose codec identifier the input, a limit, the reach of a forward-only source or a source failure cut off. As the tenth review asked, its `CodecInformation` is:

- `codec()` and `name()` absent, and `raw_identifiers()` empty, since the file named nothing;
- `candidates()` empty and `has_every_candidate()` true, since the stream has no sample descriptions;
- every field that a codec would supply absent;
- displayed as "a codec that was not read", which the CLI's stream line shows (`cli.md` section 8.3).

`Codec::Unknown` never stands for this case, since the file named no codec that this version could fail to know. The stream's header state says that the header was cut short (section 5.4), and the details keep the elements read before the cut.

**A description cut off before its format code.** As the eleventh review asked, the rule above never applies to a track with sample descriptions, such as an ISO track. There the codec identifier is a description's format code, and a description cut off before it is a description that the probe could not read. The three cases of the description that the fields describe decide (above). A track whose first sample is known to select that description has no codec, no name, no identifiers and no candidates, `has_every_candidate()` false and the index in the details, and displays "a description that was not read". While the selection is unproven, the description is a missing candidate.

**`Format`** has one variant per entry of the detection inventory frozen at G3.5, and one per family. The fifty entries of `0.1.0`, in the inventory's order (`detection.md` sections 3 and 9), are `Matroska`, `WebM`, `Mp4`, `ThreeGpp`, `ThreeGpp2`, `F4v`, `QuickTime`, `Avi`, `MicroDvd`, `VobButtons`, `Amr`, `Ogg`, `Flac`, `MpegTransportStream`, `MpegProgramStream`, `Wave`, `Rf64`, `Bw64`, `Wave64`, `CoreAudioFormat`, `MpegAudio`, `Adts`, `Adif`, `Ac3`, `EnhancedAc3`, `Dts`, `TrueHd`, `Tta`, `WavPack`, `H264`, `H265`, `H266`, `Av1`, `MpegVideo`, `Vc1`, `Dirac`, `Dv`, `Ivf`, `Flv`, `RealMedia`, `RealAudio`, `Asf`, `SubRip`, `SubStationAlpha`, `WebVtt`, `Usf`, `VobSub`, `Pgs`, `HdmvTextSubtitle` and `DvdVideo`, each with its serialized name (`json-output.md` section 6.1); a later release appends its own. The families `IsoBaseMedia` and `Riff` are reported when detection is certain of the family only (plan section 8.6). `Format::Unrecognized` is the catch-all. Its accessors:

- `name() -> &str`;
- `support() -> Option<SupportLevel>`, which is `Probed` or `DetectOnly`, and absent for a format that a newer version wrote. `SupportLevel` is a model type with its own serialized form (section 3.3), so it has the catch-all of section 1, rule 5, which only reading a value that a newer version wrote gives, and `as_str()`: `probed` or `detect_only`, the names that the CLI's detection block shows (`cli.md` section 8.5);
- `is_family() -> bool`, false for such a format;
- `family() -> Option<Format>`, such as `IsoBaseMedia` for `Mp4`.

### 6.5 `VideoInformation`

| Accessor | Returns | Field guide (section 3.4) and notes |
|---|---|---|
| `coded_size()`, `visible_size()`, `display_size()` | `Option<Size>` | With `_provenance()` each. For single-track stereo, `display_size` describes one view. |
| `pixel_aspect_ratio()` | `Option<Rational>` | The shape of a visible pixel as presented (F26), with `_provenance()` |
| `display_aspect_ratio()` | `Option<Rational>` | With `_provenance()`; never from a rounded size |
| `frame_rate()`, `frame_rate_mode()`, `frame_rate_provenance()` | `Option<Rational>`, `&FrameRateMode`, `Option<&Provenance>` | Frames per second. `FrameRateMode` is `Constant`, `Variable` or `Unknown`. |
| `bit_depth()`, `bit_depth_provenance()` | `Option<&BitDepth>`, `Option<&Provenance>` | `common() -> Option<u64>`, the shared precision; `components() -> &[ComponentDepth]`, each with `component() -> &Component` (`Luma`, `Chroma`, `Red`, `Green`, `Blue`, `Alpha`) and `bits() -> u64`. Every component must agree with the common precision when present. Repeated entries for the same known component must agree even without a common precision |
| `chroma_format()`, `chroma_format_provenance()` | `Option<&ChromaFormat>`, `Option<&Provenance>` | `Monochrome`, `Chroma420`, `Chroma422`, `Chroma444`, `Chroma411`, `Other(ChromaSubsampling)` and, from Phase 5, task 6, `Asymmetric(AsymmetricChroma)` |
| `scan_type()`, `scan_type_provenance()` | `Option<&ScanType>`, `Option<&Provenance>` | `Progressive` or `Interlaced` |
| `field_order()`, `field_order_provenance()` | `Option<&FieldOrder>`, `Option<&Provenance>` | `TopFieldFirst` or `BottomFieldFirst` |
| `color()` | `Option<&ColorDescription>` | `primaries()`, `transfer_characteristics()`, `matrix_coefficients()`, each `Option<u8>`, an ITU-T H.273 code point; `range() -> Option<&ColorRange>` (`Limited`, `Full`). Each component has its own provenance: `primaries_provenance()`, `transfer_characteristics_provenance()`, `matrix_coefficients_provenance()` and `range_provenance()`, each `Option<&Provenance>`. An override supplies only the components it states (field guide section 2), so a QuickTime `nclc` atom can declare the first three while the codec header gives the range. |
| `mastering_display()` | `Option<&MasteringDisplay>` | `red()`, `green()`, `blue()` and `white_point()`, each `Option<&Chromaticity>`, absent when the file states neither coordinate; a `Chromaticity` has `x_coordinate()` and `y_coordinate()`, the CIE 1931 coordinates x and y, each `Option<Rational>`, with `x_coordinate_provenance()` and `y_coordinate_provenance()`, each `Option<&Provenance>`. The coordinates are spelled out because R32 allows no name of a single letter, as the guidelines checklist of task 6 found. `maximum_luminance()` and `minimum_luminance()` are `Option<Rational>` candelas per square meter, with `maximum_luminance_provenance()` and `minimum_luminance_provenance()`. Matroska stores every one of these values as an element of its own (RFC 9559 5.1.4.1.28.31 to 5.1.4.1.28.40), so any subset can be present, and each value has its own provenance (below). |
| `content_light_level()` | `Option<&ContentLightLevel>` | `maximum_content() -> Option<u64>`, `maximum_frame_average() -> Option<u64>`, candelas per square meter, with `maximum_content_provenance()` and `maximum_frame_average_provenance()`, each `Option<&Provenance>` (below) |
| `dynamic_range()` | `Option<&DynamicRange>` | F6: `transfer() -> Option<&DynamicRangeTransfer>` (`Standard`, `PerceptualQuantizer`, `HybridLogGamma`); `marks() -> &[DynamicRangeMark]` (`DolbyVision` and later marks), whose profile and level stay in the details |
| `rotation()`, `rotation_provenance()` | `Option<&Rotation>`, `Option<&Provenance>` | F7: `Upright`, `Clockwise90`, `Clockwise180`, `Clockwise270`, with `degrees() -> Option<u16>`, absent for a value that a newer version wrote; reported, never applied |
| `stereo_mode()` | `Option<&StereoMode>` | `layout() -> &StereoLayout`, one variant per value of the Matroska stereo table, and `code() -> &str` as written |
| `projection()` | `Option<&Projection>` | `kind() -> &ProjectionKind` (`Rectangular`, `Equirectangular`, `Cubemap`, `Mesh`); `yaw()`, `pitch()` and `roll()` in degrees as `Option<Rational>` |
| `embedded_alpha()`, `supplemental_alpha()` | `Option<bool>` | An eligible header supplies embedded alpha, including `Some(false)`. The container supplies supplemental alpha independently |

**Chroma sampling.** `ChromaSubsampling::horizontal()` and `vertical()` each return a positive `u64` factor in luma sample intervals (field guide section 3.4). Use a named format for a known pattern. `Other` holds one pair shared by Cb and Cr for every other symmetric pattern. For 4:4:0 both VP9 and FFV1 give (1, 2). `AsymmetricChroma::blue_difference()` (Cb) and `red_difference()` (Cr) each return `&ChromaSubsampling`. The two pairs must differ on at least one axis. Source units stay in the details. A pair copied from either component can match a named format. Serializing that pair as `Other` fails.

**Field provenance.** The five video pairs above for bit depth, chroma format, scan type, field order and rotation and the two audio pairs below for sample format and immersive signaling follow section 7. Select one source per field. Scan type and field order can have different origins. Progressive scan rules out either known field order. A normalized bitstream claim requires an eligible header for every precedence check, including an oversized quantity in a different field. If the retained syntax proves the header malformed, none of its fields can supply a normalized bitstream value. If the container and codec disagree on media kind, keep the classification and independent declarations. Which header gives which field, and from which sources a field can come, is what this version reads ([the consistency check](consistency-check.md) sections 3 to 5 holds the probe to it). A reader keeps a familiar value and origin that a later version took from elsewhere (JSON guide section 9). A matrix or range from the container retains its own provenance. A normalized `ColorDescription` omits any component whose H.273 code is 2 (unspecified), regardless of source. The normalized values must still agree with each other. In particular, `embedded_alpha() == Some(false)` rules out a bitstream depth for `Component::Alpha`. A `Monochrome` format and a depth for `Component::Chroma` conflict only when both origins are `Bitstream`. Matroska's planar roll gives `Declared` rotation and the ISO family's composed matrices give `Derived` rotation (Phase 6).

**The origin of each value of a high dynamic range.** The container comes first for the mastering display and the content light level, then the parsed header (field guide section 3.4), and an override supplies only the values it states (field guide section 2). So one structure can hold values from both sources. A Matroska track can state `MaxCLL` while an HEVC header's SEI message supplies the maximum frame-average light level, or state only `PrimaryRChromaticityX` of the red primary. As the maintainer chose at the tenth review, each value therefore has its own provenance accessor, as each component of `color()` has: each coordinate of each `Chromaticity`, each luminance and each light level. A value that is absent has no provenance. The details keep each source's own values (section 11.3).

### 6.6 `AudioInformation`

| Accessor | Returns | Field guide (section 3.5) and notes |
|---|---|---|
| `sample_rate()`, `output_sample_rate()` | `Option<Rational>` | Hertz, with `_provenance()` each |
| `channel_count()` | `Option<u64>` | With `_provenance()`; the decoder's output |
| `channel_layout()` | `Option<&ChannelLayout>` | Below, with `_provenance()` |
| `bit_depth()` | `Option<u64>` | Bits per sample, with `_provenance()` |
| `sample_format()`, `sample_format_provenance()` | `Option<&SampleFormat>`, `Option<&Provenance>` | `encoding() -> &SampleEncoding` (`Integer`, `FloatingPoint`, `ALaw`, `MuLaw`), `is_signed() -> Option<bool>`, `byte_order() -> Option<&ByteOrder>` (`LittleEndian`, `BigEndian`) |
| `encoder_delay()`, `padding()` | `Option<u64>` | Samples per channel, with `_provenance()` each |
| `immersive()`, `immersive_provenance()` | `Option<&ImmersiveAudio>`, `Option<&Provenance>` | `kinds() -> &[ImmersiveKind]` (`Objects`, `IntermediateSpatialFormat`, `HeightChannels`); empty when the source states the signaling without its kind, as AC-4's indicator does for a presentation whose fields show no kind. For AC-4 and TrueHD bitstream signals the known kinds occur at most once each in the order `HeightChannels`, `IntermediateSpatialFormat`, `Objects`, even under a newer header layout |

**`ChannelLayout`**: `channels() -> &[ChannelPosition]`, one entry per channel in stream order, and `ambisonics() -> Option<&Ambisonics>`. A `ChannelPosition` has:

- `speaker() -> Option<&Speaker>`, an open set of named positions such as `FrontLeft` and `LowFrequency`. Plan Phase 3, task 10, adds the 18 speakers of a WAVEFORMATEXTENSIBLE channel mask, each named after its flag: `FrontLeft`, `FrontRight`, `FrontCenter`, `LowFrequency`, `BackLeft`, `BackRight`, `FrontLeftOfCenter`, `FrontRightOfCenter`, `BackCenter`, `SideLeft`, `SideRight`, `TopCenter`, `TopFrontLeft`, `TopFrontCenter`, `TopFrontRight`, `TopBackLeft`, `TopBackCenter` and `TopBackRight`, in the order of the mask's bits. Plan Phase 4, task 5, part 5a, adds the ten that Dolby's channel locations name and no flag holds, `WideLeft`, `WideRight`, `SurroundDirectLeft`, `SurroundDirectRight`, `VerticalHeightFrontLeft`, `VerticalHeightFrontRight`, `VerticalHeightFrontCenter`, `VerticalHeightSurroundLeft`, `VerticalHeightSurroundRight` and `LowFrequency2` (ETSI TS 102 366, table E.1.4 and annex I), as the maintainer chose then, with AC-3's surround pair at the sides; and part 5b adds the four that the Dolby TrueHD description names and no other speaker holds, `TopSideLeft`, `TopSideRight`, `ScreenLeft` and `ScreenRight`, its `Tsl`, `Tsr`, `Lsc` and `Rsc` (section 1.4, tables 10 and 11), and part 5d the three that AC-4's channel groups name and no other speaker holds, `BottomFrontLeft`, `BottomFrontRight` and `BottomFrontCenter`, its `Bfl`, `Bfr` and `Bfc` (ETSI TS 103 190-2, table A.27);
- `azimuth()` and `elevation()`, signed degrees as `Option<Rational>`, where the format gives coordinates;
- `ambisonic_component() -> Option<u64>`;
- `is_unassigned() -> bool`, for a channel that has no assigned position. Such a channel names no speaker and no coordinates, while it may hold an ambisonic component, which is no position.

As the fourth review of the third slice's first part asked, which read a two-channel stream with a layout of one position and an unassigned position at the front left, reading refuses both: a layout beside a channel count has one position for each output channel, the unassigned ones included, and an unassigned position names no position.

`Ambisonics` has `order() -> u64`, `channel_ordering() -> &AmbisonicChannelOrdering` and `normalization() -> &AmbisonicNormalization`. A layout that a format states only by a standardized code without an approved mapping stays in the details (F11).

For an Opus Ambisonic layout the ordering is `AmbisonicChannelOrdering::Acn` and the normalization is `AmbisonicNormalization::Sn3d`. Components start at zero. An optional non-diegetic stereo pair follows them. `SampleEncoding::ALaw` and `SampleEncoding::MuLaw` give neither signedness nor byte order and imply no linear bit depth. The reader rejects either companded encoding with a signedness flag, a byte order or a linear bit depth. For a PCM bitstream claim, an unfamiliar encoding leaves the header's signedness and byte order constraints in force. An unfamiliar byte order leaves the signedness check in force.

### 6.7 `SubtitleInformation`

| Accessor | Returns | Field guide (section 3.6) |
|---|---|---|
| `subtitle_kind()` | `Option<&SubtitleKind>` | `Text` or `Bitmap` |
| `text_encoding()` | `Option<&TextEncoding>` | `Utf8`, `Utf16LittleEndian`, `Utf16BigEndian`, `Utf32LittleEndian`, `Utf32BigEndian`, `Iso8859Part1`, `Windows1252`, `MacRoman`, and `Other(EncodingName)` for an encoding named as written |
| `canvas_size()` | `Option<Size>` | With `_provenance()` |
| `event_count()` | `Option<u64>` | Only when every event was examined |
| `time_range()` | `Option<TimeRange>` | Only when every event's end is established (F20) |

### 6.8 Chapters and their two timelines

A chapter keeps two kinds of time apart (plan section 8.5):

- **Segment time.** Every chapter reports its `start()` and `end()` as written, on the timeline of the segment that holds its media.
- **Playback time.** For ordered editions only. The edition has a `playback_duration()`, and each chapter a `playback_position()` on it.

The report's `duration()` is the segment's and is never replaced by an edition's playback duration.

**`ChapterEdition`**:

| Accessor | Returns | Field guide (section 3.7) and notes |
|---|---|---|
| `unique_identifier()` | `Option<&Identifier>` | Absent for structures without one (F18) |
| `origin()` | `&ChapterOrigin` | F18: the structure the edition came from: `MatroskaEdition`, `QuickTimeChapterTrack`, and from later phases `FlacCueSheet`, `VorbisChapterComments`, `AsfMarkers`, `DvdProgramChain` |
| `is_default()`, `is_ordered()`, `is_hidden()` | `Option<bool>` | |
| `has_linked_chapters()` | `Option<bool>` | `None` is "unknown" in the field guide's sense |
| `playback_duration()`, `playback_duration_provenance()` | `Option<Seconds>`, `Option<&Provenance>` | |
| `chapters()` | `&[Chapter]` | The top level, in stored order |
| `chapter_at(path: &[usize])` | `Option<&Chapter>` | The chapter that a path of child indexes names, from the top level down; a tag target's location gives such a path (section 6.9) |

**`Chapter`**:

| Accessor | Returns | Notes |
|---|---|---|
| `unique_identifier()`, `string_identifier()` | `Option<&Identifier>`, `Option<&str>` | `string_identifier()` is a textual identifier as written, such as a Matroska `ChapterStringUID` (RFC 9559 5.1.7.1.4.2), and stays its own text in JSON (section 12) |
| `start()`, `end()` | `Option<Seconds>` | Segment time; with `_provenance()` each. A point without an end keeps the end absent. |
| `segment_reference()` | `Option<&SegmentReference>` | `segment() -> &Identifier`, `edition() -> Option<&Identifier>`; the segment is never opened |
| `titles()` | `&[LocalizedText]` | |
| `is_hidden()`, `is_enabled()` | `Option<bool>` | |
| `playback_position()` | `Option<Seconds>` | Ordered editions only |
| `children()` | `&[Chapter]` | A probe bounds the nesting by the nesting-depth limit, which a caller can raise, and a document can hold a tree of any depth (section 12). No operation on the tree recurses on its depth (section 3.3). |

**An edition agrees with its chapters,** as the fourth review of the third slice's first part asked, which read an edition stated as unordered with a chapter's playback position and a derived playback duration, and an edition said to link no segment beside a chapter that identifies another segment. Playback time is for ordered editions only, so reading refuses an edition whose `is_ordered()` is `Some(false)` beside a `playback_duration()` or a chapter's `playback_position()`, while an edition whose order is unknown may have them. One link read is enough for `has_linked_chapters()` to be yes (field guide section 3.7), so reading refuses `Some(false)` beside a chapter, at any depth, with a `segment_reference()`. A yes beside no linked chapter reads, since the chapter that links may not have been kept.

### 6.9 Tags

**Identity and targets.** A `TagSet` keeps its target level, four lists of target references and its scope. All four lists empty means the whole file, but only once the probe read the target structure in full (plan section 8.5).

| Accessor of `TagSet` | Returns | Notes |
|---|---|---|
| `target_level()` | `Option<&TargetLevel>` | `value() -> Option<u64>`, `type_name() -> Option<&str>` |
| `stream_targets()`, `edition_targets()`, `chapter_targets()`, `attachment_targets()` | `&[TargetReference]` | The targets kept |
| `target_scope()` | `&TargetScope` | What the set describes, below |
| `native_scope()` | `Option<&NativeScope>` | The ISO family's scope (`File`, `Movie`, `Track`, `Media`) with its owner and its `meta` or `udta` source |
| `tags()` | `&[Tag]` | The top level, in stored order |
| `is_superseded()` | `bool` | Whether a later element replaced the one that holds this set, as in a live Matroska segment (below). The set stays as history, and no lookup sees it |

**The scope.** A tag set can be cut short, by the input or by a limit, before its target structure was read. RFC 9559 sets no order for the children of a `Tag`, and a `Tag` whose `Targets` is empty or omitted describes the whole segment (5.1.8.1.1). So tags can be read while their targets are not, and only a tag read in full shows that its targets are absent. The four lists are then empty, or hold only the targets kept, and that must not read as the whole file. So, as the maintainer chose on 2026-11-22, `TargetScope` says what the lists mean:

- `WholeFile`: the target structure was read in full and names no entity.
- `Entities`: the target structure was read in full, and the lists hold every target it names.
- `Incomplete`: the probe stopped before the target structure was read in full, or could not keep every target. The lists hold the targets kept, and empty lists say nothing about the scope. The tags section is then incomplete.

A format whose tags have a fixed place, such as RIFF `INFO` or an ISO `udta` box, gives `WholeFile` or `Entities` once the structure was read.

`TargetReference::kind() -> &TargetReferenceKind` distinguishes these cases:

- `Resolved`: a specific identifier that matches exactly one entity of the target kind in the report. `location() -> Option<&EntityLocation>` gives the entity:
  - `kind() -> &EntityKind` is `Stream`, `Edition`, `Chapter`, `Attachment` or `Program`;
  - `index()` is the index of the stream, edition, attachment or program, or for a chapter the index of its edition;
  - `chapter_path() -> &[usize]` is, for a chapter, the path that `ChapterEdition::chapter_at` takes, and empty otherwise.

  The typed details locate the owner of a value the same way (section 11.3). Phase 5, task 10 adds `EntityKind::TagSet` for an owner, not a new kind of Matroska target. Its `index()` is the zero-based position in `MediaReport::tag_sets()`, including superseded sets, and `chapter_path()` is empty. A target level belongs to the set even when it describes the whole file or several entities.
- `Unmatched`: a specific identifier that matches no reported entity of the target kind, kept as written. The entity can still be in the file: chapters that were not requested, or that a limit cut short, are not in the report, so their identifiers stay unmatched. An unmatched target is therefore unresolved in this report, not proven absent from the file.
- `Ambiguous` (Phase 5, task 10): a specific identifier that matches more than one reported entity of the target kind. Keep the identifier and namespace but no location. The order of the entities never breaks the tie.
- `Wildcard`: every entity of the kind, which Matroska writes as the identifier zero. It never resolves to a single entity.

`identifier() -> Option<&Identifier>` and `namespace() -> Option<&IdentifierNamespace>` keep the reference as written. The one `IdentifierNamespace` of `0.1.0` is `MatroskaUniqueIdentifier`, as the thirteenth review asked to define: the `TagTrackUID`, `TagEditionUID`, `TagChapterUID` or `TagAttachmentUID` of a Matroska tag target, which names the `TrackUID`, `EditionUID`, `ChapterUID` or `FileUID` of an entity of its list (RFC 9559 sections 5.1.8.1.1.3 to 5.1.8.1.1.6). Its identifier is a 64-bit integer, serialized in canonical decimal, and zero is the wildcard. G5.2 confirms it, and a phase that adds targets of its own adds its namespace.

**Reading checks the targets**, as the review of the third slice's first part asked, which read the identifier `01`, a resolved target without its entity, and a whole-file set beside a resolved stream target, which then took part in both `file_tags()` and `stream_tags()`. A reference read alone has a location exactly when it is `Resolved`, and an identifier of `MatroskaUniqueIdentifier` in canonical decimal, `0` exactly for `Wildcard`. A `TagSet` of the scope `WholeFile` holds no target, one of `Entities` at least one, and a resolved target of each list names an entity of that list's kind. A kind, a namespace or a scope of a newer version is not checked. As the second review of that part asked, which read `01` beside a kind of a newer version, the spelling of `MatroskaUniqueIdentifier` holds beside any kind, while only a kind of this version is held to the wildcard; a set holds only its `Resolved` targets to the list's kind, since what the location of a newer kind means only its version knows; inside a report, a resolved target of that namespace names the entity whose `unique_identifier()` it holds (section 6.2); and a set of the scope `Incomplete` stands beside incomplete tags (section 5.3).

**Duplicate UIDs (Phase 5, task 10).** Check every known nonzero Matroska target against the final report, including a partial report, on writing and reading. Count distinct locations in the target's own list of entities, including chapters at all paths in all editions. A track and a chapter with the same number do not compete. WebM uses this rule for tracks alone. An ambiguous target gives one `matroska.ambiguous_tag_target` warning per reference at its UID element, without a stream. Record `DamagedStructure` against `Part::Tags` without a stream (section 5.3). The section is incomplete, not necessarily the scope: the probe can keep every target yet be unable to resolve one.

| Accessor of `Tag` | Returns | Field guide (section 3.8) and notes |
|---|---|---|
| `name()` | `&TagName` | `as_written() -> &str`, the name decoded by the rules of its format or namespace, with U+FFFD for any byte those rules cannot decode; `namespace() -> Option<&str>` for keys with a namespace, such as QuickTime's `mdta`; `bytes() -> Option<&[u8]>`, the key exactly as stored, where the format defines a key as bytes that its namespace interprets. QuickTime metadata keys, user-data codes and item-list codes are such keys, and their bytes always survive (QT "Metadata item keys atom"). Matroska stores a name as text, so its `bytes()` is absent. Two keys that decode alike but differ in their bytes stay distinct. |
| `key()` | `Option<&TagKey>` | The normalized key, below |
| `languages()`, `countries()` | `&[Language]`, `&[String]` | Sets that may be empty |
| `is_default()` | `Option<bool>` | |
| `value()` | `Option<&TagValue>` | F25: `Text(String)`, `Binary(BinaryValue)`, `Integer(IntegerValue)`, `FloatingPoint(FloatingPointValue)`, `Boolean(bool)`, `Guid(Guid)`, and the catch-all `Unrecognized` of rule 5. `BinaryValue` has `size() -> u64` and `data() -> Option<&[u8]>`, the bytes when they were kept within the retained-data limit. `IntegerValue` holds any 64-bit signed or unsigned value, with `to_i64()` and `to_u64()`, each an `Option`. Serialized, a value is a map of its kind and the member named after it (section 12); the catch-all keeps the name of a kind that a newer version wrote, and `as_str()` gives the kind's name. |
| `native_type()` | `Option<&str>` | The value's type name as written |
| `children()` | `&[Tag]` | A node may have children and no value. As for chapters, no operation on the tree recurses on its depth (section 3.3). |

**Lookups.** The flat views most callers want keep the hierarchy intact. Neither `Unmatched` nor `Ambiguous` selects an entity. A separate resolved match or wildcard still applies, even in the same set. A wildcard applies to every entity of its kind. Nodes without a value are skipped by the value lookups.

**The top level only.** As the maintainer chose at the tenth review, every lookup sees only the top level of each tag set, the tags that `TagSet::tags()` returns. A nested tag "becomes an attribute of its parent" (Matroska tags draft, section 3), so a key below the top level does not mean what it means there. A `TITLE` inside `ORIGINAL` is the title of the original work (draft section 4.1), never the file's title. A nested tag is reached through its parent's `children()`. Each lookup visits the tag sets that are not superseded (below), in report order, and each set's top-level tags in stored order, and "first" means first in that order:

- `MediaReport::file_tags()`: the top-level tags of every tag set whose scope is `WholeFile`, as `FileTags<'report>`. A set of the scope `Incomplete` is never among them, so a track's title cut off from its target never becomes the file's title.
- `MediaReport::stream_tags(index)`: the top-level tags of every set that targets that stream, directly or by a wildcard, as `StreamTags<'report>`. A set of the scope `Incomplete` takes part through the targets it kept. A wildcard applies only to the streams that the report has, so an index for which `stream(index)` is absent gives no tags, as the review of the skeleton's first slice found.
- `MediaReport::tags_with_key(key: &TagKey)`: every top-level tag with that key, at any target and of any scope, with a value or without one, as `TagsWithKey<'report>`.
- `MediaReport::tag(key: &TagKey) -> Option<&Tag>`: the first tag of `file_tags()` with that key and a value. A whole-file set whose only `TITLE` is nested has no file title.

**Stream statistics are not a first-match lookup.** In Matroska and WebM, `stream_tags()` can show a wildcard before a more specific match, or a tag limited to a chapter. For `bit_rate()` from `BPS` and `frame_rate()` from `FPS`, only eligible top-level tags for the whole track count (field guide section 4.1). Only a resolved match for the track outranks a wildcard. Break ties by set order, then tag order. A disagreement gives one `Conflict` and one diagnostic per stream and field, independently of range. Only the selected source can cause a normalized range warning (section 7). With `SectionRequest::Skip` no tag contributes a rate, exact value, conflict or warning. Other sources still apply.

**Storage of statistics.** Keep the original tags. If a `Conflict` or representable `ExactValue` does not fit, omit that record as a whole, not the selected in-range rate or its provenance. Mark tags incomplete with `LimitExhausted` against `Part::Tags` for the stream, once per refusing limit (`RetainedData` or `WorkingMemory`). Two fields can share that reason; two streams cannot. The reason is kept or counted under section 5.3, independently of the diagnostics. A rate too long for `ExactValue` needs no such reason (section 11.3).

**Tags of a live stream.** RFC 9559 lets a live Matroska stream tag its content while it plays: a `Tags` element can stand between the `Cluster` elements whenever needed, and "the new Tags element MUST reset the previously encountered Tags elements and use the new values instead" (section 23.2). A live stream's segment has an unknown size, all bits of its size set to 1 (same section). The probe keeps every `Tags` element that it read, as plan Phase 5, task 10 requires, so the report is the stream's history. As the maintainer chose at the twelfth review:

- **Superseded sets.** In a segment of unknown size, a `Tags` element read after a `Cluster` replaces every `Tags` element read before it. Each tag set of a replaced element has `is_superseded()` true. Every other set has it false, and so does every set of a segment of known size, whose `Tags` elements all hold together wherever they stand.
- **Lookups.** `file_tags()`, `stream_tags()`, `tags_with_key()` and `tag()` skip the superseded sets. When the first `Tags` element of a live stream holds a `TITLE` and its replacement holds only an `ARTIST`, `tag(&TagKey::Title)` is absent, and `tag(&TagKey::Artist)` gives the new artist.
- **History.** `tag_sets()` keeps every set read, superseded ones included, in report order, so a caller who wants the earlier values reads them there.
- **Completeness.** A live stream can hold later `Tags` elements than the probe read, so plan Phase 5, task 10 marks the tags section incomplete when later ones may exist. A set that is not superseded is the newest that the probe read, not proof that no later element replaces it.

**Tags of several versions.** A file can hold tags of several versions of one specification, as an MP3 file can hold an ID3v2 tag and an ID3v1 tag. Each is a tag set of its own, and the set of the newer version comes first. A tag that a damaged or truncated structure left without a value is skipped by the value lookups, so `tag(key)` gives the last known good value: the newer version's where it read, and otherwise the older version's (section 7). `tags_with_key(key)` still lists both, and the diagnostic of the damaged structure says why the newer one gave nothing. Phase 11 fixes the order for ID3v2, ID3v1 and APEv2.

**Normalized keys (F4).** A key is given by a tag's name alone, never by its target level. Matroska uses one name at several levels with different meanings: `TITLE` at level 50 names an album in audio and a movie in video (tags draft section 3.3). So a key never says which level a tag describes; its tag set does. The first keys, with their source names in the formats of `0.1.0`:

| `TagKey` | Matroska (`ietf-draft-cellar-tags`) | QuickTime metadata keys, `mdta` | QuickTime user data | RIFF `INFO` (`microsoft-riff-mci-1-0`) |
|---|---|---|---|---|
| `Title` | `TITLE` (4.3) | `com.apple.quicktime.title` | `©nam` | `INAM` |
| `Artist` | `ARTIST` (4.5) | `com.apple.quicktime.artist` | — | `IART` |
| `Album` | — (an album's title is `TITLE` in a tag set of an album level) | `com.apple.quicktime.album` | — | — (`IPRD` is the product a file was made for) |
| `Date` | — (`DATE_RELEASED`, `DATE_RECORDED`, `DATE_ENCODED` and `DATE_TAGGED` are four different dates, 4.7) | `com.apple.quicktime.creationdate` | `©day` | `ICRD` |
| `Genre` | `GENRE` (4.6) | `com.apple.quicktime.genre` | — | `IGNR` |
| `Comment` | `COMMENT` (4.9) | `com.apple.quicktime.comment` | — | `ICMT` |
| `Copyright` | `COPYRIGHT` (4.13) | `com.apple.quicktime.copyright` | `©cpy` | `ICOP` |
| `Encoder` | `ENCODER` (4.10) | `com.apple.quicktime.software` | `©swr` | `ISFT` |
| `TrackNumber` | — (`PART_NUMBER` counts parts of its own level, 4.2) | — | — | — |
| `DiscNumber` | — | — | — | — |

The QuickTime names are those of QT "Metadata atoms and types" and "Atoms for user data". A name with no key keeps its name and is reached through `name()`. Track and disc numbers have no source in `0.1.0`: the formats of later phases fill them, such as ID3v2, Vorbis comments and APEv2, and each phase lists its names here. A writing application that a format stores as a header element, such as Matroska's `WritingApp`, stays in the details (F4).

### 6.10 Attachments

| Accessor | Returns | Field guide (section 3.9) and notes |
|---|---|---|
| `unique_identifier()` | `Option<&Identifier>` | |
| `name()`, `description()` | `Option<&str>` | |
| `media_type()`, `media_type_provenance()` | `Option<&MediaType>`, `Option<&Provenance>` | |
| `size()` | `Option<u64>` | Embedded data only |
| `link()` | `Option<&str>` | A linked picture's URI as written, never fetched; also listed as an external reference |
| `data()` | `Option<&[u8]>` | Only with `AttachmentHandling::WithData`, within the retained-payload limit. An empty payload gives an empty slice. A payload that a limit stopped is absent, and the attachments section is then incomplete (section 4.3). |
| `width()`, `height()` | `Option<u64>` | With `_provenance()` each |
| `role()` | `Option<&AttachmentRole>` | F8: `CoverArt` or `Other` |
| `picture_type()` | `Option<&str>` | The native picture type as written, such as FLAC's `3` for a front cover |

Cover art whose layout an approved source gives is always an attachment, whatever its carriage, and the tag lists do not repeat it (F8).

Reading refuses data that are not as many bytes as `size()` when both are present, and a linked picture with a size or data, since it embeds nothing, as the review of the third slice's first part asked.

### 6.11 Programs

`Program`, from `MediaReport::programs()`, has:

- `program_identifier() -> Option<&Identifier>`;
- `name()` and `provider()`, each `Option<&str>`;
- `streams() -> &[usize]`;
- `clock_reference_identifier() -> Option<&Identifier>`;
- `duration() -> Option<Seconds>`, with `duration_provenance()`;
- `map_state() -> &MapState`, which is `Complete`, `Incomplete` or `NotFound`.

**The state of the map.** `Incomplete` is a map of which a part was read, whose streams the program holds. `NotFound` is one that was never seen, of a program that the input lists all the same, as a transport stream's association table does (plan Phase 10, task 3; the review of plan revision 265, which found that the form had no room for it). Such a program can have a name and a provider, which another table gives, and has no stream, no clock reference and no duration, which only the map leads to. Either state leaves stream discovery incomplete, since the map can declare streams that the report lacks. Reading refuses a `NotFound` program that holds one of the three, and a program of either state beside complete discovery, or beside reasons of discovery that each name a stream while none was omitted, since such a reason says that no stream is missing (section 5.3; the review of plan revision 281). An omitted reason that another shortfall needs for itself does not count for the program (section 5.3; the review of plan revision 282).

No format of `0.1.0` has programs.

### 6.12 External references

`ExternalReference`, from `MediaReport::external_references()`, has:

- `kind() -> &ReferenceKind`: `LinkedSegment`, `DataReference`, `LinkedPicture`, `ExpectedCompanion`, `PlaylistEntry` and later kinds;
- `identifier() -> Option<&Identifier>`;
- `location() -> Option<&str>`, as written and never dereferenced;
- `role() -> Option<&ReferenceRole>`, such as `PreviousSegment`, `NextSegment` or `TrackData`;
- `owner() -> Option<&ReferenceOwner>`. The owner is an attachment by index, a chapter by its edition index and child path, or a stream by index with its sample-description index. It is absent for a reference of the whole file. Serialized, it is the members of its `location()` with `sample_description_index()` beside them, as `json-output.md` section 7.11 gives it and the maintainer chose at the review of the third slice's first part, where the reader had refused that flat record; reading allows the index for a stream only, from 1, and refuses an edition or a program as an owner. Inside a report, as the second review of that part asked, which read the sample description 2 of a Matroska track, the index needs a format with sample descriptions, and lies within the stream's `sample_description_count()` when its protection declares one (section 6.2). An owner of a kind of a newer version is not checked there either, as the third review asked, which read one as the stream of its index.

For `ExpectedCompanion`, `identifier()` is the validated identifier, and `location()` is the name that a request to a resolver would carry (section 13). The library builds that name from a fixed folder and extension, so it is not taken from the media. Both are absent when no name can be built, as for a VobSub index probed with neither a path nor a file-name hint, or whose stem fails validation; `kind()` and `role()` still say what is missing. Reading refuses an expected companion that has one of the two without the other, or an empty one, alone and inside a report, as the review of plan revision 285 asked, which read a companion without a name that had an identifier, and a refused one of an empty name without one. The rest of the naming rule of section 13 is the writer's, as the maintainer chose at that review, for G8.1: a later version can widen it, and an older reader still reads its reports. A reference of any other kind is as its file wrote it.

**When the retained data is full.** An external reference, with its identifier and location, is data that the report owns, so it is charged to the retained-data limit (plan section 7.5). The record cannot hold a reference's text. As the maintainer chose at the eighth review, a reference that the limit cannot hold is therefore not listed:

- the record counts it in `omitted_references()`, whatever the limits;
- the part that found it is incomplete, with a `PartReason` whose reason is `LimitExhausted` naming `RetainedData`. That part is the companions for an expected companion, the attachments for a reference that an attachment owns, the chapters for one that a chapter owns, and discovery for a reference of the whole file or of a stream, since such a reference says where more of the media lies. Discovery's reason names the stream that owns the reference, of which nothing else is missing, and none for a reference of the whole file, which has no stream to name (section 5.3; the review of plan revision 280);
- the record keeps that part's first reason, and `exhausted(&Limit::RetainedData)` is true.

Reading checks the record's side of this, as the eighteenth review asked, since a caller trusts an entry's outcome: a record whose `omitted_references()` is above 0 has `RetainedData` or, since the review of plan Phase 3, task 7, `WorkingMemory` among its exhausted limits and the first reason of a part that finds references, the four above or a part of a newer version. Through the rules of section 5.3 that part's status records a shortfall, so a complete report omits no reference. The review read one reference omitted beside an empty record in an `ok` document (`json-output.md` section 7.2). A completeness checks the part's own reason too, as the nineteenth review asked: the `LimitExhausted` reason naming `RetainedData` of a part that finds references is among the kept reasons, is that part's first reason, or is counted in `omitted_reasons()` beyond the first reasons that the kept ones lack, so with no reason omitted it is kept or first. The review read one reference omitted, the retained data exhausted and no reason omitted, with a truncation as discovery's only reason.

So a caller can rely on the part's status, its first reason, the exhausted counter and the count, never on the identifier or the name of a reference that was not kept. With lookup off, the companions status stays "not enabled", which already leaves the report incomplete, and the reason is recorded beside it. The same holds for a companion that a limit refuses before its request and for one whose stem fails validation (section 13): each is listed within the retained-data limit, and counted beyond it.

**A companion that was never requested has its reference.** Nothing else in the report names it, so, as the maintainer chose at the review of plan revision 284, for G8.1, reading refuses a report that says that there was one and neither lists nor counts it. Three kinds of cause say so, by the companions' status, by a reason of the companions or of the headers without a source identifier, kept or first, or by a header state whose companion was not requested (sections 5.3 and 5.4):

| The cause | The reference that it needs |
|---|---|
| Lookup was off: `NotEnabled`, or `CompanionsNotEnabled` | An expected companion |
| No name could be built: `CompanionNameUnavailable` | An expected companion without a `location()` |
| A limit refused it for good: `CompanionLimited` naming `CompanionRequests` or `SourcesOpened` | An expected companion with a `location()` that no entry requested |
| Another limit refused it: `CompanionLimited` naming `RetainedData`, `WorkingMemory` or one of a newer version | An expected companion with a `location()` that no entry requested, or that one requested after the refusal |

The last two rows differ since the review of plan revision 285, which found a report refused whose companion the allocator had refused, and which was requested when the file named it again. The counts of the requests and of the sources opened never fall, so what one of them refused is never requested. Every other limit can have room again: the charges of what a report did not keep return, and the allocator can grant what it refused (section 13). An entry was requested after the refusal where its identifier is above every one that a reason of any part names ahead of it, since requests take their identifiers in order (sections 5.3 and 13), and the last that asked for one companion is that of the highest, in whatever order the table lists them (the review of plan revision 295); a refusal whose own reason was not kept came after the companions' first reason, and one by a limit that `first_stopped()` pairs with another part came after that part's first reason, and after the kept reason of that part that names the limit, unless another that names it was counted ahead of that one, so that `omitted_reasons()` has one more (the reviews of plan revisions 293 and 294). A search over the short courses that a lookup can take, which the review of plan revision 292 led to, found a report whose one listed companion was that of an entry answered before the refusal.

**A refusal that only its limit tells needs one too,** as the review of plan revision 292 asked, for G8.1, which read the same report refused with the refusal in `reasons()` and taken with it counted: `CompanionRequests` or `SourcesOpened` exhausted where no entry can have met it (section 5.3). And a companion that the report lists with a `location()`, that no entry requested and for which no reason stands was refused by a limit that can have refused it there: one that can have room again, one of a newer version, or one of the two where the rules of section 5.3 let it end lookup.

**A reference that was not kept can be all that tells of one.** Where no request was made, and no other part that finds references says that it lost one, by a `LimitExhausted` naming `RetainedData`, `WorkingMemory` or a limit of a newer version, it is the reference of a companion that was never requested, whose own reason was then counted as well. Where another such part fell short for another cause alone, its reason of the reference can have been counted instead, so `omitted_reasons()` covers one of the two at least. The review of plan revision 293 read the input's end as discovery's only reason, with no reason omitted, stand for it. A `LimitExhausted` of the companions that names a limit of a newer version is the reason of the reference and not of the companion, since this version knows its kind (that of revision 294).

**An entry requested the reference's companion** where its attempted identity has the reference's `identifier()` and its `location()`, both of them (section 6.15). The review of plan revision 286 read a DVD title set whose entry had requested the object file `01_1` and whose reference was that of `01_2`, both of the name `VTS_01_1.VOB`, as complete, since reading compared the names alone. Which name an identifier gives stays the writer's rule (above), so reading takes the two as two companions and does not call the name wrong.

`omitted_references()` is at least the number of these references that the list lacks, where one of any row serves the first too, and one of the third the fourth. Several limits need no more than one reference, since a file can name one companion twice, and one that a limit with room again refused is judged again (section 13). A reference of a newer kind can stand for any of the four, since only its version knows what it refers to. A companion that was requested is not held to this, since its source entry names it (section 6.15).

**Its missing reference has the companions' reason.** Where the list lacks one of them, the reference that was counted is a companion's, so the companions fell short for it: a `PartReason` of `Part::Companions`, `LimitExhausted` naming `RetainedData`, `WorkingMemory` or a limit of a newer version, without a source and without a stream, is in `reasons()`, is the first reason of the companions, or was counted in `omitted_reasons()` (section 5.3). That of another part, such as discovery's for the same limit, is not it. The review of plan revision 285 read such a report: companions `NotEnabled`, one reference omitted, and the retained data as discovery's reason alone.

### 6.13 Diagnostics

`Diagnostic`, from `MediaReport::diagnostics()`, has:

- `severity() -> &Severity`, which is `Error`, `Warning` or `Information`;
- `code() -> &DiagnosticCode`;
- `message() -> &str`;
- `source_identifier() -> SourceIdentifier`;
- `offset() -> Option<u64>`, relative to that source's own start;
- `logical_offset() -> Option<u64>`, where several files form one stream;
- `stream() -> Option<usize>`.

`Error` severity marks a structure that was damaged and skipped. The probe still returned a report.

`DiagnosticCode` is an open set of stable strings, such as `matroska.seek_head_disagrees`. A code keeps its meaning across releases. A message may change at any time. Beyond the diagnostics limit, diagnostics are counted in the fixed-size record and not stored.

### 6.14 Usage summary

`Usage`, from `MediaReport::usage()` and `Error::usage()`, is public, as the maintainer chose on 2026-11-22. It reports what the budget accounted for, so a caller can tune the limits from real numbers. Each counter is `u64`:

- `bytes_read()`;
- `peak_working_memory()`;
- `retained_data()` and `retained_payloads()`;
- `decompressed_output()`;
- `work_units()`;
- `companion_requests()` and `sources_opened()`.

`sources_opened()` counts the companion sources opened, never the primary input (plan section 7.5). So, as the maintainer chose at the seventh review of the third slice's first part, a result whose companion lookup never ran counts 0 requests and 0 sources opened, and one whose prober never ran counts 0 retained payloads too: a detection, an error whose probe never ran its prober, and for the lookup counters a report whose companions are `NotApplicable` or `NotEnabled` (sections 5.3, 8 and 10.2). `Usage::get(limit: &Limit) -> Option<u64>` reaches a counter by name. It returns `None` for the counters that have no usage value, such as the nesting depth. In JSON each counter has an `_exact` twin (section 12).

**The counters of lookup are those of the source table,** as the maintainer chose at the review of plan revision 287, for G8.1. Every request has an entry (section 13), so `companion_requests()` is the number of companions in `sources()`. `sources_opened()` counts each successful built-in companion open and each source returned by a custom resolver, even when the handle is closed immediately (section 13 and plan section 7.7). As the maintainer chose at the review of plan revision 288, for G8.1, over leaving an alias and a source that was closed again to either count, it counts every source that an entry tells of:

- a companion that is `Opened`, an alias too;
- one that the built-in resolver rejected after a successful open (`DeclinedAfterOpen`), even if the reason is of a newer kind. Neither this request nor a pre-open decline supplies a readable source. A `CompanionDeclined` reason paired with an outcome of a newer version leaves the opening uncertain, so either count is possible if the rest of the table allows it.
- one that gave a byte, by its `bytes_read()`, whether it `Failed` later or has an outcome of a newer version (the review of plan revision 298, for G8.1);
- one that `WorkingMemory` refused after its request, which was found and closed again since its identity token could not be held (section 13);
- one that the `alias_of()` of an `Opened` entry names, which was open when a later request led to its source again (the review of plan revision 289, for G8.1). What an alias of an outcome of a newer version says of that source, only that version knows (that of revision 293). But where a reason says that a structure in such an alias was read, it gave a byte of its own or was read through that source, which then gave the byte and was opened too, so an alias whose `bytes_read()` is 0 needs both among those counted (that of revision 299), and that stays so where a reason says that it failed then or that a limit of a newer version stopped it (that of revision 300, which found such an error refused);
- one that `Failed` ahead of a later request, since one that fails at its opening ends the probe (section 5.5; that review).

A companion that `Failed` as the last one requested and of which no byte is told failed at its opening or later, which the table does not tell, so it counts or not, unless an alias names it, and so does one of an outcome of a newer version, and one that is `LimitReached` for a reason of a newer kind or for a limit of a newer version, whatever else the reason holds. One that is `NotFound` or `Declined` was not opened, whatever kind its reason has, so it never counts (the review of plan revision 291, for G8.1). Reading holds a report to both counters, and an error record to the table of its partial report or its observations. An error with neither counts none, since a probe that requests a companion holds one of the two (section 10.2), but for one of a kind of a newer version.

**The usage of an error follows that of its partial report,** as the maintainer chose at the same review, which read an error that counted no source opened beside a partial report that counted one, and the reverse. The two count the companions of one source table, so `companion_requests()` and `sources_opened()` are equal. Every other counter of the error is at least the report's, since none ever falls, as the third review of the third slice's first part asked of the bytes read. The library gives an error the usage of its partial report, so the two are equal in what it writes.

### 6.15 Source table and portable paths

`MediaReport::sources() -> &[SourceEntry]` lists every source the probe requested (plan section 7.7). Until lookup ships, it has one entry, the primary input. A `SourceEntry` has:

- `identifier() -> SourceIdentifier`, where 0 is the primary input. `SourceIdentifier` wraps a `u64` and is serialized as a string in canonical decimal, like every identifier (section 12). As the tenth review asked, `value() -> u64` returns the number, and `Display` writes it in the same canonical decimal, such as `1`, which the CLI prints after `source` (`cli.md` section 8.6). `Debug` is no such text: it writes `SourceIdentifier(1)`. It is 64 bits wide since the ninth review, so every request that the companion-request limit allows has an identifier of its own: the limit is at most `u64::MAX`, and requests take 1 to `u64::MAX`. No probe therefore runs out of identifiers, and no check of its own is needed.
- `role() -> &SourceRole`, which is `Primary` or a companion role.
- `attempted_identity() -> Option<&AttemptedIdentity>`, with the validated identifier and the requested name, for a companion alone. A request carries both (section 13), so reading refuses an identity without either or with an empty one, alone and in an error record too, a companion's entry without its identity, and a primary input with one, as the maintainer chose at the review of plan revision 285, for G8.1. The identities of the entries tell which of the expected companions were requested (section 6.12). The rest of the naming rule is the writer's, as for a reference (section 6.12). So `identifier()` and `requested_name()` of an `AttemptedIdentity` each return a `&str`, as the review of plan revision 288 recommended, for G8.1: whether there is an identity is for `attempted_identity()` to say.
- `outcome() -> &SourceOutcome`: `Opened`, `NotFound`, `Declined`, `DeclinedAfterOpen`, `LimitReached` or `Failed`.
- `reason() -> Option<&Reason>`, why a request returned no companion to read: `CompanionNotFound`; `CompanionDeclined`, with the reason that the resolver gave as its detail within the retained-data limit; or `CompanionLimited`, with the limit named. The kind of the reason is fixed-size and always kept, while the resolver's text of any length is kept only within that limit (section 5.3). So two companions declined for different reasons keep their entries and their kinds apart, and their texts while the budget allows. It is absent for the primary input, for `Opened` and for `Failed`, whose cause the error keeps (R19). Each such entry also gives a `PartReason` of `Part::Companions` with its source identifier, kept in `reasons()` within the retained-data limit. The record has one slot for the companions, so it names only the entry whose reason came first in the probe (section 13). As the twelfth review asked: the reason of a second entry, such as a second request that a resolver declined, is in `reasons()` while the budget allows, and on the entry itself whatever the limits, since the source table keeps each requested entry with the kind of its reason.
- `bytes_read() -> Option<u64>`, the bytes read from it. A source that was not opened gave none, and neither did an alias, which is read through its first source, nor one closed again for its identity token, so reading refuses an entry of these with more than 0, but for one of an outcome of a newer version, and one that is `LimitReached` for a reason of one. An entry of these that leaves `bytes_read()` absent says the same as one with 0, so nothing in a report is explained by a byte of it (the review of plan revision 294). For `DeclinedAfterOpen` the explicit value `Some(0)` is required. The entry cannot be an alias.
- `alias_of() -> Option<SourceIdentifier>`.
- `path() -> Option<&PortablePath>`. A path is retained data, charged at the strings that keep it, its display string and a lossy path's raw form, each held at its length; the primary input's is the probe's first charge (plan section 7.5). As the maintainer chose at the third review of the G3.2 proposal, a path that the retained-data limit cannot hold is left out: the entry stays, without its path, `exhausted(&Limit::RetainedData)` is true, and `first_stopped(&Limit::RetainedData)` names no part for it, since keeping a path is no part's work (section 5.3). The probe then goes on under the same limit, as after a diagnostic that does not fit. So a file probe under a limit one byte below its path's charge reports its file without the path, and one exactly at the charge keeps the path and has nothing left for anything else that the probe would retain.

**Reading checks the entry and the table**, as the review of the third slice's first part asked, which read the identifier 4 beside the role `Primary` and the outcome `Opened` with the reason `CompanionDeclined`. An entry read alone has the identifier 0 exactly for the role `Primary`, is no alias of itself, and has the reason of its outcome: none for the primary input and for `Opened` or `Failed`, `CompanionNotFound` for `NotFound`, `CompanionDeclined` for `Declined` or `DeclinedAfterOpen` and `CompanionLimited` for `LimitReached`, or a reason of a newer kind; an outcome of a newer version is not checked. A report's table and an error's observations name each source once and hold the primary input, and an alias names an entry of the table, as the maintainer chose (section 12). An alias names the first source that a later request led to again (section 13), so, as the second review of that part asked, which read two entries each the alias of the other, it names an entry of a lower identifier that is no alias itself. A companion's entry also sets the companions status (section 5.3). As the third review of that part asked:

- **An alias was opened,** found and then closed again for the identity of a source already open, so its entry has the outcome `Opened` and the entry it names `Opened`, or `Failed` in the partial data of an error whose reading of that source failed later. The review read the alias of a source that was not found. An outcome of a newer version is not checked, neither the alias's own nor that of the entry it names, while an alias of any outcome names an entry of a lower identifier that is no alias.
- **The reasons of the requests.** A reason of `CompanionNotFound`, `CompanionDeclined` or `CompanionLimited` that names a source, kept or first, is that source's entry's reason, apart from its detail, as the review read an entry not found beside the reason `CompanionDeclined` of the same source. Each request that returned no companion gives its reason to the companions, kept in `reasons()` or counted in `omitted_reasons()` (section 5.3), so the count covers every such reason that `reasons()` lacks, beyond the one that the record keeps as the companions' first reason. A `CompanionLimited` without a source is a companion refused before its request, which has no entry.
- **The bytes read.** Every source charges the one budget (plan section 7.5), so the entries' `bytes_read()` add up to at most the usage's `bytes_read()`, as the review read a primary input of 150 bytes beside a usage of 64, in a report and in an error's observations.

And since the review of plan revision 293, one entry at the most is `Failed` (section 5.5).

As the fourth review of that part asked:

- **An entry alone knows its alias.** The review read an entry alone that was not found and named source 7 as the source that it is an alias of. That an alias was opened, and names a lower identifier, needs only the entry, so an entry read alone is checked for both; the table checks the entry that it names.
- **A companion's reason.** A reason of a companion's kind, `CompanionsNotEnabled`, `CompanionNotFound`, `CompanionDeclined`, `CompanionLimited` or `CompanionNameUnavailable`, is recorded against `Part::Companions` (section 13), and against `Part::Headers` with the stream whose header lies in that companion (section 5.4; the maintainer's choice at the review of plan revision 265), and one of a request not found or declined names its source, since the request was made. That source is a companion's, for `CompanionLimited` too, and never the primary input, which nothing requested (the review of plan revision 286, which read a `CompanionNotFound` that named source 0). Since the review of plan revision 285, `CompanionsNotEnabled` and `CompanionNameUnavailable` name none, since no request was, and none of the five names a stream against `Part::Companions`, since a companion that was not read has one reason, however many streams have a header in it (section 13). The review read a `CompanionNameUnavailable` that named source 0, and so asked for no external reference. A `PartReason` checks all of it alone; a part of a newer version may hold such a reason. The review read `CompanionNotFound` without a source in a report, and against the tags in an error.

**`PortablePath`** keeps a file-system path that no JSON string may represent exactly (plan section 8.8):

- `display() -> &str`;
- `is_lossy() -> bool`, whether `display()` lost information;
- `raw() -> Option<&RawPath>`, present only when the path is lossy, and then always where the platform that wrote it has an exact form of a path (below). It has `encoding() -> &RawPathEncoding` (`UnixBytes` or `WindowsWide`) and `data() -> &str`, the path's bytes or its 16-bit units in lowercase hexadecimal, two digits a byte or four a unit (plan section 8.8), and for an encoding that a newer version wrote, the data as written;
- `to_native() -> Option<PathBuf>`. A path that is not lossy is rebuilt from its display string on every platform, since Unicode text converts to a native path without loss. A lossy path is rebuilt from its raw form only when that encoding belongs to the running platform, and gives `None` otherwise, as does a lossy path without a raw form.

**Where a path has an exact form.** The standard library specifies a path's exact form through the stable `OsStrExt` and `OsStringExt` of a platform's `std::os` module. On Unix, WASI, Hermit, SOLID and Xous that form is the bytes as the operating system holds them, which they write as `unix_bytes` and rebuild from it; on Windows it is the 16-bit units, as `windows_wide`. The second review of the skeleton's first slice found Hermit, SOLID and Xous, whose conversions are stable since Rust 1.0, left without one. Any other target, such as UEFI, whose module is unstable, or a WebAssembly target without WASI, holds a path in a form that the standard library leaves unspecified and free to change between versions, so it is never written. There a lossy path keeps its display string and its flag, `raw()` is absent, and `to_native()` gives `None`, as the maintainer chose at the review of the skeleton's first slice.

**One path.** A path is lossy exactly when its native form is not valid Unicode: bytes that are not UTF-8 for `unix_bytes`, or 16-bit units with an unpaired surrogate for `windows_wide`. Its display string is then that form decoded with U+FFFD in place of what is not valid, as the standard library's `String::from_utf8_lossy` and `String::from_utf16_lossy` decode it, and every lossy display string therefore holds U+FFFD. The display string, the flag and the raw form therefore describe one path, and reading checks that they do (section 12). It checks the U+FFFD of every lossy path, as the third review of the skeleton's first slice asked: beside a raw form of a known encoding, beside one of an encoding that a newer version wrote, whose data it keeps as written, and beside none.

Reading never fails because a path is foreign, but it checks the data of a known encoding wherever it was written, on every platform: whole units of lowercase hexadecimal digits, two for each byte of `unix_bytes` and four for each unit of `windows_wide`, that are not valid Unicode and that decode to the display string. Other data fails as malformed input does, so a path of the running platform's encoding always rebuilds, and to the path that its display string shows. A foreign path that passes is kept, and the data of an encoding that a newer version wrote is kept as written. Serialized, a path is not a value of its own and has neither trait: the map that holds it writes its display string under the path's name, and a lossy path adds its flag and its raw form beside it (section 12).

## 7. Normalized values

The rules of plan section 8.4 and the field guide's section 2 decide every value. They reach the API like this:

- **Units are in the types.** Times are `Seconds`. Rates and ratios are `Rational`: hertz, frames per second, bits per second. Sizes are whole pixels in `Size`. The report's zero is the start of the format's presentation timeline.
- **Floating point.** A Matroska time in fractional ticks is scaled to nanoseconds, then rounded to the nearest nanosecond, with exact ties away from zero (F2). Any other finite floating-point value becomes the exact rational of its binary value. A non-finite value supplies no normalized value and has a diagnostic. For a finite value, apply precedence before the exact range check below. The stored `FloatingPointValue` stays in the details.
- **Eligibility, precedence and conflicts.** For each field or component, consider only sources that establish a valid value for that scope under the format binding and the header rules of section 5.4. Select the first eligible source in the field guide's order before testing the exact range. Compare only eligible sources that should agree. On a conflict, the raw values stay in the details and a diagnostic records it.
- **The last known good value.** As the maintainer chose at the ninth review, a property holds its last known good value. A file can state one property, for the same scope, in structures of several versions of its specification, such as Matroska's `LanguageBCP47` of version 4 beside the older `Language`, or an ID3v2 tag beside an ID3v1 tag. The newer structure comes first. When it is damaged, so that its bytes contradict its syntax, or cut short before the value, it establishes no value, and the value that the older structure read well is reported, with that structure's provenance. A diagnostic names the damaged structure, and the details keep what it held. So `Language` gives the track's language when its `LanguageBCP47` is not a well-formed BCP 47 tag. A rule by which the newer element suppresses the older one, as RFC 9559 says of `Language` "if the LanguageBCP47 element is used" (5.1.4.1.19), applies when the newer element establishes a value, `und` included. When both read and disagree, the newer one takes precedence, and the conflict is recorded. An older structure that covers less, such as a count of the first part of a file only, is a different property and is never such a fallback (plan section 8.4).
- **Provenance.** Each field whose origin can vary has its `_provenance()` accessor: declared, bitstream or derived. A specification's default for an absent element is declared. The details record whether the element was stored (F1, section 11.3). The companion returns `Some` exactly when the normalized value is present. It names the eligible source that won precedence, even when a lower source agrees. A withheld value has neither a normalized result nor provenance.
- **Estimates are separate.** Only duration and bit rate, on the report and on each stream, have estimates. They come from `estimated_duration()` and `estimated_bit_rate()`, never from the normalized accessors (R25). A value that could only be computed from an estimate is not reported.
- **Totals and observations.** A total is `Some` only when it was established for the whole. When only part was seen, the total is `None`, and the observed lower bound is in the details (section 11.3).
- **The exact range.** Apply the range to the source selected by precedence, not to every candidate in turn. A selected quantity beyond 2^53 − 1 in magnitude is absent, with a diagnostic. Keep its exact value as decimal text where the representation and storage permit (R24, section 11.3). `Rational` cannot hold such a part. No lower source replaces that value. An exact value in a lower source's details does not prevent the accessor from returning a higher source's value with its provenance (field guide section 2).
- **Instants.** An instant outside years 0 to 9999, which a 64-bit movie timestamp can state, is implausible in the same way. The normalized time is absent with a diagnostic, and the raw timestamp stays in the details as stored, so the serializer never meets an instant that RFC 3339 cannot write (section 6.1).
- **Media type** (F3). Reported when the IANA registry holds it or an approved specification of the format names it, and only on the evidence of plan section 8.2.
- **Codec string** (F5). The rules of the field guide's finding F5; absent where a binding's mandatory parameters cannot be established.
- **Rotation** (F7). The clockwise angle a player applies, a multiple of 90 degrees; anything else leaves it absent, with the raw values in the details.

## 8. Detection

`detect_*` returns `Detection`, a root record (plan sections 8.6 and 8.8):

| Accessor | Returns | Notes |
|---|---|---|
| `outcome()` | `&DetectionOutcome` | `Identified`, `FamilyOnly`, `Ambiguous`, `HintOnly`, `InsufficientData`, `Unknown` |
| `format()` | `Option<&Format>` | The identified format or the family. A hinted format is under `hint()`, never here. |
| `confidence()` | `Option<Confidence>` | For an identification |
| `candidates()` | `&[Candidate]` | For an ambiguous outcome, in the rank of section 5.1, which falls with the confidence, each a different format; each with `format()` and `confidence()` |
| `hint()` | `Option<&Hint>` | `format() -> &Format` and `origin() -> &HintOrigin` (`FileName`, `FormatOption`). Marked as not verified. |
| `bytes_needed()` | `Option<u64>` | For insufficient data, when known: the least length of the input, counted from its start, that detection needs to decide, as the maintainer chose at the ninth review. Three bytes of an eight-byte signature give 8, whatever was read. It is the least that the bytes read allow: the whole signature at once, every length that a field read fixes counted, whole or in part, and for a weak signature that the input's end cut, where its first unit can end (G3.5; `detection.md` sections 5.2 and 5.3). It is a length of the input, not a read budget: `BytesRead` counts the bytes delivered (plan section 7.5), and detection can seek to the end of a long input for a few bytes, or read a range twice, so the bytes it delivers can be fewer or more than this length. So, as the tenth review asked, it prescribes no value for `BytesRead`. |
| `insufficient_reason()` | `Option<&Reason>` | Whether the input ended (`TruncatedInput`) or a named limit was reached (`LimitExhausted`), the limit's where rules waited for both; absent, with `bytes_needed()`, where only the pinned prefix of a forward-only source kept the rules, as the toy format gives it (G3.5; `detection.md` section 5.5) |
| `usage()` | `&Usage` | |

Each outcome has its own accessors, as the fourteenth review asked to fix: `Identified` has `format()`, which is no family, and `confidence()`; `FamilyOnly` has `format()`, a family; `Ambiguous` has at least two `candidates()`; `HintOnly` has `hint()`; `InsufficientData` has `bytes_needed()` and `insufficient_reason()` when they are known; and `Unknown` has none of them. Every other of these accessors is absent or empty for that outcome, and reading refuses a detection that breaks this, which `json-output.md` section 4.3 tabulates. `bytes_needed()` beyond 2^53 − 1 is written as the twin `bytes_needed_exact`, as the maintainer chose (section 12).

As the fifteenth review asked, reading also refuses candidates that name a format twice (section 5.1), and an insufficient detection whose reason is of a known kind other than `TruncatedInput` and `LimitExhausted`, such as `RangeUnavailable`; a reason of a newer kind reads. As the maintainer chose at the seventh review of the third slice's first part, which read an insufficient detection whose reason named `CompanionRequests`, a cause that the error of the same detection refuses, detection runs no prober and opens no companion, so reading refuses a detection of a known outcome whose `insufficient_reason()` names a limit that cannot stop detection (section 4.5), or whose `usage()` counts a companion request, a companion source opened or a payload retained. An outcome of a newer version is not checked. `usage()` is always present, so a serialized detection always holds `usage`. A detection of a newer outcome keeps every member that it does not read and writes it back after its own, as the maintainer chose, so the version that wrote the outcome reads its record again, as an entry of a newer outcome does (section 12). A detection of a known outcome ignores a member it does not know.

`Confidence` wraps a number from 0 to 100, with named constants for its levels, as G3.5 approved them (`detection.md` section 4): `Confidence::CERTAIN`, 100, for a signature that only its format writes, read whole; `HIGH`, 80, for a weak signature's full run; `MEDIUM`, 50, for a run that the input's end cut short after two whole units or more, a box or atom without the brand that names its format, and an entry that waits in a probe's error; and `LOW`, 25, for a single whole unit after which the input ended. `value() -> u8` returns the number, `Display` writes it, as in `100`, and JSON holds it as a number. A number keeps the candidates ordered and leaves room for finer levels later. The CLI prints it for an identified format and for each candidate (`cli.md` section 8.5). `Format::support()` says whether an identified format is probed or detect-only. Detection never opens a companion, and on a forward-only source it reads only from the pinned prefix.

## 9. The async surface

### 9.1 Shape

Tokio and futures-io define different `AsyncRead` and `AsyncSeek` traits, so each has its own module (plan section 8.7). Both modules offer detection as well as probing. No function is generic over "either runtime", and enabling both features changes neither module. The features add the I/O traits only. No runtime, file API or executor is pulled in, with the one exception of section 9.2.

| Path | Seekable input | Forward-only input | Path input |
|---|---|---|---|
| `asynchronous::tokio` (feature `tokio`) | `probe_reader`, `detect_reader`: `AsyncRead + AsyncSeek + Unpin` | `probe_stream`, `detect_stream`: `AsyncRead + Unpin` | `probe_file`, `detect_file` |
| `asynchronous::futures` (feature `futures-io`) | `probe_reader`, `detect_reader` | `probe_stream`, `detect_stream` | — |
| `asynchronous` (no feature) | `probe_source`, `detect_source`: `AsyncPositionalSource + Unpin` | — | — |

- Every function is an `async fn` that returns the same `Result` as its blocking twin.
- The future is `Send` exactly when the reader or source is `Send`.
- **Cancellation.** Dropping the future stops the probe: nothing is polled again, and no further read is issued. Work that was already handed elsewhere is not recalled:
  - Tokio runs every file operation on its blocking pool, where an operation that was started runs until it ends (Tokio's `fs` documentation, "Cancellation"). What becomes of its result depends on who owns the file:
    - A file that the dropped future owns is dropped with it: the file that `probe_file` or `detect_file` of `asynchronous::tokio` opens, its open included, and a `tokio::fs::File` passed by value. The result is discarded, and the file closes once no operation on it is in flight (`tokio::fs::File`).
    - A `tokio::fs::File` passed as `&mut file` stays open with the caller and keeps the result. Its next read returns the bytes that a read in flight fetched, which is how Tokio's `read` keeps its promise that a cancelled read reads no data (`AsyncReadExt::read`, "Cancel safety"). Its position is unspecified, as after any probe of a seekable reader (section 4.1), so the caller seeks it before reading from it again. Tokio's `seek` waits for the operation in flight first and drops the bytes that the file kept. The review of 2026-11-26 checked both with Tokio 1.54.1.
  - A caller's own source or resolver decides the same for its own work.
  - The library spawns no task of its own.
- A reader that is not `Unpin` can be passed as `Box::pin(reader)`, and so can a source of section 9.3, which can also be pinned in place.
- The same functions exist on the handles of `Prober`: `prober.tokio().probe_reader(reader).await`, `prober.futures().detect_stream(reader).await`, `prober.asynchronous().probe_source(source).await`. Each handle borrows the prober (`TokioProber<'prober>`, `FuturesProber<'prober>`, `AsynchronousProber<'prober>`).
- The seekable path reads positionally, as a seek followed by a read, through the block cache. The forward-only path uses the sliding window of D9.

### 9.2 Opening a file with Tokio

`asynchronous::tokio::probe_file(path: impl AsRef<Path>)` opens the file with `tokio::fs::File` and hands it to `probe_reader`. `detect_file(path)` opens it the same way and hands it to `detect_reader`, so it returns `Result<Detection, Error>` and never fails for a recognized detect-only format. Both take the path's final component as the file-name hint unless the builder sets one, as the blocking `probe_file` and `detect_file` do (section 4.1). The maintainer chose them on 2026-11-22 and approved Tokio's `fs` feature for them through GS.1 the same day; the dependency dossier lists it.

The spike [`spikes/tokio-file-access/`](../../spikes/tokio-file-access/README.md) shows what the feature costs. It adds no crate and enables no other feature, and no runtime is pulled in. The opened file meets the bounds of `probe_reader`. The function must run inside a Tokio runtime, because Tokio runs file operations on the runtime's blocking pool; outside one, Tokio itself panics on the first poll. The rustdoc states this under "Panics".

The futures-io module has no such function: futures-io defines no file type.

### 9.3 Custom async sources

The async source trait is poll-based, as the maintainer chose on 2026-11-22. Return type notation is still unstable, so an `async fn` in a public trait cannot let a caller require a `Send` future. A poll-based trait is object-safe, and the probe future is `Send` exactly when the source is.

```rust
pub trait AsyncPositionalSource {
    /// Reads at most `buffer.len()` bytes starting at `position`. Ready with 0 for an empty buffer, and for a
    /// nonempty one only at or past the end. The library never asks for zero bytes. `Poll::Pending` follows the
    /// rule of waking below.
    fn poll_read_at(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        position: u64,
        buffer: &mut [u8],
    ) -> Poll<std::io::Result<usize>>;

    /// The total length, or `None` when the source does not know it. `Poll::Pending` follows the rule of waking
    /// below.
    fn poll_length(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<std::io::Result<Option<u64>>>;
}
```

The rules of section 4.4 apply unchanged, the rule for an empty buffer included.

**Repeated requests.** Within one probe, after a call returns `Poll::Pending`, the probe's next call to the same method repeats the request: the same `position` and a buffer of the same length. The probe makes no other request of that source in between, and it gives up a pending request only by being dropped. The promise ends with the probe. A dropped probe never calls again, and nothing tells the source that its request was abandoned. A source that outlives a probe, as one passed as `&mut source` does, can be handed to a second probe while it still holds the first probe's request. Such a source therefore keeps the range of its request in flight and starts a new request when a call asks for another range, as the source of section 15.7 does. The I/O spike of Phase 3 confirms that the block cache and the forward-only window keep this promise (G3.1).

**Waking.** Before a call returns `Poll::Pending`, the source arranges for the waker of that call's `context` to be woken once the request can make progress, as `Future::poll` asks of a future and futures-io's `AsyncRead::poll_read` of a reader. After several such calls, the waker to wake is the latest call's. The probe relies on that wake: a source that returns `Pending` without arranging one can leave the probe waiting forever. A wake is not the only reason for a call, though. An executor may poll the probe's future before the source wakes it, as on the spurious wakeup that Tokio allows itself (Tokio's `runtime` documentation, "Detailed runtime behavior"), or when another future of the same task is woken. The source is then called again with the same request while that request is still outstanding, and it arranges the wake again, for this call's waker, and returns `Pending` once more. A source that polls an inner future with the `context` that it is given, as the source of section 15.7 does, meets this rule. The review of 2026-11-26 asked that both methods state it, and the second review of the same day that it allow for a poll before the wake.

The library implements the trait three times, with the bounds that futures-io gives its own `AsyncRead`:

- for `&mut Source` and `Box<Source>`, where `Source: AsyncPositionalSource + Unpin + ?Sized`, since a borrowed or boxed source is polled through `Pin::new`;
- for `Pin<Pointer>`, where `Pointer: DerefMut + Unpin` and `Pointer::Target: AsyncPositionalSource`. This covers `Pin<Box<Source>>` and `Pin<&mut Source>` for a source that is not `Unpin`, so such a source is passed as `Box::pin(source)`, or pinned in place with `std::pin::pin!` and passed as `pinned.as_mut()`.

A caller with an `async` read function can keep its future in the source and poll it from `poll_read_at`; such a source is often not `Unpin`. The trait needs neither runtime feature. Its companion-resolver counterpart arrives with lookup (section 13).

## 10. Errors

### 10.1 The live error

`Error` is what `probe_*` and `detect_*` return. It implements `std::error::Error`, `Display`, `Debug`, `Send`, `Sync` and `'static`, and keeps its data behind one pointer, so that returning an error never moves a large value. It is not serializable: an arbitrary cause cannot be rebuilt from text (plan section 8.8).

| Accessor | Returns | Notes |
|---|---|---|
| `kind()` | `&ErrorKind` | Section 5.1: `SourceFailed`, `UnknownFormat`, `FormatNotDetermined`, `UnsupportedFormat`, `FeatureDisabled`, `NoStreamInventory` |
| `format()` | `Option<&Format>` | The detected format or family |
| `candidates()` | `&[CandidateCheck]` | Each with `format()`, `confidence()`, `state() -> &CheckState` (`Validated`, `Rejected`, `NotCheckable`, `Outranked`) and `reason() -> Option<&Reason>`. `Outranked` is the state of a candidate whose check never ran because one ranked ahead of it validated (section 5.1); an error of kind `UnknownFormat` or `FormatNotDetermined` holds none, since no candidate validated. |
| `hint()` | `Option<&Hint>` | For an unknown format with a hint |
| `reason()` | `Option<&Reason>` | Including a named limit or a disabled feature |
| `source_identifier()`, `attempted_identity()` | `Option<SourceIdentifier>`, `Option<&AttemptedIdentity>` | The source concerned; the identity, for a companion, has its identifier and its name (section 6.15) and is the one that its entry of the source table keeps, in the partial report or the observations, so an error holds no copy of it. The primary input has none, and neither has an error that names no source (the review of plan revision 286) |
| `offset()`, `logical_offset()` | `Option<u64>` each | Where the failure or the stop happened, when it is known: relative to the start of the source that `source_identifier()` names, and, where several files form one stream, in that stream (plan section 7.7). A failed range read gives the position it asked for, and so does one that found nothing behind the end of a seekable source that states no length, which can lie past that end. It says where that read was and not how far the probe had read: a probe that goes back in its input can fail ahead of what its partial report holds. [`consistency-check.md`](consistency-check.md) section 6 says when a probe of a Matroska or WebM file is held to it (the review of plan revision 322) |
| `source_failure()` | `Option<&std::io::Error>` | The I/O error with which the source failed. Also returned by `source()` of `std::error::Error`, so the cause chain is preserved (R19) |
| `partial_report()`, `into_partial_report()` | `Option<&MediaReport>`, `Option<MediaReport>` | When the inventory was reached before a source failed |
| `observations()` | `Option<&Observations>` | What was seen before an inventory: `format_details()`, `diagnostics()` and `sources()`. The track identifiers and raw ticks of an ISO media segment are in its format details. |
| `usage()`, `record()` | `&Usage`, `&LimitRecord` | Always present and fixed-size (plan section 7.5) |
| `to_record()` | `ErrorRecord` | Also `From<&Error>`, which copies what the error holds, and `From<Error>`, which moves it, so a caller that gives the error up never holds two copies of its partial report |

Its message is the kind's, and for a source failure says where: `the source failed at byte 1048576`, `the source could not be opened` for a source that failed before any read, such as a file that does not exist (`cli.md` section 8.6), and `the source failed` where neither is known.

**Before the inventory.** `Observations` has no report entities. In Matroska and WebM the format details keep the requested metadata read before `Tracks`, including raw chapter times in nanoseconds with their edition and chapter nesting, tag targets, levels and values, and attachment declarations (plan Phase 5, tasks 9 to 11 and 14). These are stored values, not ownerless entries in `exact_values()`. Defer owned normalization and its range and conflict diagnostics until the inventory exists. A source failure after the threshold gives a partial report with the ordinary owners, even if no track entry has been read (section 5.2).

### 10.2 The error record

`ErrorRecord` is the serializable description of an error, and a root record. It has every accessor of `Error` except `source_failure()`, `into_partial_report()` and `to_record()`. In their place it has:

- `message() -> &str`;
- `source_failure_kind() -> Option<&str>`, the `std::io::ErrorKind` as a stable string such as `permission_denied`;
- `operating_system_error_code() -> Option<&str>`, the code that `std::io::Error::raw_os_error()` gives, in canonical decimal: digits, with a minus sign for a negative code, no plus sign and no leading zero, such as `"2"`. The type of that code differs by platform, an `i32` on most and a `usize` status on UEFI, whose error statuses have the high bit set and fit no `i32`, so the record keeps it as text, as the maintainer chose at the second review of the skeleton's first slice. Every platform's code fits 64 bits, signed or unsigned, and reading refuses any other text (section 12), in a record of any kind, one of a newer version included, as the third review of the skeleton's first slice asked;
- `cause_messages() -> &[String]`, the messages of the cause chain in order. A caller's I/O error can name a cause that came earlier in its chain, and the identity of a value behind `dyn Error` cannot be told for certain, since Rust may give one type several vtables and several types one. So the chain is followed for at most 32 causes, and a cause whose address and message both equal those of a cause already listed is left out, as the maintainer chose at the second review of the skeleton's first slice. The 32nd cause is never asked for its own, so no code of a caller's error runs beyond the bound, as the third review asked. The list always ends, a cyclic chain gives each of its messages once, a cause at the start of its parent with a message of its own is kept, and a chain of up to 32 causes loses only messages that it repeats at one address.

Reading an `ErrorRecord` gives an `ErrorRecord`. No API offers to turn it back into an `Error`. The CLI and the archives use only the record. A partial report and observations are two stopping points, after the inventory and before it, so reading refuses a record that holds both, and one whose record is not its partial report's (section 5.3), as the fourteenth review asked. As the fifteenth review asked, reading also refuses a partial report beside a known kind other than `SourceFailed`, since nothing else turns a probe that reached its inventory into an error (section 5.1), and a `reason()` that names a limit that the record does not hold as exhausted. As the sixteenth review asked, reading refuses a `SourceFailed` record without `source_failure_kind()`, which every source failure has, and a record of another known kind with `source_failure_kind()` or `operating_system_error_code()`; the review read both. A kind of a newer version may hold either, and may carry a partial report, and an `ErrorRecord` of such a kind keeps every member that it does not read and writes it back, as the maintainer chose, as a detection of a newer outcome does (section 8). As the review of the third slice's first part asked, which read `UnsupportedFormat` without a format, `UnknownFormat` with Matroska and 33 causes, reading also refuses a known kind whose members its ending of section 5.1 does not allow: `UnsupportedFormat`, `FeatureDisabled` and `NoStreamInventory` without the format that they name; `UnknownFormat` and `FormatNotDetermined` with a format or an `Outranked` candidate; a hint beside a known kind other than `UnknownFormat`; more than 32 causes; and a `source_identifier()` that the source table of its partial report or its observations does not hold. `SourceFailed` names a format or none. As the second review of that part asked, which read endings that section 5.1 rules out, reading also refuses an `UnknownFormat` with a candidate that was not rejected; a `FormatNotDetermined` with a `Validated` candidate, or with neither a `reason()` nor a `NotCheckable` candidate, which carries its own cause; a `CandidateCheck` with a cause beside a state other than `NotCheckable`, or with a cause other than `RangeUnavailable`, `TruncatedInput` or `LimitExhausted`, read alone too; a `FeatureDisabled` whose `reason()` is not `FeatureDisabled`, which names the feature; a `NoStreamInventory` without the `reason()` that stopped it; and a `SourceFailed` without its `source_identifier()`. What a record names exists in it: without a partial report, the record's first reasons name no stream, since none is known before an inventory, and the sources of the first reasons and the error's own source are in the observations' table, or, without one, the primary input alone, since a probe that requests a companion holds a partial report or observations; a partial report is of the error's format, when both are of this version; and the limit that a candidate's cause or an observed entry's reason names is exhausted. A kind, a state or a format of a newer version is not checked. As the third review of that part asked, reading also refuses:

- **An undetermined format that mixes its two rows,** as the review read one whose reason was a companion's decline and one whose candidates that could not be checked stood beside a reason of its own. Too few bytes have a `reason()`, the input's end, a limit or a kind of a newer version, and no candidate, as a detection of insufficient data has none (section 8); an ambiguous result has no `reason()`, and a candidate that could not be checked, or one of a state of a newer version, which only its version can tell, where the review read such a record of version 1.1 refused.
- **Candidates out of their rank or of the order of their checks** (section 5.1), and a record whose first reason of detection is not the first cause in their rank (section 5.3).
- **A partial report beside no format** of a known kind, since a partial report says that detection found the format, as the review read a Matroska partial report beside no format. A kind of a newer version may leave it out.
- **A source failure whose source's entry did not fail,** as the review read one that named a request that a resolver declined: the entry has the outcome `Failed`, or one of a newer version. No other entry is `Failed`, and none is beside an error of another known kind (section 5.5; the review of plan revision 293).
- **A first reason that names an observed request** and is not that entry's reason (section 6.15).
- **Since the fourth review of that part:** an error whose format is not the validated candidate's, and candidates where a known check stands between a newer state and an outranked candidate (section 5.1); a limit of detection that the record says stopped another part first, and an unknown, undetermined or unsupported format whose record names a part beyond detection; a known kind other than a source failure whose candidates have no cause beside a first reason of detection, as the review read an unknown format whose every candidate was rejected; and an observed request that returned no companion beside no first reason of the companions (section 5.3).
- **Since the sixth review of that part,** as the maintainer chose, which read an unknown format beside the companion requests exhausted: an error that ended at detection, an unknown, undetermined or unsupported format, exhausts neither `CompanionRequests` nor `SourcesOpened`, which only companion lookup charges, nor `HeaderBytesPerStream`, `RetainedPayloads` or `Streams`, which only the prober charges (plan section 7.5); and an error with neither a partial report nor observations, whose probe never reached its prober, exhausts no companion counter. A kind of a newer version is not checked, and a partial report's completeness checks its companions itself (section 5.3). The seventh review narrowed the last rule (below).
- **Since the seventh review of that part,** as the maintainer chose, which read `Streams` exhausted beside a primary file that could not be opened, and companion requests counted in the usage of an unknown format: a probe never ran its prober when it ended at detection, or when it is a source failure without a format, a partial report or observations, which failed before detection found a format, at the source's opening or while detection read. A disabled feature and a probe stopped before its inventory ran it (section 5.1), whatever they hold, since such a probe omits observations when it observed nothing (`json-output.md` section 4.4); so do a source failure that names its format and a kind of a newer version, which are not checked. A record whose probe never ran its prober exhausts no limit that only a later activity charges, none of the five of section 4.5; its `usage()` counts no companion request, no companion source opened and no payload retained; its observations, which an error that ended at detection may hold, name no companion; and its record names detection alone, in `first_stopped()` and among the first reasons.
- **An error that contradicts its partial data about companion lookup,** as the review of plan revision 287 asked, for G8.1, which read an error that counted a companion request, and one whose `reason()` was `CompanionNameUnavailable`, each beside a partial report whose companions were `NotEnabled`. The error's `reason()`, its usage and its record agree with everything that the partial report says, its kept reasons, its header states and its companions' status among it, or, without one, with the first reasons and the observed entries: whether lookup was on, which refusals came in which order (section 5.3), and how many companions were requested and opened (section 6.14). And a `reason()` of a companion's kind is one that a companion of the probe had: the companions fell short for it, by their status in the partial report or by their first reason in the record, and an entry gives `CompanionNotFound`, `CompanionDeclined` and every `CompanionLimited` that no refusal before a request can be. Where an error of a kind of a newer version has neither a partial report nor observations, only that version knows where its requests stand. A source failure says that the source which it names failed, whatever outcome the entry of that one has, so its partial data is held to that as to a `SourceFailed` of a part: where `sources_opened()` leaves none for it, it failed at its opening, and nothing was requested after it (the review of plan revision 295, which read a later request beside such an entry). And a `reason()` of a companion that was never requested is a reason of the companions too, so a partial report gives it or counts it. Where the error alone tells that a companion failed at its opening, the partial report's companions fell short for it, so they are not `Complete` and have their first reason (that of revision 296).
- **Fewer bytes read than the error's partial data read:** the error's `usage().bytes_read()` is at least its partial report's, as the review read 0 beside 64, and at least what its observed entries read, since every source charges the one budget (plan section 7.5).

## 11. Typed details

### 11.1 The two open enums

```rust
#[non_exhaustive]
pub enum FormatDetails {
    Matroska(MatroskaDetails),
    // One variant per probed format, added in its phase.
    Unrecognized(UnrecognizedDetails<FormatDetails>),
}

#[non_exhaustive]
pub enum CodecDetails {
    H264(H264Details),
    // One variant per parsed codec, added in its phase.
    Unrecognized(UnrecognizedDetails<CodecDetails>),
}
```

- `MediaReport::format_details()` returns the format's details. The container's per-stream details live inside them, reached by stream index, such as `MatroskaDetails::track(index)`.
- `Stream::codec_details()` returns the codec header's details.
- Both enums have `as_str() -> &str`, the kind's stable name, such as `matroska` or `h264` (section 1, rule 7, and section 2), and for the catch-all the name that it keeps, so a caller never matches `Unrecognized` to read it.
- `UnrecognizedDetails` is what a reader gets for a `kind` that a newer version wrote. It keeps the kind name through `kind() -> &str`, and the detail's other members as written, unread, which writing the enclosing detail gives back unchanged (section 12). Its lists are among those members, so the enum's `conflicts()`, `observed_lower_bounds()` and `exact_values()` give none for it, whatever its writer recorded: an empty list from it says nothing, as the review of tasks 12 and 13 asked the example and the rustdoc to say. Like `UnrecognizedKind`, it has no serialized form of its own (section 3.3), and its type parameter names the enum that read it (section 1, rule 5), so a format's catch-all never becomes a codec's, where its kind could name a codec that this version knows. The library never produces it while probing.
- In `0.1.0` the skeleton of task 11 has only the catch-all. Each format and codec phase adds its variant. Adding a variant to a non-exhaustive enum is a compatible change. Plan Phase 4, task 1, added the first, `CodecDetails::Flac(FlacDetails)`, whose members `json-output.md` section 8.1 gives: the streaminfo's fields, the FLAC-specific box's version and flags, and the channel mask of the Vorbis comment block. A variant's details keep their fields behind one box, so that a stream keeps its size whatever kind its codec has. A stream's details of a known kind stand only beside its codec and beside a header state that gives them, which `json-output.md` section 8.1 lists for FLAC (the maintainer's choice at the second review of plan Phase 4, task 1). Reading takes details without a field that this version knows beside every header state but that of a header which the report could not keep (section 5.4), since a later version may read a header of another form for the codec, whose fields have members of their own (`json-output.md` section 9; the reviews of plan revisions 276 and 277, for G8.1). A caller that finds every accessor of a kind empty learns nothing of the header from it.
- Phase 4, task 3, adds `CodecDetails::Opus(OpusDetails)`, `Vorbis(VorbisDetails)`, `Alac(AlacDetails)` and `Pcm(PcmDetails)` in `details`. Each accessor uses the name in [the JSON guide](../guide/json-output.md#82-opus-vorbis-alac-and-pcm). It returns an optional value of the stated width. Byte strings of variable length and the binary64 record are borrowed. A truncated variable field is absent until its last byte arrives. For Opus a pair of matrix dimensions records the presence of the entire matrix.
- For an unrecognized Opus identification family, `channel_mapping_family()` ends the stored prefix. The header is parsed with a warning and has no layout. The clock, usable channel count and pre-skip remain available. A newer JSON writer can supply consistent mapping fields. The ISO configuration retains a byte table for every nonzero family.
- `PcmDetails::format_tag()` returns `Option<u16>`. Its JSON form is a canonical decimal string. WAVE, QuickTime and ISO PCM fields are mutually exclusive even for a newer version. QuickTime version 2 preserves the six prescribed fields in file order. The accessors `always_3()`, `always_16()`, `always_minus_2()`, `always_0()` and `always_65536()` give optional `u16`, `u16`, `i16`, `u16` and `u32` values before `structure_size()`. After `audio_channels()`, `always_7f000000()` gives an optional `u32`. The reader verifies an out-of-range clock’s exact fraction and its one named input against `audio_sample_rate()` even when reading the details separately.
- An extensible WAVE format with exactly 22 extra bytes gives `extra_format_bytes()` as soon as the subformat GUID is complete. A larger declared extension may still lack its final bytes. QuickTime preserves the original channel and fixed fields even when they cause warnings. For a surplus record, stream details include the fields before the extra byte. A declared packet length can already prove a surplus at an earlier field.
- Phase 4, task 4, adds `CodecDetails::Aac(AacDetails)`, `MpegAudio(MpegAudioDetails)` and `AudioSpecificConfiguration(AudioSpecificConfigurationDetails)`. Each type lives in its own module under `details` and is re-exported there. The optional accessors match the names in [JSON section 8.3](../guide/json-output.md#83-aac-and-mpeg-audio). Flags return `Option<bool>`. Unsigned fields return the smallest of `u8`, `u16` and `u32` that holds the width shown, including identifiers that JSON writes in decimal strings.
- Every configuration has the common accessors `audio_object_type()`, `sampling_frequency_index()`, `sampling_frequency()` and `channel_configuration()`. An unknown audio object type is a known kind of configuration paired with `Codec::Unknown`. This pairing also covers a cut inside the first object type, with every configuration field absent. ADTS uses `AacDetails` even before the first field. A layer configuration uses `MpegAudioDetails` and leaves the frame properties absent. Its frame form keeps the rate of that frame in `frame_bit_rate()`. A stream rate needs separate evidence.
- `AacDetails` distinguishes the core channel count from the output. `implicit_extension_possible()` becomes available once the supported syntax is complete. An absent `spectral_band_replication()` or `parametric_stereo()` means the header did not decide the flag. An explicit false is preserved. An invalid extension frequency leaves the core rate intact. The warning identifies `extension_sampling_frequency_index` for reserved indices and `extension_sampling_frequency` for an explicit zero. A hierarchical core or trailing extension of type 22 leaves the output count and layout absent even with explicit stereo signaling. Readers accept `parsed` for previously deferred configurations when every known field required by the selected syntax is present and consistent. A complete ADTS or MPEG audio frame header excludes `partially_parsed_for_lack_of_bytes`. For a complete frame, `malformed` requires a reserved or forbidden code, an incompatible Layer II bit rate and channel mode, or invalid ADTS block positions. A newer writer may have more configuration syntax to read.
- Phase 4, task 6, part 6b, adds `CodecDetails::Av1(Av1Details)`, with `Av1CodecConfigurationDetails`, the configuration record that `configuration()` gives, and `Av1OperatingPoint`, each entry of the list that `operating_points()` gives. Each accessor uses the name in [the JSON guide](../guide/json-output.md#89-av1) and returns an optional value; the list is empty where no operating point was read, and the record absent where the header came from a temporal unit.
- Phase 4, task 6, part 6a, adds `CodecDetails::Vp8(Vp8Details)` and `Vp9(Vp9Details)`, the first video codecs' details, with `VpCodecConfigurationDetails`, the `vpcC` box that `configuration()` of either gives. Each accessor uses the name in [the JSON guide](../guide/json-output.md#88-vp8-and-vp9) and returns an optional value; a frame's fields and the box's stand side by side, each absent where its representation was not read.

- Phase 4, task 7, adds `CodecDetails::MpegVideo(MpegVideoDetails)`, `MotionJpeg(MotionJpegDetails)`, `ProRes(ProResDetails)`, `Dv(DvDetails)` and `Ffv1(Ffv1Details)`, with `MotionJpegComponent`, each entry of the list that `MotionJpegDetails::components()` gives. Each accessor uses the name in [the JSON guide](../guide/json-output.md#810-mpeg-1-and-mpeg-2-video-motion-jpeg-prores-dv-and-ffv1) and returns an optional value, except `MotionJpegDetails::components()`, which returns a slice, empty where no component was read (the review of revision 210). A chroma subsampling factor of FFV1 beyond the exact range, 2^53 to 2^33219, is an exact value of the stream's `chroma_format.horizontal` or `chroma_format.vertical`, which holds at most 10,000 digits; a larger factor keeps its stored exponent alone, the details' log2 field, with no exact value. Either representation withholds normalized chroma with one range warning when the header is eligible (sections 5.4 and 7). Each factor counts as soon as its exponent is read, even on a cut before the other. A malformed header keeps the factor evidence and codec finding but leaves eligible container chroma in place. The MPEG video details are one kind, `mpeg_video`, which both codecs share: those that hold the sequence extension stand beside `Codec::Mpeg2Video` alone, and the others beside either, the bitstream naming the codec (the maintainer's choice at plan Phase 4, task 7).

- Phase 4, task 8, part 8a, adds `CodecDetails::H264(H264Details)`, with `H264ConfigurationRecordDetails`, `H264SequenceParameterSetDetails`, `H264HypotheticalReferenceDecoderDetails`, `H264PictureParameterSetDetails` and `H264ParameterSetOrigin` (section 11.5). Each accessor uses the name in [the JSON guide](../guide/json-output.md#811-h264) and returns an optional value; the lists of parameter sets are slices, empty where none was read, and so are an HRD structure's three lists of its buffers' values, which its form writes when empty and requires (the review of revision 214). Part 8b, which reads the first picture's activation, adds `activation()`, an `Option<&H264ActivationDetails>` of the two identifiers that the activation named, and `primary_sequence_parameter_set()`, which the JSON form writes as the set's position in `sequence_parameter_sets` (the maintainer's choice at part 8b).
- Phase 4, task 9, part 9a, adds `CodecDetails::H265(H265Details)`, with `H265ConfigurationRecordDetails`, `H265ConfigurationArrayDetails`, `H265VideoParameterSetDetails`, `H265SequenceParameterSetDetails`, `H265HypotheticalReferenceDecoderDetails`, `H265SubLayerDetails`, `H265PictureParameterSetDetails`, `H265MasteringDisplayDetails`, `H265ContentLightLevelDetails` and `H265ParameterSetOrigin` (section 11.6); part 9c renames the two of the messages to `MasteringDisplayDetails` and `ContentLightLevelDetails`, in the module `details::supplemental`, which H.266's details share (the maintainer's choice). Part 9b, which reads the first picture's activation, adds `activation()`, an `Option<&H265ActivationDetails>` whose `picture_parameter_set_identifier()` is always there, since the slice alone activates, `primary_sequence_parameter_set()` and `slices_passed_over()`.
- Phase 4, task 9, part 9c, adds `CodecDetails::H266(H266Details)`, with `H266VideoParameterSetDetails`, `H266SequenceParameterSetDetails`, `H266PictureParameterSetDetails` and `H266ActivationDetails` (section 11.7).
- Phase 4, task 10, adds `CodecDetails::ThreeGppTimedText(ThreeGppTimedTextDetails)` with `ThreeGppTimedTextFont`, `WebVtt(WebVttDetails)` with `WebVttRegion`, `VobSub(VobSubDetails)` with `VobSubSetting`, `Pgs(PgsDetails)` and `DvbSubtitle(DvbSubtitleDetails)` (section 11.8).

Each phase designs its own detail type within these conventions and has it reviewed at its gate.

### 11.2 Naming and form

- A detail type is named after its format or codec with `Details`, in the submodule of that name: `details::matroska::MatroskaDetails`, `details::h264::H264Details`. A part adds the part's name: `MatroskaTrackDetails`, `H264SequenceParameterSetDetails`. A part that several codecs give alike has one type without a codec's name, as `MasteringDisplayDetails` and `ContentLightLevelDetails` of `details::supplemental`, which H.265 and H.266 share (the maintainer's choice at plan Phase 4, task 9, part 9c). Where a format and a codec share a name, the codec's details take the plain name and the format's add `File` in their phase, so `details::flac::FlacDetails` is the FLAC codec header's and `FlacFileDetails` will be the native file's of plan Phase 9 (the maintainer's choice on 2026-12-10); both kinds are named `flac`, in their two enums. The submodule is public, and the public API re-exports each detail type from `details`, so both paths name it, which the surface tests check from a dependent crate for each detail type, as the review of revision 163 of plan Phase 4, task 1, asked, which found `details::flac` private.
- Accessors are named after the specification's fields, spelled out in American English (R32, R35), with the specification's own spelling and section in the rustdoc. A detail keeps every field the library read, at its stored type: integers at their coded width, strings as decoded, floating-point values as `FloatingPointValue`. A value derived from a field goes to the normalized model, not here.
- A structure can be cut short, and a part read keeps the fields read before the cut (plan section 7.4). So every field that the input can cut off returns `Option`. A plain value is returned only where the detail exists solely after that field was read, such as a Matroska `DocType`, without which the format is not identified. Where several structures supply the same field, such as several parameter sets, each keeps its own value. The detail then names the structure that supplied the normalized fields.
- An element that a specification gives a default is returned as `Option<&StoredValue<Value>>`. A `StoredValue` has `value() -> &Value` and `is_stored() -> bool`, so a caller can tell a stored `FlagDefault` from the effective default (F1). Serialized, its value has the form of its type, so a `StoredValue<u64>` or `StoredValue<i64>` holds a decimal string whatever its value, as every 64-bit integer of the details does, where the review of the third slice's first part found a number. Text is a string and a floating-point value its width and bits, as the second review of that part asked, which found `StoredValue<String>` and `StoredValue<FloatingPointValue>` without the Serde traits while the field guide names a default of each, a Matroska track's `Language` and `SamplingFrequency`; a later phase that stores a default of another type gives that type its form. The effective default holds only once the element's omission is established: its parent was read in full without it. A parent cut short before the element was read leaves it absent, since an unread stored value and an omitted one cannot be told apart. The EBML versions follow the same rule.
- Serialized, a detail is a map with a `kind` member, the lowercase name: `"kind": "matroska"`, `"kind": "h264"`. The same rules as every other model type apply (section 12). Each kind's detail type reads and writes that form alone too, a form of another kind refused, as the review of revision 214 of plan Phase 4, task 8, asked, which found `H264Details` without either trait.

### 11.3 Where the other values go

Three kinds of value are not normalized fields but must not be lost. Each has one place, reached the same way for every format and codec through methods of the two enums. A caller therefore finds them without matching on a variant:

| Value | Accessor on `FormatDetails` and `CodecDetails` | Each entry |
|---|---|---|
| Raw values of a conflict | `conflicts() -> &[Conflict]` | `field() -> &str` (its name, below), `owner()`, `stream()`, and `values() -> &[ConflictingValue]`, each with its source's name and the value as text. The diagnostic of the conflict names the same field. |
| Observed lower bounds | `observed_lower_bounds() -> &[ObservedBound]` | `field()`, `owner()`, `stream()`, `value() -> &ObservedValue` (`Count(u64)` or `Time(Seconds)`). A partial count is never a total (plan section 8.3). |
| Values beyond the exact range | `exact_values() -> &[ExactValue]` | `field()`, `owner()`, `stream()`, `numerator() -> &str` and `denominator() -> Option<&str>` as decimal strings of at most 10000 digits, a rational reduced, as the maintainer chose at the second review of the third slice's first part, the denominator present exactly when the field is a rational, which reading checks for the fields that `json-output.md` section 8 lists, `"1"` for a whole one, and absent for an integer field, as the fourteenth review asked, and `inputs() -> &[ExactInput]`, the named inputs they were computed from (plan section 8.8). For a listed field, the value lies beyond the range that its normalized field holds: a part of the reduced rational, or the integer, beyond 2^53 − 1 in magnitude (section 7). The listed integer fields are unsigned, including the numeric target level of a tag set. |

Each entry names the entity whose field it is, so that an archive reader can match it to that entity:

- `field() -> &str`, the field guide's name, followed in a structure by the members that lead to the quantity, each behind a full stop, such as `coded_size.width`, `mastering_display.red.x_coordinate` or `channel_layout.channels.0.azimuth`. So `field()` and `owner()` together name one quantity, also where a stream has several of a kind (`json-output.md` section 8; the maintainer's choice at the review of plan revision 322). The reader checks this pair for uniqueness within each exact value list, including in standalone details.
- `owner() -> Option<&EntityLocation>`, the stream, edition, chapter, attachment, program or (from Phase 5, task 10) tag set, with the location of section 6.9. It is absent for a field of the whole report. Two chapters whose start times both lie beyond the exact range therefore keep one exact value each, each with its chapter's edition index and path. Two tag sets with the same targets keep distinct `target_level.value` entries by their set indexes.
- `stream() -> Option<usize>`, the owner's index when the owner is a stream, and absent otherwise; reading refuses another, as the review of the third slice's first part found an owner of stream 1 beside the stream 0. The enclosing stream then checks the index. That both exact FFV1 chroma factors name the same stream in details read alone is for the consistency check ([`consistency-check.md`](consistency-check.md) section 8.10).

The format-specific fields that the conflict compared also stay in their detail type, as read.

**Inputs to an exact value.** `ExactInput::name()` and `value()` return `&str`. The value is a canonical decimal integer. The 10,000-digit limit applies to the reduced result only. In recognized codec details, only a QuickTime version 2 PCM clock can supply an exact `sample_rate` and only AV1 sequence timing can supply an exact `frame_rate`. The only other recognized exact quantities that codec details can supply are the two shared FFV1 chroma factors. This restriction applies even without a normalized value. Format details keep their evidence separately. For chroma, the shared factor names remain `chroma_format.horizontal` and `chroma_format.vertical`. An asymmetric factor adds `blue_difference` or `red_difference` before the axis, as in `chroma_format.blue_difference.horizontal` (JSON guide section 8).

**Matroska and WebM statistics (Phase 5, task 10).** The digit bound applies after reduction, not to the original `TagString`. When either part of the winning rate exceeds 10,000 digits, the tag itself preserves the exact decimal. Omit the `ExactValue` as well as the normalized rate and provenance, but still issue the range warning at the winning `SimpleTag` for each affected stream. The bound changes neither conflict detection nor completeness. Section 6.9 covers storage refusal separately.

When retained, a statistic's `ExactValue::inputs()` gives exactly two inputs in order, `coefficient` and `scale`. Both values are nonnegative. Preserve every fractional digit in the coefficient and count those digits in the scale, including trailing zeros. For an integer the scale is zero. Keep the original text in the tag. Reduce the rational independently (field guide section 4.1 and JSON guide section 7.8).

**Text that was not decoded.** As G3.4 decided on 2026-11-30, a text whose encoding, declared by the file or chosen by the caller (section 4.3), no in-house decoder reads, or whose bytes do not decode in it, leaves its normalized value absent, never a guess. The details of the format that read it keep it as an `UndecodedText`, each format naming the member that holds it:

- `encoding() -> &TextEncoding`, the encoding that the file declares, or that the probe tried where the file declares none;
- `data() -> &[u8]`, the bytes as stored, never empty, since an empty text decodes in every encoding.

Reading refuses an undecoded text whose bytes its encoding decodes, so never one of ISO 8859-1, Windows-1252 or Mac OS Roman, which give every byte a character, and keeps the bytes of an encoding that no in-house decoder reads, a newer version's among them, as the review of plan Phase 3, task 12, asked. Each format pairs the record with a locator of its own, so that the bytes name the value that lacks them with or without its diagnostic: the toy format of repository builds with the offset of its title's element, as the maintainer chose at that review.

Three diagnostic codes, which every format shares, report a text that the probe guessed or could not decode (plan Phase 3, task 12): `text.encoding_assumed`, of severity `Information`, for a text that declares no encoding, decoded as UTF-8 or in the legacy text encoding; `text.encoding_unsupported` and `text.not_decoded`, of severity `Warning`, for an undecoded text whose encoding no in-house decoder reads and for one whose bytes do not decode. Each message names the encoding. A byte-order mark is looked for only where a format's rules allow one, and only among the encodings that its field allows, as the maintainer chose the same day and at the review of that task: the format reads the mark once, before the decoder, and no decoder drops one, so a U+FEFF after the mark, or at the start of a field that allows none, is a character of the text in every encoding scheme, as the Unicode Standard's clause C11 says of UTF-16LE.

### 11.4 Worked example: Matroska

The two formats use distinct variants `FormatDetails::Matroska` and `FormatDetails::WebM` with the same `MatroskaDetails` payload. Part 5b exposes document and segment information and basic track identities. Part 5c exposes all nine track flags and version notes for the track elements the walker visits. The remaining track fields, codec headers and content encodings follow in 5c. Tags, chapters, attachments and the remaining details follow in 5d. Requested work found in the input that these parts have yet to implement gives `UnsupportedStructure` for the affected part. This includes `SegmentFilename` and `ChapterTranslate` in discovery, and any unprocessed `CodecPrivate` in headers. Discovery records deferred fields of a reported track once for that stream. These fields do not imply that another stream may exist.

An interrupted `TrackEntry` keeps its known fields. Its protection stays unexamined unless what was read settles it (section 6.3), which nothing does before part 5c reads the encodings, and the discovery reason names the stream. Its unfinished header carries the stopping cause, including `SourceFailed` and the primary source in the list of reasons when a read failed. Where damage cut the entry short, it stays the cause of the stream and of its header, whatever ends the walk on the way past the rest of the entry, and that is a reason of discovery without the stream. Until then, reading a report refuses a stream without a protection, or with one examined in full, beside a header or a reason of discovery that says that its entry was cut short, and a header without the cause that discovery gives for the entry. A whole entry missing `CodecID` gives a malformed header. Only a read identifier can yield `Identified(UnknownCodec)`. A codec whose parser comes in a later phase, such as Theora, is `Identified(PendingParser)`, which is final, unless the entry has a `CodecPrivate` that this version leaves unread. Damage inside a `TrackEntry` leaves discovery incomplete for its stream alone, and so does a whole entry without a valid `TrackNumber`, `TrackUID`, `TrackType` or `CodecID`.

A copy of `Info` or `Tracks` that another one replaces leaves nothing behind: its damage, its refused fields and its deferred ones count only where the copy is the one reported. Damage inside a `SeekHead` leaves a warning and no shortfall. A field that a limit refused is `LimitExhausted` and never `DamagedStructure`. That includes a text that the working memory has no room to read, behind which the probe goes on, and where two limits refused fields, discovery has both reasons.

Where copies carry a `CRC-32`, the first whose checksum matches is reported, with the damage that a writer stored in it. The probe reads such a copy whole for it, within the read limit, the parts that it leaves unread and the rest of an element behind damage too. A mismatch gives the warning `matroska.checksum_mismatch`, whose message starts with the element's name in the specification, as `Tracks`.

Damage directly in a segment of known size hides the rest of that segment and nothing behind it. Once the `Tracks` was reached, the probe goes on at the segment's declared end, after any recovery: it lists the documents that follow, reports a repeated `Segment`, with `FurtherSegmentsNotExamined` even where its warning has no room, or trailing data, and adds `TruncatedInput` where the input ends before that end. A known length says the latter whatever stopped the probe ahead of it, a limit among them. What then ends the probe behind the segment is a reason of discovery alone, and the segment's own parts have `DamagedStructure`.

After structural damage, recovery checks indexed positions in byte order. It starts only where the damaged bytes, directly in the segment, hold no Element ID, since an element whose ID was read, or a cluster of unknown size around the damage, claims what follows. An indexed element whose ID was read ends recovery for the same reason where its size is damaged, or where the segment or the input ends inside that size. The decoded extent excludes the payload even if the index names the wrong element. The warning `matroska.seek_head_disagrees` says that an entry names another element than stands at its position, or a position without one, as far as the probe knows what stands there: up to where the enumeration stopped, that place included with every byte that was read there, at each position that recovery checked, and beyond the declared end of the segment or the largest offset. An ID counts from its first byte on, whether or not its size could be read. No other element starts in a header whose ID was read, or ahead of the end of an element whose size was, even where the input ends first. A limit that ends the probe takes nothing of that. An entry with a number that is no Element ID is wrong wherever it leads, and one that names a `CRC-32` of the segment itself is right. Of padding and other ignored elements that the working memory has no room for (`limits.md` section 4), only an entry is left in doubt that can lead to one of them, never one that leads into another element or names one that is never ignored. `Attachments`, `Cues` and `SeekHead` are ignored only beyond the number that a segment can have, so an entry that names one is in doubt only behind that many. Enumeration includes skipped copies. A second EBML header before the first document's `Segment` ends the probe with `NoStreamInventory`. Each checked header costs one work unit. A recovered `Tracks` header reaches the inventory immediately, with a warning and incomplete discovery. It needs what one met in order does, a whole header whose size stays inside the segment, so an element that the input's end cuts is recovered and has `TruncatedInput`, from every seekable source, whether or not it states its length.

The details keep a value that the specification forbids as the file stores it, as those of a codec do, and the common model takes none of it (plan Phase 5, task 1). Each has a warning `matroska.invalid_value` of its own, whose message names the element and the rule, such as `TrackNumber: the value must not be 0`. So a `TrackNumber` or `TrackUID` of 0 gives the stream no identifier and leaves its discovery `DamagedStructure`, and so does a `TrackType` of 0, whose stream has the kind of its codec. In WebM that type has the warning `matroska.webm_profile` too. A `TimestampScale` of 0 leaves the report without a duration and its timing cut short. A `PrevUUID` or `NextUUID` without a bit set names no segment, so the link has an external reference only for its filename, which counts as omitted where a limit refused it. A number whose length no number has is not kept.

A `TrackNumber` that several tracks have is one that each of them can have, so each keeps it, in the details and as its `native_identifier()`. But a block names its track by that number alone (RFC 9559 section 10), so it then names none of them. Each of these streams has `DamagedStructure` in discovery, and each of the numbers but the first in the file has a warning `matroska.invalid_value`, `TrackNumber: the value must be unique`. A `TrackNumber` of 2^56 or more is also one that a track can have, and no block can hold it: a block states the number in at most 8 octets of 7 bits each (RFC 9559 section 10; RFC 8794 section 4.3). Its track keeps it in the same two places and has `DamagedStructure` in discovery, and the number has the warning `TrackNumber: the value must be below 2^56 for a block to name it`, and none for another track that has it (the maintainer's choice at the review of plan revision 369). From plan Phase 5, task 7 on, no block is taken for such a track, nor for one without a number that a block can name: a codec header that lies only in blocks is `Malformed`, unless the track declares them encrypted or compressed in a way that this version never undoes, which gives the state of that declaration (the gate review of plan revision 370), and a configuration record that was read whole is the header (section 5.4; the gate review of plan revision 368). A track whose number a block can name, whose codec header lies only in blocks and whose blocks this build can read is `Identified`, `NoPackets` or `NoHeader`, where the whole segment has no block of it or none with a header (section 5.4). Blocks that are encrypted or compressed beyond this build give the state of that declaration instead, and a configuration record that was read whole is the header, `Parsed`, whether or not the track has a block (the review of plan revision 371).

A `LinkedSegment` gives `unique_identifier() -> Option<&Identifier>` and `filename() -> Option<&str>`. A `FurtherSegment` gives `position() -> &SourceOffset` in the primary input.

For each UTF-8 field read in part 5b, an invalid value leaves the text absent. The matching accessor returns `Option<&UndecodedText>` with encoding `Utf8` and the bytes before the first null octet (RFC 8794 section 13). The warning is `text.not_decoded`, whose message names the element. A linked segment exposes `undecoded_filename()`, including when the filename is the only evidence for the link.

`MatroskaDetails` keeps what the segment and its tracks state beyond the normalized model (plan Phase 5, task 14). Its main accessors:

| Accessor | Returns | Source (RFC 9559) |
|---|---|---|
| `document_type()` | `&str` | `DocType`: `matroska` or `webm` |
| `document_type_version()`, `document_type_read_version()` | `Option<&StoredValue<u64>>` | `DocTypeVersion`, `DocTypeReadVersion`, default 1 (RFC 8794 11.2.7, 11.2.8). The default stands for an element that a header read whole does not store or stores without data. A stored 0, which RFC 8794 forbids, stands here with its warning. Each is absent where nothing tells it: where it was stored with a length that no number has, whose fault a diagnostic names, or where the input, a limit or damage ended the EBML header ahead of it, as it can for the observations of an error (plan Phase 5, task 1; the review of plan revision 293). Where the probe ended inside that header, the observations have the warning `matroska.incomplete_header` at offset 0, unless damage had ended the header before (the maintainer's choice at the review of plan revision 315). |
| `segment_unique_identifier()` | `Option<&Identifier>` | `SegmentUUID`, 16 bytes in hexadecimal, as stored: one without a bit set, which no segment can have, with a warning |
| `previous_segment()`, `next_segment()` | `Option<&LinkedSegment>` | `PrevUUID` with `PrevFilename`; `NextUUID` with `NextFilename` |
| `segment_families()` | `&[Identifier]` | `SegmentFamily` |
| `timestamp_scale()` | `Option<&StoredValue<u64>>` | `TimestampScale`, default 1,000,000; a stored 0, which gives no time, with a warning; absent when the segment information was cut short before it was read, or not reached |
| `stored_duration()` | `Option<&FloatingPointValue>` | `Duration` as stored (F2) |
| `date_utc()` | `Option<i64>` | `DateUTC`, nanoseconds since 2001-01-01, as stored |
| `title()`, `muxing_application()`, `writing_application()` | `Option<&str>` | `Title`, `MuxingApp`, `WritingApp`; header elements, so not tags (F4) |
| `undecoded_title()`, `undecoded_muxing_application()`, `undecoded_writing_application()` | `Option<&UndecodedText>` | Undecodable bytes of the corresponding segment field |
| `further_segments()` | `&[FurtherSegment]` | Observed later segments with independent EBML headers, in file order. Each position is the start of that header, from which the remainder can be probed (RFC 8794 section 9). The list is bounded by the probe budget. An empty list alone cannot establish that the input has only one segment. |
| `tracks()`, `track(stream_index)` | `&[MatroskaTrackDetails]`, `Option<&MatroskaTrackDetails>` | One for each reported stream that is not embedded in another, in the order of the streams. An embedded one can have none, since no `TrackEntry` declares it |

A clean, confirmed end at an element boundary closes an unknown-size segment (RFC 8794 section 6.2). Discovery can then be complete under plan Phase 5, tasks 4 and 13. If a limit or unavailable range stops the walk, discovery records `LimitExhausted` with the limit or `RangeUnavailable`. It adds `EndOfInputNotObserved` only when the input length remains unknown and its end has not been established. For example, an unknown-size segment in `probe_bytes` can exhaust `WorkUnits` with the input length known.

A second `Segment` under the same EBML header gives a structural warning and `FurtherSegmentsNotExamined` regardless of its size. If its size is unknown, the walk stops at its header. Only the first segment is reported. The second has no restart position for `further_segments()`. Neither has an EBML header, `Segment` or `Void` behind the first segment whose size is damaged, which gives `DamagedStructure`. Other bytes there are trailing data: they give a warning and count as the input's end, on an input of unknown length too, and so does a single byte that starts no EBML header, `Segment` or `Void`.

`MatroskaTrackDetails` has `stream_index() -> usize`, the library's own, and the elements of the track entry. A track entry cut short keeps the elements read before the cut, and EBML fixes no order among the children of a master element, so the cut can fall before any of them. RFC 9559 makes `TrackNumber`, `TrackUID` and `CodecID` mandatory (5.1.4.1.1, 5.1.4.1.2 and 5.1.4.1.21), and each can still be absent from a track entry cut short:

- `track_number() -> Option<u64>` and `track_unique_identifier() -> Option<&Identifier>`, 0 where the entry stores it, which the stream never has. Tracks of a damaged file can have one number, or one that no block can hold (above);
- `track_type() -> Option<u64>`, the `TrackType` (5.1.4.1.3) as stored, a type that this version does not know and 0 among them, from which the stream has its kind;
- `codec_identifier() -> Option<&str>`, with `codec_identifier_data() -> Option<&[u8]>`, the stored bytes ahead of the first null octet, present exactly where one of them is no printable ASCII and the text has U+FFFD for it (section 6.4). Where the storage refuses either, both are absent;
- `codec_name() -> Option<&str>`, with `undecoded_codec_name() -> Option<&UndecodedText>` for a malformed name;
- `codec_private_data() -> Option<&[u8]>`, charged to the retained data;
- `codec_delay()` and `seek_pre_roll()`, default 0, as `Option<&StoredValue<u64>>`, and `default_duration() -> Option<u64>`, which has no default, each in nanoseconds as stored;
- `flag_enabled()`, `flag_default()` and `flag_lacing()` default to 1; `flag_forced()` defaults to 0. `flag_hearing_impaired()`, `flag_visual_impaired()`, `flag_text_descriptions()`, `flag_original()` and `flag_commentary()` have no default. All return `Option<&StoredValue<u64>>` (RFC 9559 sections 5.1.4.1.4 to 5.1.4.1.12). Edition, chapter and tag flags use the same form;
- `content_encodings() -> &[MatroskaContentEncoding]`, each with its order, scope, type and algorithm, the compressions among them. Each is an `Option<&StoredValue<…>>`, kept as observed whatever else the probe could not read: absent when the input, a limit, the reach of a forward-only source or a source failure ended the encoding before it, and the algorithm also when a "next" encoding covers it, or can, and the settings stayed undecoded (section 6.3, tenth to twelfth reviews). An order that repeats is kept as it is, and one whose length no number has is absent;
- `video() -> Option<&MatroskaVideoDetails>`, with the pixel, crop and display elements, `DisplayUnit`, the stereo, alpha and color elements, and a discarded `OldStereoMode`;
- `audio() -> Option<&MatroskaAudioDetails>`, with `SamplingFrequency` and `OutputSamplingFrequency` as `FloatingPointValue`, and `Channels`, `BitDepth` and `Emphasis`;
- `version_notes() -> &[ElementVersionNote]`, one note per affected occurrence in this track, subject to the storage limits.

`MatroskaDetails::version_notes() -> &[ElementVersionNote]` has the same for the elements of `Chapters`, `Tags` and `Attachments`, in one list for the segment (plan Phase 5, part 5d; the maintainer's choice at the review of plan revision 358). The position tells which element a note is of. Clusters and cues give no note, since a document of version 1 could need one for each `SimpleBlock`.

Each `ElementVersionNote` retains the EBML element ID, the byte offset of the first byte of that ID in the primary input, the applicable version bound and whether the probe read or discarded the element. An element of settings that a compression was undone to read has no ID of its own there. Its note, and each warning of it, has the offset of the `ContentCompression` or `ContentEncryption` that holds the settings, so several notes can share one (plan Phase 5, task 8; the review of plan revision 364). For an element newer than the document version, record its minimum version and the decision to read it with a diagnostic (RFC 9559 section 7). For an element past its last supported version, record its maximum version and the decision to discard it (RFC 8794 section 15.2). Apply the version 2 stereo rules first (RFC 9559 section 18.10). The enclosing track identifies the stream. The typed detail for each discarded field will retain the raw value as that field is implemented.

The accessors are `element_identifier() -> u32` (including the EBML length marker), `position() -> &SourceOffset`, `version_bound() -> u8` and `is_discarded() -> bool`. The bound is the last supported version when discarded and the first supported version otherwise. A read decision admits the element under the version rule. Its body can still be deferred, cut short or invalid. This version gives the notes in input order, those that share an offset in the order of the recovered settings. They belong to the selected copy of `Tracks`. The current walker reaches direct children of `TrackEntry`. Nested elements will contribute notes as their parents are implemented. An illegal duplicate skipped for exceeding its occurrence limit has only the existing damage warning. A note that cannot be retained gives the stream a discovery shortfall. A reader holds each note to its form by itself. Which element has which bound, where it can stand, in which order the notes come and which of them share an offset follow from the table and the walk of this version, to which [the consistency check](consistency-check.md) section 6 holds the probe. The version warning remains subject to its own limit. If allocating the warning ends the walk, the probe still attempts to keep the note and records any deferral already established by the element header.

An omitted mandatory flag takes its default only after the whole entry was read. An empty EBML element establishes its default immediately (`is_stored()` false) or, for an optional flag, explicitly states zero (`is_stored()` true). A cut before the flag leaves it unknown. A value above 1 stays in the details; a length above eight bytes gives no integer. An invalid length requires at least nine declared data bytes, even when the probe read only the element header. A subsequent `Info` must follow the declared end. Structural damage ending the entry cannot interrupt a valid flag payload. At EOF or a forward source failure, a valid unfinished flag declares at least one payload byte and reaches past the stop. The retained `Info` and all previously established fields, including empty flags that supplied defaults, precede the interruption. A storage failure while recording the version warning can stop the walk before even an empty flag gives its value. Either fault warns, leaves the corresponding Boolean absent and marks discovery damaged for the stream. Other flags remain independent. `flag_lacing()` has no disposition. For the selection rules by kind and format, see [the field guide](../guide/fields.md#41-matroska-and-webm).

```rust
if let Some(FormatDetails::Matroska(matroska)) = report.format_details() {
    if let Some(flag) = matroska.track(stream.index()).and_then(|track| track.flag_default()) {
        println!("FlagDefault {} ({})", flag.value(), if flag.is_stored() { "stored" } else { "default" });
    }
}
```

### 11.5 Worked example: H.264

`H264Details` keeps the configuration record with every parameter set that it holds, and the first 32 parameter sets of each kind of the stream's own data, the sequence parameter sets while their RBSPs fit the pool of 8 KiB that the comparison below reads, whose others it counts as `omitted_sequence_parameter_sets()` and `omitted_picture_parameter_sets()` (ITU-T H.264 7.3.2.1.1 and Annex E; ISO/IEC 14496-15 through its committed description; the maintainer's choices at plan Phase 4, task 8, and part 8b, and the review of revision 217). A set cut short keeps the fields read before the cut, so each of its fields is an `Option` (section 11.2). A truncated sequence parameter set can thus give `profile_idc` without `level_idc`.

| Accessor | Returns | Source |
|---|---|---|
| `sequence_parameter_sets()` | `&[H264SequenceParameterSetDetails]` | Each set kept, in the order read: every set of the configuration record, then those of the stream's own data that came before both the 33rd and the first whose RBSP does not fit what the pool has left (the review of revision 226). Each set has `origin()` (below), `profile_indication()` (`profile_idc`) and `constraint_set_flags()` (`constraint_set0_flag` to `constraint_set5_flag`, bit 7 first). It also has `level_indication()` (`level_idc`), `sequence_parameter_set_identifier()`, `chroma_format_indication()`, `bit_depth_luma_minus_eight()`, `bit_depth_chroma_minus_eight()`, `picture_width_in_macroblocks_minus_one()`, `frame_macroblocks_only_flag()`, the frame cropping offsets and the fields of its VUI, each an `Option`, with its two HRD structures through `network_abstraction_layer_hypothetical_reference_decoder()` and `video_coding_layer_hypothetical_reference_decoder()`, each an `Option<&H264HypotheticalReferenceDecoderDetails>`: plan Phase 4, task 8, part 8a, gives the VUI's fields to the set itself, as AV1's sequence header holds its color and timing, rather than the `video_usability_information()` of this sketch. |
| `picture_parameter_sets()` | `&[H264PictureParameterSetDetails]` | Each picture parameter set kept, in the order read, as the twelfth review asked: every set of the configuration record, then the first 32 of the stream's own data. Each set has `origin()`, `picture_parameter_set_identifier()` (`pic_parameter_set_id`) and `sequence_parameter_set_identifier()` (`seq_parameter_set_id`), each identifier an `Option`. The set's own identifier comes first (7.3.2.2), so a set cut short after it keeps it without the sequence set that it names. Plan Phase 4, task 8, part 8a, adds the rest of its fields, the slice group map's and the scaling lists' values passed over. |
| `primary_sequence_parameter_set()` | `Option<&H264SequenceParameterSetDetails>` | The set that the first picture activates, which supplied the normalized fields, one of `sequence_parameter_sets()`, whose position in that list the JSON form writes as `primary_sequence_parameter_set` (`json-output.md` section 8.11; the maintainer's choice at plan Phase 4, task 8, part 8b). Absent until the probe has observed that activation, below. |
| `activation()` | `Option<&H264ActivationDetails>` | What the first picture's activation named, as read: `picture_parameter_set_identifier()`, the first slice header's `pic_parameter_set_id` (7.3.3), and `buffering_period_sequence_parameter_set_identifier()`, the `seq_parameter_set_id` of the access unit's buffering-period SEI message (D.1.2), each an `Option`. The message activates the set that it names in an IDR access unit alone, and in another refers to the set already active (7.4.1.2.1, NOTE 3). Absent when neither was read; a walk that stopped before its first slice after the message gives the message's identifier alone, which the step that combines a sample with its record judges (the review of plan revision 227), beside whatever counts above 0 of sets omitted the walk gives (the review of plan revision 228). |
| `configuration_record()` | `Option<&H264ConfigurationRecordDetails>` | `AVCDecoderConfigurationRecord`: `configuration_version()`, `profile_indication()` (`AVCProfileIndication`), `profile_compatibility()`, `level_indication()` (`AVCLevelIndication`), `length_size_minus_one()` and the counts of parameter sets, each an `Option` |

**What the details show of an activation.** As the twelfth review asked, a caller who meets a link that resolved to nothing, or that the probe could not follow, reads in `activation()` what the first picture named and in the two lists what was available, with the identifiers of each set as read. `origin() -> &H264ParameterSetOrigin` says where a set of either list was read: `ConfigurationRecord`, `Sample`, or `ParameterSetTrack` (below), with the catch-all of rule 5. `Sample` names the stream's own data, a sample, a frame or the byte stream (the maintainer's choice at plan Phase 4, task 8). A slice that names picture parameter set 0, whose only copy names sequence parameter set 1 beside a record that holds only set 0, shows all three identifiers.

**Which set is primary.** H.264 activates a sequence parameter set in one of two ways: the first coded slice of a picture refers to a picture parameter set that names it, or a buffering-period SEI message of an IDR access unit names it. The set then stays active for the whole coded video sequence. A set must be available to the decoding process before its activation, and a later set with the same identifier replaces the earlier one's content (ITU-T H.264 7.4.1.2.1). So the primary set is the one that the first picture activates.

**The candidates.** The sets that the first picture could activate are those of the configuration record, those that precede the first picture's first slice in the bitstream, and, for an ISO track that links a parameter-set track, those of that track that are available to the first picture (below). The probe has **every candidate** in one of two cases:

- the binding keeps parameter sets out of the samples, as `avc1` does, the probe read the configuration record in full, and it read every set that a linked parameter-set track makes available to the first picture, or read the track's references in full and found no such link (below);
- or the probe read the first access unit up to its first slice, with every parameter set before it. `avc3` lets samples carry parameter sets, so it needs this case (ISO/IEC 14496-15 through its committed description; W3C ISO BMFF byte stream format, initialization segments). A byte stream whose first start code follows other bytes than zero bytes began within a unit, after sets that the probe could not read, so it never has every candidate: one that starts within a picture parameter set and repeats its sequence parameter set before a slice that names the picture parameter set is not damaged, and its slice's link establishes nothing (the review of plan revision 227). Nor does a byte stream that passed coded slices over before its first sequence parameter set, which began within a coded video sequence whose sets came before its bytes: one that starts at a slice that it passes over, then repeats its sequence parameter set before a slice that names a picture parameter set that it lacks, is parsed and not damaged, as it is when it starts a byte earlier, within a unit (the review of plan revision 229), and so does one whose first unit is one that 7.4.1.2.3 places after another, of its access unit or its sequence parameter set, which came before the stream's bytes: a slice data partition B or C, after its partition A, a slice of an auxiliary coded picture, the end of a sequence, filler data or a unit of type 0 or 20 to 31, after the first VCL NAL unit of the primary coded picture, or a sequence parameter set extension, right after its set (the reviews of plan revisions 230 and 232). Such a unit after a unit of the stream's that 7.4.1.2.3 does not place after that VCL NAL unit shows nothing, since the unit that it follows lies within the stream where the stream conforms: a partition B, `23 80`, between sequence parameter set 0 and a slice that names a picture parameter set 0 that the stream lacks leaves the stream damaged (the review of plan revision 232). A sequence parameter set extension that is not the next unit after a sequence parameter set (7.4.1.2.3) is malformed at its header wherever the walk judged the unit before it, before or after any SEI NAL unit, and as a sample's first unit, since no access unit starts with one, while a byte stream's first unit shows only that the walk began within its access unit, as above: `SPS, PPS, buffering period, SPS extension` before an IDR slice is malformed in both representations, and `SPS, SPS extension, PPS` reads on (the maintainer's choice at the review of plan revision 240). The end of the stream, a unit of type 11, ends its bitstream, after which "another bitstream may follow" (7.4.2.6), so that no set before that end is a candidate of a picture after it, but for the configuration record's, which belong to every sample. The walk reads the later bitstream from its first unit on, by the rules that section 11.6 states for H.265 ("The first access unit"; the reviews of plan revisions 262 and 263).

The H.264 phase states for each binding which case applies. For `avc3`, sets that agree prove nothing on their own: a set in the first sample can replace the record's, and a probe that stopped before that sample has only seen sets that agree.

**A linked parameter-set track.** The MP4RA registries, which are public, list an AVC parameter-set stream, the sample entry `avcp` ("Advanced Video Coding Parameters"), and a track reference of type `avcp` that links a track to one ("AVC parameter set stream link"). So the sets that a track's pictures use may lie in a linked track, outside its configuration record, and the record alone is not every candidate of such a track: a slice reference that only the linked track could answer may be valid. No public source describes that stream further, and the project reads public specifications only, never a paid standard. As the maintainer chose at the twelfth review:

- **The linked sets are candidates.** Plan Phase 6 reads the linked track's samples under the shared budget and takes each parameter set that the first picture can use as a candidate, of the origin `ParameterSetTrack`, in decoding order with the sets of the stream. Which samples of the linked track the first picture can use needs a public source that states it, which Phase 6 adds through GS.2 before it reads them.
- **Until the probe has them all,** the track does not have every candidate: when the link is found and its sets were not all read, while no public source states which samples count, and when the track's references were not read in full, so a link may exist unseen. No link is then called broken, and no set establishes a value that a missing candidate could contradict, as for any missing candidate (below). A diagnostic says that the linked track's sets were not read, and why.
- **That holds against every judgment of damage,** the early ones of a buffering-period message among them (below), as the review of plan revision 241 asked: a set of the linked track may answer a link that no set read answers, and may replace the record's set of its identifier. So a link that ends at one of the record's sets, or at none, is not followed: a message that names a set that the record lacks, one whose payload does not fit the record's set, and a set in the sample whose content differs from the record's damage nothing, and the record's sets establish no primary set.
- **A picture parameter set is read whatever set it names.** Its syntax depends on that sequence parameter set: a 4:4:4 one gives it twelve scaling lists with `transform_8x8_mode_flag`, any other eight (7.3.2.2). Where the set that it names may be one of the linked track, as one that names a set of the record, or none that was read, is, it is read both ways, and is malformed only where it is both ways, since the bytes contradict the syntax only then; at most one of the two can hold a whole set, so its fields are never in doubt, and a set cut keeps those that both give. The same holds without a linked track where no set of the identifier was read, since a sequence parameter set may come after the picture parameter set that names it and before its activation (the review of plan revision 242).
- **The sample's own sets stand.** A sample's NAL units follow one another in decoding order, so no set of another track comes between them, and a link that ends at a set that the sample holds is followed. Such a set can be primary, and what the sample's sets show damages the stream there too: a message whose payload does not fit the set that the sample holds before it, a set after the message whose content differs from that one's, two sets of the message's identifier after it that differ from each other, one of which changed the activated set whichever it was, and a picture parameter set of the sample that names another set than the message.
- **The linked track's own stream** is reported as Phase 6 decides for a track of the sample entry `avcp`.

**The primary set** is established only by observation, as the maintainer chose at the seventh review. The probe followed the chain of identifiers that the first picture activates, each link to a set that it read and kept. Each link is resolved where its activation happens, since a set must be available before it is activated (7.4.1.2.1), and the set of an identifier there is the last one with that identifier in decoding order, those of the configuration record first:

- **From the buffering-period SEI message** of that access unit, whose `seq_parameter_set_id` names the sequence parameter set directly (D.1.2). Where the access unit has one, it is the first message of its first SEI NAL unit (7.4.1.2.3), and the probe reads only that message: one elsewhere, which the specification does not allow, is not looked for (the maintainer's choice at plan Phase 4, task 8, part 8b). Whatever the first message's type, its `payloadSize` must end at the unit's `rbsp_stop_one_bit`, where `rbsp_trailing_bits()` start, or leave before it room for another message's `last_payload_type_byte` and `last_payload_size_byte` (7.2, 7.3.2.3), the stop bit starting a byte, since every message holds whole bytes, in a unit that holds no byte sequence that a NAL unit may not hold and that does not end with a zero byte (7.4.1); a unit that breaks either rule is malformed, so that `06 00 01 C0 40` and `06 00 01 C0 81` are, and so are `06 00 01 C0 03 00 40` and `06 00 01 C0 03 00 81` (the review of plan revision 225), and the messages after the first are not read (the maintainer's choice at the review of plan revision 223; the review of plan revision 224). An access unit delimiter, or the end of a sequence or of the stream, before the access unit's first SEI NAL unit and before any unit that may hold its picture, below, starts the access unit again, whose first SEI NAL unit the probe reads then, as after `SPS, PPS, end of sequence`, before an IDR slice that is the first picture's (the maintainer's choice at the review of plan revision 238); since an access unit holds exactly one primary coded picture, after its SEI NAL units, its delimiter is its first unit, and the end of a sequence or of the stream follows its primary coded picture (definition 3.1, 7.4.1.2.2, 7.4.1.2.3), a delimiter or either end after the access unit's first SEI NAL unit with no unit that Table 7-1 classes VCL in some annex, a slice extension of types 20 to 23 among the units that the walk passes over, since that SEI NAL unit (7.4.1.2.3), ends an access unit without a picture and is malformed, in a sample at its header, before its body, which neither the header storage nor a limit then keeps from the judgment, without its header's warning, which a unit gives only once it lies within the sample, so that the outcome and the warnings are the same however the bytes come and whatever the unit's length (the review of plan revision 240), and in a byte stream at its header, the message read standing, so that a sample of a message that names set 1, which the record lacks, a delimiter and an IDR slice damages the stream beside the record of either binding (the maintainer's choice at the review of plan revision 234). So is a unit there that 7.4.1.2.3 places after the first VCL NAL unit of the primary coded picture and that Table 7-1 classes VCL in no annex, filler data, a slice of an auxiliary coded picture or a unit of type 0 or 24 to 31, which would precede the picture, as after `SPS, PPS, buffering period, filler data` before an IDR slice, while after a unit that may hold the picture it is passed over, and before the access unit's first SEI NAL unit too, since the walk judges where a picture lies in the message's access unit alone (the review of plan revision 239; the maintainer's choice at that review). An SEI NAL unit, a parameter set or a unit of types 14 to 18 after such a unit since the access unit began, whether or not an SEI NAL unit came before it, starts another access unit, the end of a sequence or of the stream ends the access unit, and a coded slice after a unit of types 20 to 23, which 7.4.1.2.3 places after the primary coded picture's first VCL NAL unit, begins another access unit's picture (7.4.1.2.2, 7.4.1.2.3), and so does one after a slice of an auxiliary coded picture that follows such a unit, since the auxiliary picture follows the primary coded picture and its redundant pictures (7.4.1.2.3), as after `SPS, PPS, partition B, auxiliary slice` an IDR slice ends the walk partially parsed by design in both representations (the review of plan revision 240), and each ends the walk's access unit and the walk as a delimiter there does, below, in a sample once passed over whole, a parameter set, the SEI NAL unit or the slice unread, so that a sample of a slice extension, a message that names set 1 and an IDR slice ends at that message unread beside a record that holds set 0 alone, as a byte stream's walk ends at its header (the review of plan revision 239), so that no slice of a later access unit, whose picture parameter set may name another set, is judged beside the message, as after user data, a slice extension and a buffering-period message, and after a buffering-period message, a slice extension and a picture parameter set, a sequence parameter set, an SEI NAL unit or a unit of type 14, in both representations (the reviews of plan revisions 235 and 236; the maintainer's choice at the review of plan revision 237), and as sets 0 and 1, a picture parameter set 0 of set 0, a slice extension, a picture parameter set 0 of set 1 and an IDR slice end with no SEI NAL unit, as with one of user data before the extension, so that the first picture is the same whether or not an SEI NAL unit came (the review of plan revision 238; the maintainer's choices at that review). A slice data partition B or C after the access unit's first SEI NAL unit is malformed at its header, in a sample at its header too, whatever follows it: the partition A of its slice precedes it within its access unit (7.4.1.2.5, 7.4.2.9.2), and the walk reads the first partition A after that SEI NAL unit as the first slice, so that none came before the partition (the maintainer's choice at the review of plan revision 236); before that SEI NAL unit such a partition counts as a unit that may hold the picture, since the walk judges where a picture lies in the message's access unit alone (the maintainer's choice at the review of plan revision 238). Where such a unit came since the access unit began, the delimiter, or any of those units, ends the walk's access unit, whose picture may be that unit's, which the probe does not read, and the walk with it, any message read standing, judged as the message of a walk that read no slice, so that a sample of a message that names set 1, a slice extension, a delimiter and an IDR slice damages the stream beside the record of either binding too, and no slice after it is read, which leaves a walk that ends so beside a record whose samples may hold sets, or without a record, without every candidate, and a header that such a walk alone gives, a byte stream's or a sample's mapped alone, partially parsed by design, since the access unit's picture is of a type whose syntax no row parses, while a record read whole beside it stays the header (`json-output.md` section 8.11); a byte stream's walk that read no sequence parameter set yet, whose header starts after that set, starts the access unit again there instead (the maintainer's choice at the review of plan revision 235). A sample's walk, once it holds the unit's end, as it holds the slice's, so that the unit lies within the sample however the bytes come, judges the unit's header and scans the unit byte by byte as its bytes come, each byte once: the first message's `payloadType` and `payloadSize`, then its payload, whose first field, for a buffering-period or recovery-point message an Exp-Golomb code (D.1.2, D.1.8), and a recovery-point message's flags it reads bit by bit, then the bytes after the message, which hold the stop bit, before it holds the unit, so that the unit is malformed as soon as the bytes read show it, beside the header's `nal_ref_idc` warning: the message's own syntax, below; a `payloadType` or a `payloadSize` that leaves the unit's stated length too few bytes for the message, a byte at least for such a message's first field, and the byte of the stop bit; a rest of the payload, at a length of its first field that its syntax allows, that the unit's length cannot hold with the emulation prevention bytes that the bits that its syntax fixes call for, the leading zero bits of a first field still to read, the bit of 1 after them and a recovery-point message's alignment bits, or a buffering-period message's after a reading of its delay fields that fits (the review of plan revision 231), and the stop bit's byte after it, alone, after which one more emulation prevention byte in the payload may stand for a byte, or after room for another message's two fields, so that two bytes after the message are too many for the stop bit's byte alone where no such byte can come and too few for another message's two fields before it (the review of plan revision 230); and a byte after the message that leaves the unit's last byte, the stop bit's, after an emulation prevention byte, which only a byte of `0x00` to `0x03` may follow (7.4.1). So `00 00 00 07 06 00 32 C0 80 80 80` and `00 00 00 07 06 00 00 12 34 56 80` are malformed with seven work units, without the eighth byte, `00 00 00 04 06 00 00 80` with six, `00 00 00 06 06 00 01 C0 80 80` with seven, `00 00 00 05 06 00 01 01 80` with eight, without the stop bit's byte, and `00 00 00 08 06 05 02 00 00 03 01 80` with ten, at its emulation prevention byte, and `00 00 00 0B 06 06 07 00 00 02 FF FF FF FF 80`, a recovery-point payload of seven bytes, whose code of 22 leading zero bits at least calls for an emulation prevention byte that the unit has no room for, and `00 00 00 08 06 06 03 02 FF 90 80 80`, a recovery-point payload of three bytes, which can hold no such byte to take the second byte after it, with seven, at their size, and, beside a set whose NAL HRD of one buffer of 12-bit fields calls for 24 bits of delay fields, `00 00 00 09 06 00 04 80 00 00 03 40 80`, whose identifier fixes the payload's last byte as `40` or `C0`, before which no emulation prevention byte can come, nor before the stop bit's byte, at its identifier's byte (the review of plan revision 231), and `00 00 00 07 66 00 32 C0 80 80 80` gives `h264.reference_indication` too; the unit's reading takes the message and the unit's end from that scan and examines none of its bytes again (the review of plan revision 229). A byte stream's walk, which knows the unit's end only once the next start code shows it, scans the message as its bytes come, each zero byte once a byte other than 0 shows it the unit's, so that `00 00 00 01 06 06 0A`, ten bytes and `80` are malformed with seven work units, at the size, as a sample is, and a zero byte after which the unit is malformed both where the zero bytes are its own and where it ended before them shows it so, as `00 00 00 01 06 06 00 80` and `00 00 00 01 06 00 00 80` are with seven work units and `00 00 00 01 06 06 01 00 80` and `00 00 00 01 06 00 01 00 80` with eight (the review of plan revision 231), the zero bytes then read as its own, as a sample's length shows them, so that the fields that they complete warn, as the identifier 39 that the zero byte of `00 00 00 01 06 00 02 05 00 80` completes gives `h264.identifier` in a byte stream as in a sample (the review of plan revision 232), and a unit that the end of its packet cuts is malformed where its bytes show it, as `00 00 00 01 06 06 02 01`, a recovery-point payload of 16 bits whose code takes 15, is in both framings (the reviews of plan revisions 226 to 230). Zero bytes before such an end may be the unit's, which then goes on past them, or follow a unit that ended before them (B.2): the unit is malformed where it is both ways, as `00 00 00 01 06 06 01 00`, `00 00 00 01 06 00 01 00`, `00 00 00 01 06 06 00` and `00 00 00 01 06 00 00` are, a payload of one zero byte that no first field ends in, or of none, or a message that the unit's end cuts, and where it is one way, it ended the other (the review of plan revision 230); a unit malformed both ways keeps what it holds where it ended before them, as one that three zero bytes end does, so that a malformed sequence parameter set keeps its fields whatever zero bytes the end of the data cuts it after (the review of plan revision 231). The message's own syntax is judged byte by byte in every representation, as soon as the bytes read leave it no continuation (plan section 7.4): a `payloadSize`, as soon as the bytes of it read show it, beyond the fields of a buffering-period or recovery-point message at their longest, a first field of 63 bits, 4,096 bits of delay fields or four bits of flags, and seven alignment bits, so that a recovery-point payload of ten bytes, or one whose size starts with an `ff_byte`, and a buffering-period payload of 521 bytes are malformed at their size; a first field that leaves the payload no room at any length that its code may still take, counting the six zero bits that the byte after an emulation prevention byte starts with (7.4.1), or that leaves a recovery-point message no room for its flags and its alignment bits, seven at most, or two where the payload's last byte follows an emulation prevention byte; and a buffering-period message beside the sets, below. So `00 00 00 05 06 00 01 80 80` and `00 00 00 07 06 00 01 80 05 00 80` are malformed with eight work units, at the payload's last bits, `00 00 00 08 06 06 04 01 01 02 FF 80` with eight, where the code's bit of 1 shows it 15 bits long, and `00 00 00 0E 06 06 0A`, ten bytes of `FF` and `80` with seven, at its size (the review of plan revision 229). A unit shorter than the fewest bytes of what the walk reads of it, a parameter set's syntax, the message or a slice's first fields, is malformed at its header once its end is held, beside its header's warning, so that `00 00 00 03 66 00 80` gives `h264.reference_indication` (the review of plan revision 228). The message's syntax after its identifier depends on the set that it names: for each conformance point whose HRD parameters the set holds, NAL and VCL, two delay fields of `initial_cpb_removal_delay_length_minus1` + 1 bits for each of its `cpb_cnt_minus1` + 1 buffers (D.1.2, E.1.2), and for each whose parameters it does not hold, where an application signals its HRD by means that the specification leaves open, one buffer's two fields of the inferred 24 bits (E.2.1, E.2.2); then the payload's alignment bits, a bit of 1 and zero bits to the end of its byte where the fields end within a byte, and none where they end one (D.1.1, D.2.1). A payload that does not end so after the delay fields of a reading that the set allows contradicts that syntax: beside a set of the walk's own data, the last kept of its identifier where none of it was read and not kept, the walk is malformed at the message, whatever access unit holds it, and beside a set of the configuration record the stream is damaged (below), whether or not a slice follows the message, since its syntax reads the set whatever follows it. So beside a set with NAL HRD parameters of one buffer of 24-bit fields, a payload after an identifier of 1 bit holds seven bytes, or thirteen with a VCL HRD that an application signals, and `06 00 01 C0 80`, a payload of eight bytes, and one whose alignment bits are not a bit of 1 and zero bits are malformed; beside a set without HRD parameters, a payload holds the fields of one point or of both, of 48 or 96 bits, or ends after its identifier, which warns (below) (the reviews of plan revisions 226 and 227). Beside a set whose NAL and VCL HRD parameters give different values of `initial_cpb_removal_delay_length_minus1`, which E.2.2 calls for equal and D.2.2 gives the fields' length as, the two fields of each buffer of both points take one length, one of the set's two, which the set does not tell, so that beside two NAL buffers of 32-bit fields and one VCL buffer of 3-bit fields 192 or 18 bits of delay fields stand, and 0, 2, 4, 134 or 196 are malformed, wherever the set lies (a set whose two HRD structures give different lengths of a delay or time-offset field gives `h264.delay_lengths`, E.2.2; the reviews of plan revisions 231 and 232). Where the set's fields do not tell, as beside a set that the walk lacks, any set's readings stand: two fields of 1 to 32 bits for each of 1 to 32 buffers of each conformance point that the set's VUI gives, whose fields take one length where it gives both (E.1.2, E.2.2), and one buffer's two fields of the inferred 24 bits for each point of an HRD that an application signals, or none, an even count of bits, 4,096 at most, whose half is a length times 1 to 64 buffers, with 24 for such an HRD beside one point, so that a payload of 17 bytes of `FF` beside no set, whose 134 bits of delay fields have a prime half, 67, and 43 beside such an HRD, is malformed (the review of plan revision 230), and `06 00 01 80 80`, whose last seven bits hold no bit of 1 for the alignment bits after an odd count, is malformed beside no set, and so is a payload of 512 bytes of `FF`, whose identifier 0 leaves 4,095 bits, of which the last bit of 1 leaves 4,094 of delay fields, of half 2,047, which no reading gives (the reviews of plan revisions 228 and 229). The walk judges the message beside its own sets after each byte of it: before the identifier is read, each length that its code may still take, with the identifiers that it may then hold, beside the last set kept of each that the walk holds, whatever its range, so that a message that names set 32, which the walk read, is judged beside it as the resolution judges it, or beside any set for an identifier that names none, and the bits that it leaves after it, and once the payload is read, its last bits (the reviews of plan revisions 229 and 230). In a sample, each identifier that a set names fixes the bits of its code's suffix still to read, on which the emulation prevention bytes that the payload takes depend, and the identifiers that no set names are judged over the subtrees of the suffix that hold none, so that beside sets 15 and 16 that call for 48 and 22 bits of delay fields, or beside set 15 alone, the unit `00 00 00 09 06 00 04 08 00 00 03 01 80` after them is malformed at its eighth byte: the identifier 15 leaves 23 bits, too few for 48, and 16 makes the next byte above `03`, after which no emulation prevention byte can come before the stop bit's byte, while beside sets 15 and 16 that call for 22 and 48 bits the identifier 15 fits (9.1; the review of plan revision 233). The message precedes the first slice (7.4.1.2.3), and in an IDR access unit the set it names is activated at the message (7.4.1.2.1, D.2.2), so the link resolves to the last set with that identifier before the message. A set can be activated by a buffering-period message only in an IDR access unit (7.4.1.2.1, NOTE 3): the message of another access unit refers to the set already active, so the link is resolved the same way and checked as below, while the slice's chain names the primary set (the review of plan revision 224). A parameter set may come after the message and before the slice in the same access unit, and such a set was not available when the message activated its identifier.
- **From the first slice header,** its `pic_parameter_set_id` (7.3.3), read byte by byte as the slice's bytes come, each byte once, until a bit of 1 follows it: the last bit of 1 of the slice's payload is its `rbsp_stop_one_bit` (7.3.2.11), so a slice whose payload ends before such a bit has its stop bit within its first fields and is malformed, and no byte after that bit is waited for (the review of plan revision 223). A sample's slice whose length leaves fewer bits than the rest of those fields and that bit take at their fewest, the six zero bits that start the byte after an emulation prevention byte among them (7.4.1), is malformed as soon as the bytes read show it, before the bytes after them are needed (the reviews of plan revisions 224 and 225). An emulation prevention byte whose six zero bits take a code past 31 leading zero bits makes the slice malformed at that byte, whatever its length, in a byte stream as in a sample, as `65 02 00 00 03 00 00 03` is (9.1; the review of plan revision 233). Each field holds once a bit of 1 follows it, whatever comes after it, so that the IDR slice `65 E0`, whose third bit shows its `slice_type` of 0 to hold, warns beside its malformation, and `65 C0` does not (the review of plan revision 231), and the mapping judges the fields that hold: a `slice_type` beyond 9, or of a P, B or SP slice in an IDR picture or beside a primary set whose `max_num_ref_frames` is 0, gives the warning `h264.slice_type`, and a `first_mb_in_slice` beyond the macroblocks of the primary set's picture gives `h264.first_macroblock` (7.4.3; the review of plan revision 225). The link goes to the last picture parameter set with that identifier before the slice, and from that set's `seq_parameter_set_id` (7.3.2.2) to the last sequence parameter set with that identifier before the slice, unless the SEI message already activated it.

The two links name one set. A buffering-period SEI message's `seq_parameter_set_id` equals that of the picture parameter set that its picture refers to (D.2.2), an activated set stays active for the whole coded video sequence, and a set with its identifier keeps its content within that sequence (7.4.1.2.1). Where the probe followed both, the primary set is the one that the SEI message activated in an IDR access unit, and the one that the slice's chain names in another: with a copy of the set after the message, the first copy is primary beside an IDR picture and the last beside any other (7.4.1.2.1, NOTE 3; the review of plan revision 224). A link that the probe could not follow, because the picture parameter set was not read or kept, or was cut short before its `seq_parameter_set_id`, establishes nothing: the slice header alone never chooses a sequence parameter set. Nor does the SEI message beside such a slice, since the probe cannot tell whether the two links name one set: a message that names set 0 beside a slice whose picture parameter set, the 33rd and not kept, names set 1 establishes no primary set (the maintainer's choice at the review of plan revision 223). The probe tells the identifiers of the sets not kept apart, each from 0 to 255 and the first eight beyond, which no kind of set allows; where more of those differ, any of them may be the one that a link names (the review of plan revision 261). Neither does a sole candidate. With no picture read, as in an initialization segment without samples, no set has been activated, so none is primary.

**A reference that no candidate answers.** The probe has every candidate, and a link that it read cannot be resolved at its activation point:

- a slice's `pic_parameter_set_id` without a picture parameter set of that identifier before the slice;
- a picture parameter set's `seq_parameter_set_id` without a sequence parameter set of that identifier before the slice;
- a buffering-period SEI message's `seq_parameter_set_id` without a sequence parameter set of that identifier before the message, even where one follows between the message and the slice;
- the SEI message and the slice's picture parameter set naming different sequence parameter sets (D.2.2);
- a sequence parameter set with the identifier that the SEI message activated, between the message and the slice, whose content differs from the activated set's (7.4.1.2.1). The content is the RBSP: the bytes of the NAL unit after its header, with every `emulation_prevention_three_byte` removed (7.3.1, 7.4.1), compared byte for byte. The header is not compared: `nal_ref_idc` of a parameter set needs only to be nonzero (7.4.1), so two copies of one set can carry 1 and 3 and still agree. To compare them, the walk of the stream's own data keeps the RBSP of each sequence parameter set that it keeps in a pool of 8 KiB of fixed size, and a set whose RBSP does not fit in what the pool has left is counted as omitted, as the 33rd set is, with every sequence parameter set after it, and each set of the activated identifier read after the message is compared with the activated set once, as the walk reads it, where the walk kept that set, one that the walk counts so among them, so that a set of another content damages the stream whatever its length, as a work limit within it shows, while a set of another identifier, beyond 255 too, is not compared (the maintainer's choice at the review of plan revision 236; the review of plan revision 237); beside an activated set of the configuration record, which a sample's walk never holds, the walk keeps the RBSP of the first such set that it counts so, as the set that stands for the activated set, in storage of its own as large as the pool, with the CRC-32 and the length of all of it, a later one that differs from it showing a change, and the mapping compares it with the record's set: a difference shows the set changed, while agreement shows nothing and leaves the comparison hidden, as a set read and not kept hides a link (the maintainer's choices at the reviews of plan revisions 237 and 239); beside an activated set that the walk read before the message and counted so, whose link it does not follow, the first set of that identifier read after the message, kept or not, stands for it so, and a later one that differs from it shows that one of the two changed it, so that 32 sets 1, a set 0, a picture parameter set 0, a message that names set 0, two sets 0 of different content and an IDR slice are malformed and damaged, while equal ones leave the link hidden (the review of plan revision 238); a later set compared so shows a difference in the bytes that it holds, cut or whole, within the stand-in's first 8 KiB, and beyond them one of length or, at the same length, of CRC, so that the second set 0 there, cut 48 bytes in or 12 bytes in, or whole at the end of the data, which the walk reads as cut there, damages the stream too (the maintainer's choice at the review of plan revision 239); a set of the configuration record is compared from the record's own bytes (the maintainer's choice at plan Phase 4, task 8, part 8b, after the review of plan revision 220, which found that a digest alone compares no two sets byte for byte);
- a buffering-period SEI message whose payload does not end with its alignment bits after the delay fields of a reading that the HRD parameters of the set that it names allow (D.1.1, D.1.2), in a count of them that leaves the rest of the payload room in its unit (7.4.1), judged whether or not a slice follows the message, so that an `avc1` sample of the message alone, whose record holds every candidate, damages the stream too (the reviews of plan revisions 226 and 227).

The message's own link and its payload, the first and the last of these, depend only on the sets before the message, which the probe has read once a sample's walk, which starts the stream's own data, stands beside its record, whether or not the walk reached its first slice and whether or not the samples may hold sets, unless the track may link a parameter-set track that the probe did not read (above; the review of plan revision 241): an `avc3` sample of the message alone damages the stream as an `avc1` one does (the review of plan revision 228). So does a set of the message's identifier after it whose content differs from the activated set's, the fifth, which no slice can make conform: a sample of a message that activates the record's set 0, a set 0 of another content and an IDR slice damages the stream from that set's last byte on, before the slice's identifier. The mapping judges the payload beside a record's set at the counts of alignment bits that the bytes read and the unit's length allow the message, as the walk judges it beside its own, so that beside a record's set whose NAL HRD of one buffer of 12-bit fields calls for 24 bits of delay fields, `00 00 00 09 06 00 04 80 00 00 03 01 80` damages the stream from its eighth byte, the identifier's, as it is malformed there beside the sample's own set (the review of plan revision 233). A byte stream's walk has read every set before the message once it read the stream from its start and a sequence parameter set, after which it passes no slice over and no unit shows that the stream began within a sequence: from then on the walk is malformed as soon as the bytes read show the message's damages, whatever comes after them, so that set 0 and a message that names set 1 are malformed from the message's first payload byte, the identifier's, and set 0, a message that activates it, a set 0 of another content and an IDR slice that the end of the data cuts after `65 88`, before its identifier, are malformed from that set on (the review of plan revision 234). So is a zero byte that shows the message damaged both where it is the unit's and where the unit ended before it, as the zero byte of `00 00 00 01 06 00 08 08 00` after sets 0 completes the identifier 15, which no set is, and a set held in a call that the work allowance cuts, or in the last call that a limit or another end of the stream gives before it ends the stream, the end of the input, an unavailable range or a failed source among them (the review of plan revision 238), which the walk reads as the end of the data there would read it and finds malformed both ways or damaging, so that a work limit within a set 0 of another width after such a message, from the byte that shows its content changed, ends the walk malformed and damaged as that end does, and so does the header storage, the working memory or the cap beside any larger work limit (plan section 7.4, "Malformed" and "Bound on repeated work"; the review of plan revision 235; the maintainer's choice at the review of plan revision 237), and so does one within the first set after a message that named set 1 before any set, wherever that end shows the stream damaged; any parameter set held so whose bytes, read as that end would read them, show it malformed both ways ends the walk malformed there too, whatever the activation, as a sequence or picture parameter set whose identifier takes 32 leading zero bits does, beyond any range (9.1), once those bits and the bit of 1 after them are held, at a work limit, a source that failed or an unavailable range as at the end of the input (the review of plan revision 239); a wait for more bytes judges no set, so that the walk reads a set whole however the bytes come, and reads none again at each wait (plan section 7.4, "Bound on repeated work"; the maintainer's choice at the review of plan revision 236). A set that the end of the data cuts, or that a byte sequence that no NAL unit holds spoils, holds only the start of its RBSP, which differs from the activated set's only where the bytes held already do. A picture parameter set that the end of the data cuts after its `redundant_pic_cnt_present_flag`, which does not show whether `more_rbsp_data()` announces the fields after it, reads them where the bits held can be no stop bit and its alignment alone, so that `68 CE 3C 3F FF F0`, whose `0011 1111` there leaves a stop bit followed by bits of 1 after those fields, is malformed at the end of the data, at any limit and at a failed source, as a start code after it shows (7.3.2.2; the review of plan revision 240). Before its first sequence parameter set, the walk may yet pass a slice over, which shows that the message's access unit began within a sequence whose sets came before the stream's bytes, so there the message establishes nothing yet.

**The message's presence.** Where a set gives HRD parameters, its IDR access units, and the access units associated with a recovery-point message, hold a buffering-period message, and where it gives none, no message is present unless an application signals an HRD, by means that the specification leaves open, whose fields then take the inferred lengths, one buffer of two fields of 24 bits (D.2.2, E.2.2). So, as warnings that leave the header parsed (the reviews of plan revisions 226 and 227): the first picture's access unit, read from its start, an IDR access unit or one whose first SEI message is a recovery-point message, without the message that the primary set's HRD parameters call for gives `h264.buffering_period_missing`, where only the first message of the first SEI NAL unit can be it, so that `06 06 01 C4 80` before a picture that is not IDR gives it, a recovery-point message read whole for this, its `recovery_frame_cnt`, its flags of four bits and its alignment bits (D.1.1, D.1.8), so that `06 06 01 00 80`, whose code runs past its payload, and `06 06 01 C0 80`, whose alignment bits are zeros, are malformed instead (the review of plan revision 228), and its fields that the specification restricts give `h264.recovery_point` (D.2.8, 7.4.2.1.1): a `recovery_frame_cnt` at or beyond `MaxFrameNum` of the first picture's primary set, or at or beyond 65,536, the most of any set, as the walk reads it, and a `changing_slice_group_idc` beyond 2, as the walk reads it, or of 1 or 2 beside a first picture whose picture parameter set lacks the two slice groups of map type 3 to 5 that it calls for, so that `06 06 01 9C 80`, and `06 06 01 8C 80` before a picture of one slice group, warn, the latter beside the slice's picture parameter set whether or not its sequence parameter set is known (the reviews of plan revisions 229 and 230); the walk gives a field's warning as soon as the bytes read hold the field, so that a later byte that makes the unit malformed leaves it standing, as `06 06 01 9C 40`, `06 06 01 98 80` and, beside a set without HRD parameters, `06 00 01 C0 40` show (plan section 7.4; the review of plan revision 230); the first message is the activation's as far as the bytes read hold it, a buffering-period message from its identifier on, whatever bytes of its unit follow them, the byte that completes it among them, so that the identifier 39 of `06 00 02 05 00 80`, malformed at its zero byte, and the identifier 0 of `06 00 01 C0 80` beside the sample's own set that calls for 48 bits of delay fields stay in the activation beside the malformation (the review of plan revision 233), and so that `06 00 01 C0 40` beside a record's set without HRD parameters warns too, and an `avc1` or `avc3` sample `00 00 00 08 06 00 01 C0 03 01 FF 80` beside a record whose set calls for 48 bits of delay fields damages the stream from its eighth byte on, however much of the unit came (the review of plan revision 231), as the first eight bytes of `00 00 00 06 06 00 02 FF FF 80`, whose identifier 0 leaves 15 bits, and of a sample `00 00 00 0B 06 00 07 5F` and seven more bytes, whose identifier 1 names no set of the record, do before the payload is read whole (the review of plan revision 232); and a message that names a set without HRD parameters and ends after its identifier, without the delay fields of any HRD that an application signals, gives `h264.buffering_period_unexpected`, judged as the walk reads it beside its own set and by the mapping beside the record's, whether or not a slice follows it. A byte stream whose first start code follows other bytes than zero bytes began within a unit, so that its first access unit may lack its first units, and its message is not missed there, nor in one whose first unit is one that 7.4.1.2.3 places after another of its access unit, until, after one that it places after the first VCL NAL unit of the primary coded picture, the first access unit delimiter, parameter set, SEI NAL unit or unit of types 14 to 18 starts another access unit (7.4.1.2.3; the reviews of plan revisions 231 and 232); one that a delimiter starts is read from its start. A message's `seq_parameter_set_id` beyond 31 gives `h264.identifier` as the walk reads it, whatever access unit holds it, so that an access unit delimiter after it keeps the warning (the review of plan revision 226).

The stream then breaks the rules of activation, so it is damaged:

- no normalized field comes from the sets;
- the stream's header state is `Malformed`, with the reason `DamagedStructure` (section 5.4);
- a diagnostic names the identifier and the sets that were available;
- the details keep the sets read as `H264Details` keeps them (above): every set of the configuration record and the first 32 of each kind of the stream's own data, counting the others.

An `avc1` record whose only sequence parameter set is 0, while its picture parameter set names 1, is such a stream. So is an `avc3` access unit whose buffering-period SEI message names set 1, followed by the only set 1 and then the slice. Without every candidate, the missing set may simply not have been read, so the link establishes nothing, as above, but the message's own beside a sample's record, whose sets before the message the probe has read (above).

Otherwise `primary_sequence_parameter_set()` is absent, and no set is chosen by its position, which could describe a picture that was never coded:

- **Every candidate.** A normalized field comes from the sets only where every candidate gives the same normalized value: two sets of `profile_idc` 77 whose constraint flags differ, and which both indicate the Main profile, agree on it (the review of plan revision 223). Each candidate is the last set read of its identifier, since a later set with the same identifier replaces an earlier one's content (7.4.1.2.1). A sole candidate always does, and so do copies with the same content, so an initialization segment without samples still gives its set's values. The identity of the primary set stays unknown. Where the candidates disagree on a field, the disagreement rules the sets out as evidence for it, and a diagnostic names the field. As the tenth and eleventh reviews asked, the field then follows its own precedence in the field guide without the sets, and takes the next source there that gives it: the configuration record for the profile and the level, and its High-profile extension for the bit depth and the chroma format, as declared values (below; the maintainer's choice at plan Phase 4, task 8, part 8b), and then the container for the coded size, the bit depth and the chroma format, where it declares them (field guide section 3.4). Two sets that disagree on the coded size of a track whose container declares it therefore give the container's size, as declared. A field stays absent only where no later source of its precedence gives it.
- **Candidates missing.** No normalized field comes from the sets, since a set that the probe never read could hold the first picture's values. A diagnostic says so, and the details keep the sets read as above.

The normalized profile and level, such as "High" and "1b", are in `CodecInformation`. They come from the primary set, or from a value on which every candidate agrees, or else from the record. The provenance alone cannot tell the first two apart, since both are read from codec headers, so a caller combines it with the details:

| `profile_provenance()` | `primary_sequence_parameter_set()` | Where the profile came from |
|---|---|---|
| `Bitstream` | present | The primary set |
| `Bitstream` | absent | The value on which every candidate agrees, without the primary set's identity |
| `Declared` | absent | The configuration record's `AVCProfileIndication`, because the sets established no profile |
| `Declared` | present | The configuration record's too, because the primary set's `profile_idc` is reserved (below) |
| absent | absent or present | Nowhere: neither the sets nor the record gave one |

The same holds for the level and its provenance, where a primary set whose `level_idc` names no level of its profile gives none (below). **An observed primary set is the bitstream's evidence,** as the eleventh review asked. It is the set that the first picture activated, so it stands for the parsed header in the precedence of every field that it holds, whatever the other candidates say: when the first picture selects set 0 and set 1 has another level, the level is set 0's, with the provenance `Bitstream`. Another set may describe another coded video sequence, so it is no conflict. As the twelfth review asked, choosing the set chooses only the source of the bitstream's evidence. Each accessor still applies its own precedence in the field guide, and a source that ranks above the parsed header there still comes first:

- the profile and the level put the parsed header first (field guide section 3.3), so the primary set's values stand over the record's;
- the coded size, the bit depth and the chroma format put it first too, over the container's declarations (field guide section 3.4);
- in the ISO family, a `colr` box takes precedence over the color that the set's video usability information states, and a `clap` box over its cropping (ISO/IEC 14496-12, 12.1.5.1 and 12.1.4.1), and Matroska's cropping applies to the decoded frame (RFC 9559 section 15.1; field guide section 3.4). Those fields take the container's values, with the provenance `Declared`, and the set's own values stay in the details.

The primary set always has its `profile_idc` and its `level_idc`, and the provenance of the profile and of the level follows the valid normalized value, as the maintainer's review of plan revision 222 asked for the level. A `profile_idc` that the specification reserves gives no profile, with the diagnostic `h264.profile` (section A.2; the maintainer's choice at the review of plan revision 250, over the number without a name, which hid a valid profile of the record), and a `level_idc` that names no level of the set's profile gives no level, with `h264.level` (field guide section 5.1), 9 and 11 beside a reserved profile among them, which name level 1b or 1.1 by the profile. The profile then takes the record's `AVCProfileIndication`, and the level its `AVCLevelIndication`, as declared, with the provenance `Declared`, or stays absent where the record's is reserved too, with `h264_configuration.profile` or `h264_configuration.level`; `primary_sequence_parameter_set()` then still names the set, whose `profile_indication()` and `level_indication()` keep the coded values. A field that the primary set lacks, because a cut fell before it, takes the next source of its precedence without the sets, such as the container's coded size; no other candidate stands in for it.

**A record beside the set that supplies a value.** The committed description of ISO/IEC 14496-15, written from public sources, gives the record's `AVCProfileIndication`, `profile_compatibility` and `AVCLevelIndication` as the profile, compatibility byte and level "for the configuration", and no public source says how they must relate to the parameter sets. A record can describe more than one set, so, as the twelfth review asked, a record that differs from the set that supplies a value is no conflict:

- the set's value stands, by the field guide's precedence, with the provenance `Bitstream`: a record of level 4 beside a primary set of level 3.1 gives the level 3.1;
- the details keep both raw values, the record's in `configuration_record()` and the set's in its own details;
- no diagnostic calls the difference a conflict, for the profile, the compatibility byte or the level.

The paid standard is never read, so a rule that only it states is not adopted. A public source that states one would come through GS.2, and the H.264 phase would then add what it implies.

**While the primary set is unknown,** the candidates' agreement and the fallback apply. The sets then establish no value when the candidates disagree on it, when candidates are missing, and when a candidate that would supply it was cut short before the field. The record is then the next source for the profile and the level, and its High-profile extension for the bit depth and the chroma format, by the precedence of the field guide, and its value counts as declared: a value that the container states for the configuration, not proof of the first picture's set. A diagnostic names a disagreement, and the details keep each set's coded value, so a caller who needs the first picture's own profile reads it only from `primary_sequence_parameter_set()`.

**Where a set can end.** `profile_idc`, the constraint flags and `level_idc` come before `seq_parameter_set_id` in a sequence parameter set (7.3.2.1.1). The primary set is established through its identifier, so it always holds its `profile_idc` and its `level_idc`, and a cut can only fall after them, such as before `pic_width_in_mbs_minus1`. A set that was cut short before its profile or level never has its identifier, so it is never primary. It is still among `sequence_parameter_sets()`, as each set read is. As the tenth review asked, the example shows the two kinds apart:

```rust
if let Some(CodecDetails::H264(h264)) = stream.codec_details() {
    if let Some(set) = h264.primary_sequence_parameter_set() {
        match set.picture_width_in_macroblocks_minus_one() {
            Some(width) => println!("primary set: pic_width_in_mbs_minus1 {width}"),
            None => println!("primary set: it ends before pic_width_in_mbs_minus1"),
        }
    }
    for set in h264.sequence_parameter_sets() {
        match (set.profile_indication(), set.level_indication()) {
            (Some(profile), Some(level)) => println!("set read: profile_idc {profile}, level_idc {level}"),
            (Some(profile), None) => println!("set read: profile_idc {profile}; it ends before level_idc"),
            _ => println!("set read: it ends before profile_idc"),
        }
    }
}
```

### 11.6 H.265

`H265Details` follows H.264's details where the two Recommendations agree (plan Phase 4, task 9, part 9a). Each accessor uses the name in [the JSON guide](../guide/json-output.md#812-h265) and returns an optional value; the lists are slices, empty where nothing was read.

- **What it keeps.** `configuration_record()`, an `H265ConfigurationRecordDetails`; `configuration_arrays()`, the header of each of its arrays; `video_parameter_sets()`, `sequence_parameter_sets()` and `picture_parameter_sets()`, the first 16, 16 and 64 of the base layer, whatever holds them, with a count of the others for each kind (the maintainer's choice, over H.264's rule, which keeps every set of the record); `mastering_display()` and `content_light_level()`, the stored payloads of the first of the two SEI messages; and `unread_bytes()`, the bytes after the record.
- **Which set gives the normalized fields.** The rules of section 11.5 hold: while no observed activation names the primary set, a field, the scan type among them, comes from the sequence parameter sets where every candidate gives the same value, the last set of each identifier a candidate, and only where every sequence parameter set that the first picture could activate was read and kept, which the record alone shows for `hvc1` alone, whatever video or picture parameter sets were not kept, since those give no field (the maintainer's choice at the review of plan revision 250); and the configuration record declares the profile, the tier, the level, the bit depth and the chroma format where the sets establish none, with the provenance `Declared`. A width or a height that ITU-T H.265 section 7.4.3.2.1 forbids, 0 or no multiple of the smallest coding block, gives no coded and no visible size, with the diagnostic `h265.picture_size`, and stays in the details as stored (the review of plan revision 247). So does a profile that Annex A reserves, by its identifier or by its constraint flags, with `h265.profile`, and a tier that section A.4.1 forbids beside its level, the High tier below level 4, with `h265.tier`: the level stands, and the record, whose own are judged alike with `h265_configuration.profile` and `h265_configuration.tier`, declares neither a tier nor a level that is forbidden beside the one that the sets give (the review of plan revisions 248 and 249). Level 8.5 has no tier: its `general_tier_flag` is 1, a 0 gives `h265.tier`, and decoders ignore either (section A.4.1). Compatibility flags without the one of the set's own `general_profile_idc`, with one of an identifier that no annex specifies, or with one of an identifier of 4 to 14 of which the constraint flags beside it, where the syntax states them, indicate no profile, beside 2 without one of 4 to 11 `general_one_picture_only_constraint_flag` alone, which 12, 13 and 14 need 0, give `h265.profile_compatibility`, or `h265_configuration.profile_compatibility` for the record, and leave the profile, which the identifier indicates by itself (sections 7.4.4, A.3, G.11.1, H.11.1 and I.11.1; the last after the reviews of plan revisions 252 to 254); so does one of an identifier outside Annex A in a video parameter set of one layer (section 7.4.4). A `sar_width` and a `sar_height` that are not relatively prime give no pixel aspect ratio, with `h265.aspect_ratio`, and `matrix_coeffs` that section E.3.1 forbids beside the set's chroma format, bit depths or `colour_primaries`, as the identity of RGB beside 4:2:0, give no matrix coefficients, with `h265.matrix_coefficients`, while the color's other components stand (the review of plan revision 250). A bit depth beyond 16 gives none, with `h265.bit_depth`, but a monochrome set has luma's alone, which its chroma field does not change. A `frame_field_info_present_flag` of 0 beside a `field_seq_flag` of 1 or beside both source scan flags at 1, or a `field_seq_flag` of 1 beside `general_frame_only_constraint_flag`, contradicts section E.3.1 and gives no frame rate, with `h265.frame_field_information`; and every duration of a sub-layer beyond its range warns, `h265.timing`, whether or not a rate would come from it. Three rules warn and withhold nothing: constraint bits that the syntax of the profile reserves, which decoders ignore, `h265.reserved_constraint_bits` or `h265_configuration.reserved_constraint_bits` (section 7.4.4); a temporal nesting flag of 0 in a set of one temporal sub-layer, `h265.temporal_nesting` (sections 7.4.3.1 and 7.4.3.2.1); and `reserved_zero_2bits` other than 0 in the places of the sub-layers that a set lacks, `h265.reserved_sub_layer_bits`, which `sub_layer_reserved_bits()` keeps (section 7.4.4; the review of plan revision 252). A video parameter set, which gives no field, warns of its profile, its tier and its level as a sequence parameter set does, with the same codes, unless its base layer is not in the bitstream, whose structure decoders ignore: every bit of that structure and its `vps_sub_layer_ordering_info_present_flag` are then 0, and it states a layer more, without which it warns, `h265.external_base_layer` (sections 7.4.3.1 and F.7.4.4; the review of plan revision 252). A parameter set too short for its syntax makes the record malformed with its NAL unit header's warning kept (the review of plan revision 251), whatever limit or other end keeps the bytes after that header away, and an array whose reserved bit is not 0 warns, `h265_configuration.reserved_bits`, though its count of units is malformed (the review of plan revision 252).
- **The first access unit** (part 9b) is header work for every binding whose container has a sample, `hvc1` among them (section 5.4). The walk of a sample or a byte stream reads each parameter set of the base layer ahead of the first slice segment, then the slice's header to its `slice_pic_parameter_set_id`, which `activation()` gives. Units of other layers and of reserved types are passed over, as decoders remove them (ITU-T H.265 section 7.4.2.2), a coded picture of a reserved type among them, so that the first picture is the first that a decoder decodes (the maintainer's choice, over a header partially parsed by design there). The end of the bitstream ahead of that picture ends all that came before it: the unit after it is the first of another bitstream (section 7.4.3.7), whose pictures activate no set of the one before. The sets before that end are neither listed nor counted, the slices passed over before it are not counted, and whatever the stream's bytes lacked before it, the sets after it are every candidate, beside those of the configuration record, which belong to every sample. That holds whatever unit leads the later bitstream, since the walk read it from its first unit on: filler data there shows no picture that the bytes lack, and a coded slice ahead of every set is the bitstream's first picture, which a byte stream does not pass over, and whose link no set answers (the review of plan revision 263). The diagnostics of the units before that end stand, those of its sets and of its messages among them. A stream that holds no unit after that end keeps what it held before it (the review of plan revision 262).
- **The primary set,** `primary_sequence_parameter_set()`, is the one that the slice reaches through its picture parameter set, and gives every normalized field whatever the other sets say. The slice alone activates: the SEI message of active parameter sets is not read (the maintainer's choice), since an activated set stays active for the whole coded video sequence (section 7.4.2.4.2). Each link resolves to the last set of its identifier ahead of the slice, the configuration record's sets first. None is primary where a set of the slice's or of the picture parameter set's identifier was read and not kept, as section 11.5 tells the identifiers of such sets apart, whichever of the record and the sample held each set (the review of plan revision 261). Where every candidate was read, a link of the two that no set answers damages the stream, which gives no field, with the error `h265.activation_damaged`, which names the link and the identifiers of the sets read.
- **What warns and changes nothing else** in the first access unit: a unit out of the order of section 7.4.2.4.4, such as a delimiter that is not the first unit of its access unit, filler data or the end of a sequence ahead of the picture, whatever its layer, or a coded slice of another layer after the end of the bitstream, `h265.unit_order` (the maintainer's choice, over a malformed stream, as H.264's is, whose first SEI NAL unit activates a set; the reviews of plan revisions 261, 262 and 264 for the units of other layers, whose delimiters have no place in section 7.4.2.4.4, and whose end of a sequence follows a picture of its layer, sections F.7.4.2.2 and F.7.4.2.4.4); a video parameter set that the primary set names and that no set read has, `h265.video_parameter_set_missing`, since decoders of Annex A's profiles may ignore video parameter sets (section 7.4.3.1; the maintainer's choice); a primary set of more temporal sub-layers than its video parameter set states, or without temporal nesting beside that set's, `h265.video_parameter_set_disagrees` (section 7.4.3.2.1; the review of plan revision 262); a `TemporalId` that sections 7.4.2.2 and 7.4.7.1 do not allow, `h265.temporal_identifier`: one that a unit's type forbids, in any layer (section F.7.4.2.2); one that leaves the access unit none beside those of the units before it, the picture among them, a picture passed over too, as filler data other than the picture's own, or a video parameter set after a delimiter of 1, whether or not the picture has come (the review of plan revision 261), and as a coded slice of another layer other than the base layer's picture before it (the review of plan revision 262); that of the activated picture parameter set above the picture's, whether or not a set answers the link after it; and that of a picture above the lowest sub-layer whose type is none of `TSA_N`, `TSA_R`, `RADL_N`, `RADL_R`, `RASL_N` and `RASL_R`, where the primary set's `sps_temporal_id_nesting_flag` is 1 (the review of plan revision 260), or of a picture above the sub-layers that the primary set or its video parameter set states, `sps_max_sub_layers_minus1` and `vps_max_sub_layers_minus1` (sections 7.4.3.1 and 7.4.3.2.1; the review of plan revision 261); and a first slice segment whose `first_slice_segment_in_pic_flag` is 0, `h265.first_slice_segment`, whose picture parameter set is that of its picture all the same (section 7.4.7.1).
- **A byte stream** passes the coded slices before its first sequence parameter set over, counts them in `slices_passed_over()` and warns, `h265.slices_passed_over`, but for those of a bitstream that follows the end of another (above). One that began within a unit, within an access unit or after a coded picture may lack sets that came before its bytes, so that a link that no set answers damages nothing there. A unit that follows a picture, of whatever layer, shows such a beginning until a unit of the base layer starts an access unit; a unit of another layer starts none (section 7.4.2.4.4; the review of plan revision 261).
- **The mastering display and the light level.** The messages, those of the configuration record's SEI arrays first and then those of the prefix SEI NAL units ahead of the first slice, give `mastering_display()` and `content_light_level()` of the stream's video, each value of the provenance `Bitstream`, after the container's own. A message counts from the last end of a sequence, or the last slice that a byte stream passed over, on, so that none describes the pictures of another sequence (the maintainer's choice at part 9b): the configuration record's, which come before the stream's data, count no more once a sample's walk passes such an end, whether or not the sequence after it has its own (the review of plan revision 260). The diagnostics of the messages that count no more stand, as those of their units do, a disagreement of the configuration record's with those that a sample holds before that end among them (the review of plan revision 263). It holds once a bit of 1 follows it in its unit, whatever messages of zero bytes come between. A coordinate or a luminance outside the range that the specification gives it, and a light level of 0, is unknown and gives none; the details keep it as stored. A minimum luminance of 5 candelas per square meter beside a maximum of 5, which section D.3.28 forbids, gives no minimum, with the diagnostic `h265.mastering_display` (the review of plan revision 250). Every message of the two types is read whole, one after the first of its type too, which is not kept (the review of plan revision 247); one whose fields differ from the first's gives the diagnostic `h265.messages_disagree`, in the same NAL unit or in another, since those that apply to one coded video sequence have the same content (sections D.3.28 and D.3.35), and the first stands (the review of plan revision 251). The header does not need the messages: a SEI NAL unit that breaks its syntax gives those before the fault, with the diagnostic `h265.supplemental_message`, and leaves the header as it is. That holds in a byte stream too for the bytes that no NAL unit holds, such as 0x000003 before a byte above 0x03, wherever they come between the start code of a prefix SEI NAL unit and the next one, where a sample passes its unit by its length (the review of plan revision 262); in or after any other unit they are damage to the byte stream, whose units they delimit, and make it malformed. A payload longer than its fields holds an extension, which is not read and ends with its bit of 1 in its last byte (section D.2.1).
- **What it does not keep.** The profiles, levels and picture buffering of the sub-layers, the scaling lists, the reference picture sets and the buffers of the HRD parameters are read past; the HRD structures of a video parameter set, the fields of a picture parameter set after its identifiers, and the 3D, screen content coding and reserved extensions are not read. A set whose unread structures cannot fit the bits after the fields read, or that bytes no NAL unit holds end, is malformed all the same (the review of plan revisions 248 and 249).

### 11.7 H.266

`H266Details` follows H.265's details where the two Recommendations agree (plan Phase 4, task 9, part 9c), for a start-code byte stream alone, since no free source gives H.266's configuration record, which also holds the length of its NAL units (G1.6). Each accessor uses the name in [the JSON guide](../guide/json-output.md#813-h266) and returns an optional value; the lists are slices, empty where nothing was read.

- **What it keeps.** `video_parameter_sets()`, `sequence_parameter_sets()` and `picture_parameter_sets()`, the first 16, 16 and 64, with a count of the others for each kind; `mastering_display()` and `content_light_level()`, of the types that H.265's details give; `activation()`, `primary_sequence_parameter_set()` and `slices_passed_over()`. A set's details hold the fields that describe the format and not the coding tools, the reference picture lists or the sizes of the buffers, which are read past and checked where the syntax decides where the next field lies (the maintainer's choice; a later release can add them).
- **The sets of every layer** share the values of their identifiers (ITU-T H.266 sections 7.4.3.3 to 7.4.3.5), so that the walk keeps a set whatever its `nuh_layer_id`, where H.265's keeps those of the base layer. The first picture is the first coded picture of any layer. A unit whose `nuh_reserved_zero_bit` is 1, or whose `nuh_layer_id` lies above 55, is ignored, as decoders ignore it (section 7.4.2.2), and so is one of a reserved or an unspecified type.
- **The first picture's header** activates (section 7.4.3.8): `ph_pic_parameter_set_id` names the picture parameter set, which names the primary sequence parameter set. The header lies in a unit of its own ahead of the first slice, or in that slice's header where `sh_picture_header_in_slice_header_flag` is 1, whose own header stands over that of a unit before it. A header in a unit of its own is of its own picture alone: it names nothing once a unit comes that never lies between a picture header and its picture's first slice, an access unit delimiter, operating point information, decoding capability information, a parameter set, a suffix adaptation parameter set or the end of a sequence or a bitstream (sections 7.4.2.4.3 and 7.4.2.4.4), nor for a slice of another layer (section 7.4.2.2; the review of plan revision 267). A first slice after a sequence parameter set with neither has no picture that the reader could follow: the stream is malformed, with the error `h266.picture_header_missing`. A picture header's own unit is judged at its end as a parameter set is: bytes that no NAL unit holds, and zero bytes after its trailing bits, which slice data alone may have (section 7.3.2.15), make it malformed (the review of plan revision 268).
- **The links** resolve as section 11.6 says: each to the last set of its identifier ahead of the slice; none past a set of that identifier that was read and not kept; and where every candidate was read, a link of the two that no set answers damages the stream, which gives no field, with the error `h266.activation_damaged`. A video parameter set that the primary set names, `sps_video_parameter_set_id` above 0, and that no set read has warns, `h266.video_parameter_set_missing`. While no activation names the primary set, a field comes from the sequence parameter sets where every candidate gives the same value, as in section 11.5.
- **Which values are withheld.** A `general_profile_idc` that Annex A does not specify gives no profile, with `h266.profile`; a `general_level_idc` that Table A.2 does not list gives no level, with `h266.level`; the High tier below level 4.0, and the Main tier at level 15.5, give no tier, with `h266.tier` (section A.4.1). A size of 0 or no multiple of 8 gives no size, with `h266.picture_size`: section 7.4.3.4 asks for a multiple of the smallest coding block where that is larger, which the reader does not check. A window that leaves no sample, `h266.conformance_window`, a bit depth beyond 16, `h266.bit_depth`, a reserved aspect ratio, `h266.aspect_ratio`, matrix coefficients that ITU-T H.274 forbids beside the chroma format or the primaries, `h266.matrix_coefficients`, and a tick, a time scale or a duration beyond its range, `h266.timing`, give none each. Three findings withhold nothing: the reserved size of the coding tree units, `h266.coding_tree_unit_size`, bits of `sps_extension_7bits`, `h266.reserved_extension_bits`, and a video parameter set of identifier 0, `h266.video_parameter_set_identifier`.
- **The sizes** are those of the sequence parameter set, the largest that its pictures take. They are the coded and the visible size where every picture of the sequence has them: a set that allows another size within the sequence, `sps_res_change_in_clvs_allowed_flag`, or whose pictures are fields gives neither.
- **A set without its own profile,** whose `sps_ptl_dpb_hrd_params_present_flag` is 0, which only a stream of several layers has, gives no profile, tier, level or frame rate, without a warning; the details show the flag (the maintainer's choice, over deriving the output layer sets of the video parameter set).
- **The order of the units** gives no warning, nor does a `TemporalId` that contradicts another, unlike H.265's (the maintainer's choice): the reader checks what changes the result, the units' own headers, the ends of a sequence and of a bitstream, a slice without its picture header, missing sets and damaged syntax.
- **The end of a bitstream,** the slices that a byte stream passes over, a byte stream that began within a unit or a picture, and the two messages follow the rules of section 11.6, with the codes of `h266`. The messages come from prefix SEI NAL units; those of ITU-T H.274 have H.265's syntax and ranges. The usability information lies within the payload whose size the set states: more than 1,024 bytes (section 7.4.3.4), fields that pass its end, from the first that shows it on, whether or not the set is whole, or bytes after the fields that do not end with a bit of 1 in their last byte make the set malformed.

### 11.8 Subtitles

The five subtitle headers of plan Phase 4, task 10, give few normalized fields: WebVTT its encoding, UTF-8, and VobSub, PGS and DVB subtitles their canvas. Each accessor uses the name in [the JSON guide](../guide/json-output.md#814-3gpp-timed-text-webvtt-vobsub-pgs-and-dvb-subtitles) and returns an optional value, or a slice for a list. The maintainer made two choices for them on 2026-12-24 (plan Phase 4, task 10).

- **To the composition.** PGS is read to its first presentation composition segment, and DVB subtitles to their first page composition segment, which give every field; no window, region, palette or picture is read. `PgsDetails::frame_rate_code()` is the stored byte of `Frame Rate`, to which the approved description gives no meaning; no frame rate is reported from it. The segments before the first, those of a display set that a stream was joined in, are passed over by their lengths. A DVB display definition segment comes first in its display set (ETSI EN 300 743 section 4.8), so a page composition without one means the default display, 720 × 576, with the provenance `Declared`, since the specification states it for an absent segment (section 5.1.3). A display definition whose packet ends before the page stands for the next packet, and an end of display set segment ends what it stood for. A segment that runs past the end of the stream is malformed and leaves the fields before it as they were. Where the container names the service's pages, the segments of others are passed over.
- **WebVTT's blocks.** `WebVttDetails` keeps the text after the signature, each style block as text and each region with its settings as fields. The comments are left out, and so is any block that a WebVTT parser ignores. The blocks are told apart as the parsing algorithm does (WebVTT section 6.1): the lines right after the signature line belong to none, a block ends at an empty line or before a line that begins a cue, and the first cue ends the header.
- **The header texts** state no length of their own, so a WebVTT header and a VobSub index are read once they are held to their end, and one that is cut, by the input or by a limit, gives nothing but a fault that its bytes show. The boxes of a 3GPP timed text sample description, its font table among them, run to the entry's end and are read the same way, and a cut leaves the fields before them.
- **What is malformed.** A segment past the end of its packet, or too short for its fields; a PGS segment of a type that the description does not list, or a composition whose size its objects, 8 bytes each and 16 where cropped, cannot fill; a DVB segment without its `sync_byte`; a WebVTT text without its signature or that is not UTF-8; a VobSub index without any named line; and a timed text box, font or table that runs past what holds it. A malformed header gives no normalized field, and keeps what was read before the fault.
- **Warnings.** `pgs.video_size`, `pgs.composition_state` and `pgs.palette_update_flag`; `dvb_subtitle.display_size`, for a display above 4096 pixels or lines, which gives no canvas, `dvb_subtitle.display_window` and `dvb_subtitle.page_state`; `webvtt.region_setting`; `vobsub.size`, `vobsub.palette` and `vobsub.line`; and `three_gpp_timed_text.justification`, `three_gpp_timed_text.style_range`, `three_gpp_timed_text.font_table` and `three_gpp_timed_text.default_font`.
- **An index without a grammar.** The approved description of VobSub gives an example and no grammar, so the frame size and the palette alone are fields, read as the example writes them, and every other line is a `VobSubSetting`, its name and its value as text.

## 12. Serialization

With the `serde` feature, every model type implements `Serialize` and `Deserialize`, except the seven that section 3.3 lists, which what holds them writes or, for `TimecodeLabel`, a value that has a form computes, and the form is part of the public API (plan section 8.8). Task 5 writes its full contract in `docs/guide/json-output.md`. What this specification fixes:

- **Root records.** `Document`, `MediaReport`, `Detection` and `ErrorRecord` carry `schema_version`, a `SchemaVersion` with `major()` and `minor()`, serialized as `"1.0"`: two canonical decimal numbers of 32 bits, ASCII digits with no sign and no leading zero, so `"+1.+0"`, `"01.0"` and `"1.00"` are no version and give the version error, as the thirteenth review asked. `SchemaVersion::CURRENT` is the version this release writes. Reading a root record checks the version before anything else is decoded, wherever the member appears, also through plain Serde on a bare `MediaReport`. Only the members written before the version are held until then, as the maintainer chose at task 5 (plan section 8.8), and they are then decoded in the order written, as if the version had come first. An entry, a detection and an error record also hold each member that they do not read until their outcome, or the error record's kind, is known, and then keep it for an outcome of a newer version and pass it by as it comes for one that this version knows, as the maintainer chose at the eighteenth review, where Serde's `flatten` held every such member to the record's end. Writers put the outcome before any member that a newer version adds, so a reader holds nothing for a record of a known outcome. The version error therefore comes before any other failure that the form defines, such as a generator that does not decode, in each of the four root records. What the format's reader cannot represent fails in the reader first when it stands before the version, such as a number beyond serde_json's range; one after a version that fails is never reached, since the read stops at the version error, as the eighteenth review asked to qualify; and a repeated name can be refused only when the record is read from the text, since a parsed value keeps one member a name (`json-output.md` section 2). Each of the four has `schema_version() -> SchemaVersion`, as the twelfth review asked, so a caller who holds a bare `MediaReport`, `Detection` or `ErrorRecord` learns its version without writing it again: the version that the record was read with, or `SchemaVersion::CURRENT` for a record that this version built. A document gives each record that it holds its own version (below), so a record reached through a document gives the document's. The partial report of an error record has the record's version. A record that this version built is written with `SchemaVersion::CURRENT`, and a root record that was read and is written again on its own writes the version that it was read with, while a document gives each record it holds its own (below). Every other type is nested only, carries no version and has no guarantee across major versions when read alone.
- **A bare error record** holds its partial report at its own version, as a document holds its records at the document's: reading a bare `ErrorRecord` checks the partial report against the record's version, before the partial report's body is decoded. A record of version 1.0 whose partial report is of version 1.1 or 2.0 is the version error, read on its own or in a document.
- **Shape.** A struct is a map, never an array of its values, which Serde's derive would also read; a record written as an array fails as malformed input, at the root and below it, as the thirteenth review asked. A field that is absent is omitted, and only an absent member reads as `None`. A member that is not optional is required on input, a list and a plain flag of version 1.0 included (`json-output.md` section 5.2): the nineteenth review read a limit record without its first reasons and its counts, which came back with `[]` and `"0"`. A value with a provenance has it exactly when the value is present, and reading refuses one without the other, as the same review asked of a frame rate (section 6.1). A unit-like enum value is a `snake_case` string. A catch-all reads any unknown string and writes it back unchanged. A typed detail is a map with `kind`. A map names each member once, and a member named twice fails as malformed input, as RFC 7493 section 2.3 requires of I-JSON.
- **No null.** As the maintainer chose at the seventh review, the form never writes null, and a member that holds null fails as malformed input wherever it stands: an optional member, a member of an enum that carries data, either member of a twin, a path's flag or raw form, and a member that a catch-all keeps. A member is present when its name is, so null never stands for an absent value. In an array, null is no element of any type.
- **Alone or nested.** Every type that implements `Deserialize` reads by the rules of this section at both of its entry points, alone and inside a root record (section 3.3): a bare `Rational` with a member that holds null, with a member named twice or written as `[1, 2]` fails as it would inside a report. Whether a read is alone or nested belongs to the deserializer that reads it, never to the thread, as the fourteenth review found: a read started inside another read's callback, such as that of a `Read` that supplies a document's bytes, is alone. The strict reader answers the request for the scope with an enum whose identifier is a private static, recognized by its address, which no input can give, as the nineteenth review asked; the static has interior mutability, so that no optimized build merges a constant of its bytes into it, which an immutable static would let a literal of another deserializer share (the CI run of plan revision 205, 2026-12-16): its answer had been a sequence of two, for which Serde's `SeqDeserializer` passed a sequence of the input. Every other value given in answer, a map, a sequence, a string, a number or a Boolean, is read alone, and an enum given so is a value that JSON does not carry, as a tagged value is. A type is read by the same code at whatever level it stands, wrapped in the strict reader once: a root record inside another takes its map as the format holds it and wraps it itself, as one read alone does. So the compiler builds each type once for each source of values, and once more for the values held before a version (section 12, "Root records"), in this library's tests as in a program that reads the form; before plan revision 249 it built each type again at every level of nesting.
- **Only values that JSON carries.** As the maintainer chose at the fourteenth review, every value is one that JSON writes back as read. A non-finite number or a byte string, which another self-describing format such as CBOR can hold, fails as malformed input wherever it stands, in the members that a catch-all keeps too, since serde_json would write the one as null and the other as an array of numbers. As the fifteenth review found, so does a map with a member name that is not a string, such as an integer key of CBOR, also in a member that no type reads, and, as the sixteenth review found, a tagged value and an integer beyond 64 bits, which ciborium gives as an enum of one value and as an integer of 128 bits, also in a member that no type reads, where Serde's `IgnoredAny` took both. As the seventeenth review found, so do they where a type is known: ciborium drops a tag when a type asks for a value of its own, so a confidence of 60 in a tag read with the version first and in a `Candidate` read alone, while the held value failed. The reader therefore asks the format for every value with `deserialize_any`, as the neutral form does, and reads it as the type asked for, so a value held before the version and one read after it reach their type through the same calls. Since the eighteenth review it asks so for the outermost value too, a root record and every type read alone, an enum included, where a typed request let ciborium drop tag 42 around a whole `Detection`, in either order, and around a standalone `EntryOutcome` of `ok`; a root record in a tag is no object and fails at once. A JSON integer beyond 64 bits is an `f64` where no type is known, losing its last digits, and fails where a type requires an integer; the `f64` is the nearest one with `arbitrary_precision` or `float_roundtrip`, and serde_json's default parser can miss it by a unit in the last place, as the eighteenth review read `27666741684376230221` back as `2.7666741684376228e+19` there. A CBOR bignum fails wherever it stands. An integer within 64 bits is that integer, whatever width the reader gives it in, as the nineteenth review asked: Serde's `MapDeserializer` read the rational `1/2` with `u64` parts and refused it with `u128` parts, as an integer beyond 64 bits. Before the version of a root record read alone, the neutral form holds each of these as it holds a null, so the version error still comes first, and a map that it holds keeps a name that is not a string in its place, so a nested record held whole reads its own version before it reaches the name (`json-output.md` sections 2 and 4.5). A character, which a format of characters gives apart from a string, is the string of its one character, as a name as well as a value, as the review of the third slice's first part found a name that read before the version and failed after it. An enum is held before the version, as the maintainer chose at the second review of that part, since an enum is a value that JSON does not carry whatever its shape: its content is read as a newtype, as ciborium gives a tag. As the third review of that part asked, which read text that is not UTF-8 inside a tag before a version of 2.0 as the version error, a failure of that read stands, as the failure of any read does (`json-output.md` section 2). The fourth review read a missing colon in `{"name"}`, which Serde's `MapAccessDeserializer` gives as an enum, as the version error: the reader failed before it handed the content over, where the rule of the third review held a reader's refusal of the newtype shape. Serde gives no way to tell the two apart, so, as the maintainer chose at that review, every failure of the read is the reader's and comes first, a refusal included: a unit variant of Serde's `EnumAccessDeserializer`, which the second review had read before a version of 2.0 and held, now fails there with the reader's refusal, before the version error.
- **Numbers of arbitrary precision.** serde_json's `arbitrary_precision` feature, which Cargo turns on for every crate of a build once one asks for it, hands a number that is not an integer within 64 bits to a self-describing read as a map of one member, `$serde_json::private::Number`, holding the number's text. The Serde data model cannot tell that map from an object of the same shape in the input, so, as the maintainer chose at the sixteenth review, the neutral form holds it as written and the type that reads it decides, the same in every order and every build. A catch-all, a kept member and a member that no type reads, which know no type, take it as its number, as the maintainer chose at the fifteenth review: an integer within 64 bits as that integer, any other number as the nearest `f64`, correctly rounded, refused when it is not finite. So a value keeps its JSON type in either build; the fifteenth review saw `1.25` written back as that map, and the sixteenth saw `1e400` refused before the version and read after it in a member that no type reads. A typed member takes the map as the object it is, so a member that requires a number refuses it before the version as after it; the sixteenth review read it as a confidence of 60 before the version only. No object of a known type, a record, an enum that carries data or a map that a type reads, has a member of that name, as the maintainer chose at the seventeenth review, so one that has it is malformed input: the review read the held number `1.25` as an empty `Disposition`, whose members are all optional, with the version last, while serde_json refused the number with the version first. Every typed number of the form is an integer within 64 bits, which the feature hands over as itself. A value that the reader keeps before it knows the value's type stays as written, as the eighteenth review asked: the members of an enum that carries data before its kind, and a tree's node before its `parent` is taken out, are read into their types as members read from the input are, so the map is refused there too, where the review read it as a tag's integer of 60, a chapter's `parent` and a binary value's `size` in both builds; the members that a catch-all keeps take it as its number once they are its payload. The value of a member of that name in a map of no known type streams to its type while the reader notes whether it spells a number that is not finite, where the review saw it held whole. An object of that shape is therefore a number wherever no type is known and malformed input wherever one is, a restriction that `json-output.md` section 2 states, and a map of that name whose value is not the text of a JSON number, or that holds another member, stays a map. A build without the feature gives the double of serde_json's own parser, the nearest one only with serde_json's `float_roundtrip` feature: its default parser read `1.2234567890123456789` as `1.2234567890123456`, where the nearest double is `1.2234567890123458`. At the root of a root record, alone or nested, the map of a number is that number, as the maintainer chose at the nineteenth review, so the root is no object and fails before the version in every build, where `1.25` read as a document had failed as no object without the feature and as a root record without its version with it; a literal object of that one member and a number's text fails so in a build without the feature too, and a type read alone below no root keeps the rule of a known type. No member that the schema defines has the private name, and every name that it defines is ASCII; a payload that a catch-all keeps is the newer writer's, so it keeps its names as read, as an entry of a newer outcome kept `{"$serde_json::private::Number": "x", "café": 1}` for the nineteenth review (`json-output.md` sections 2 and 5.1).
- **Enums that carry data.** An enum with a variant that carries a value, such as `TagValue`, `ObservedValue`, `ChromaFormat` and `TextEncoding`, is a map, like a typed detail. Its `kind` member holds the variant's `snake_case` name, and the value is the member named after the kind, as in `{"kind": "text", "text": "Title"}` or `{"kind": "count", "count": "1200"}`. A variant without a value is the map of its `kind` alone, as `ChromaFormat::Monochrome` is `{"kind": "monochrome"}`. A value with a twin keeps the twin's suffix, as in `{"kind": "integer", "integer_exact": "18446744073709551615"}`. A reader keeps the members that stand before the kind as written until it has the kind, so the order of the members never matters and the kind alone decides how the others are read; once it has the kind, it reads the members as they come, as the nineteenth review asked, where the whole map had been kept, so `{"kind": "integer", "integer": "oops", "extension": null}` failed on the later null, and without it the integer's error had no place in the input:
  - **A known kind with a value** reads its own members into their types and needs the one that it names. **A known kind without a value** reads no member and needs none. Either way, once a kind has taken its own members, no member that another known kind reads may remain, so `{"kind": "monochrome", "other": {…}}` fails. Any other member is ignored, as any unknown member is, and so is a member named after a kind without a value, since no kind reads it.
  - **A kind that a newer version wrote** reads into the catch-all, which keeps the kind's name and every other member, without reading it into a type, so a member that a known kind names may hold anything there. As the maintainer chose at the seventh review, the catch-all writes back the kind and those members, as a string enum's catch-all writes back its string. The version that knows the kind then reads its value again, from a document that an older version rebuilt and stamped with its own version as well. A typed detail of a kind that a newer version wrote is kept and written back the same way. A kept member is read through the reader's own nesting, so its depth is bounded where the reader's is, as serde_json's recursion limit bounds it.
  - **What "as written" keeps.** The catch-all writes `kind` first, then the other members in the order read, each with the value it was read as: its type and its value, not its spelling. An integer stays an integer, with its exact value within 64 bits, and a floating-point number stays one. A number's spelling and a string's escapes are the writer's own, so `1e0` comes back as `1.0`, an escaped solidus as `/`, and a `kind` written last comes back first. No reader of the form depends on a spelling or on where `kind` stands, so the version that knows the kind reads the same value again. Keeping the spelling would need a reader of one particular format, while the form is written through Serde's format-neutral traits.

  An enum that is a string in one release stays a string: a variant with a value never joins it, since an older reader expects a string.
- **Trees.** As the maintainer chose at the sixth review, a tree that the input shapes is one flat array: an edition's `chapters` and a tag set's `tags`. The array holds every node in depth-first order, each with its own members and with `parent`, the position of its parent in the same array; a top-level node has no `parent`, and no node has `children`. Reading builds the tree from the array and takes it only in depth-first order, the one order that writing gives, so a tree has one form. Each node's `parent` is the node before it or one of that node's ancestors, and a node without `parent` closes every subtree. Any other `parent` fails as malformed input, as the ninth review asked: a parent that does not come before its node, and a node that returns to a subtree that has closed, such as a root, a second root, and then a child of the first root. The order of the array gives the order of siblings. So the trees add no depth: the nesting depth of what the schema defines is fixed, whatever the depth of a tree, and every reader with a recursion limit, such as serde_json's default of 128 levels, reads it. As the eighteenth review asked to limit, that covers only what the schema defines: a value that a newer version wrote and an older reader keeps unread has the depth its writer gave it, so serde_json refused a document of 1.1 whose entry of a newer outcome held 130 nested arrays (`json-output.md` section 5.9). A later structure whose depth the input decides takes the same form. In Rust the trees keep `children()` (section 3.3). As the maintainer chose at the seventh review, a standalone `Chapter` or `Tag` is the same array for its subtree: the node itself first, without `parent`, and the nodes below it in depth-first order. Reading one needs exactly one node without `parent`, so an empty array or one with two top-level nodes fails as malformed input. A node reads its members from the input as they come and takes `parent` out where it stands, as the fourth review of the third slice's first part asked, which read `{"titles": false, "extension": null}` as a chapter and got the later null, and an invalid `titles` reported at the closing brace: a member fails where it stands, and a member that the node does not read passes by as it comes, unheld (`json-output.md` section 2).
- **Numbers.** Identifiers are strings at every coded width (R24): a value whose meaning is identity is a decimal string for an integer, lowercase hexadecimal for a binary one, and its own text for a textual one, such as a Matroska `ChapterStringUID` (section 6.8), wherever it appears. In the typed details this rule comes before the rule for narrower integers below. A 32-bit ISO `track_ID` that the observations of an inventory error keep is therefore `"4294967295"`, while its Rust accessor returns the `u32`. So is `SourceIdentifier`, which wraps a `u64` (section 6.15). An integer identifier is read in canonical decimal within its coded width, as the twins are below, wherever the member's type fixes both, so `"+1"` and `"01"` name no source and a `track_ID` of `"4294967296"` fails, as the thirteenth review asked. Where only the format decides whether an `Identifier` is an integer, a binary value or text, as for a stream's unique identifier, it is read as written. Quantities are numbers within 2^53 − 1. A `Rational` is a map of `numerator` and `denominator`, and so is `Seconds`. Each reads back only in the form that `Rational::new` gives: a denominator of at least 1, both parts within 2^53 − 1 in magnitude, and reduced. A zero denominator, a part beyond the range or a fraction that is not reduced fails as malformed input. A `Size` is a map of `width` and `height`, each a number within 2^53 − 1, as `Size::new` requires, and a size beyond it fails as malformed input. Every other number stays exact by one of three rules, as RFC 7493 section 2.2 recommends for values beyond that range:
  - *Twins.* The quantities that a record cannot omit are numbers when they fit. Beyond that, the number is omitted and an `_exact` twin carries the decimal string. This covers the offsets in diagnostics, errors and source offsets (section 6.3), the usage counters and the bytes read in the source table (plan section 8.8), and a detection's `bytes_needed`, as the maintainer chose at the fourteenth review. It also covers the size of a binary tag value, which `BinaryValue::size()` gives even when the data was not kept, so a binary value holds `size`, or beyond the range `size_exact`, as in `{"kind": "binary", "binary": {"size_exact": "9007199254740993"}}`. Its `data`, when it was kept, is lowercase hexadecimal of exactly that many bytes, and data of another length fails, as the thirteenth review asked. A tag's integer value is data, not a measured quantity, so it gets the same twin when it lies beyond the range, and its twin reads back only from −2^63 to 2^64 − 1, since `IntegerValue` holds no other value (section 3.3). Reading takes the value from exactly one of the two, each in its own range: a number within 2^53 − 1 in magnitude, or a twin beyond it in canonical decimal, which is digits with a minus sign for a negative value and no leading zero or plus sign. A number beyond the range, a twin within it or not canonical, and both members at once fail as malformed input; neither leaves an optional quantity absent.
  - *Wide fields are strings.* In the typed details, every integer whose type is 64 bits wide (`u64`, `i64`) is always a decimal string, so its JSON type never depends on its value. Matroska's `DateUTC` in nanoseconds is an example, and so is an observed count. Narrower integers that are not identifiers are numbers. The fixed-size record's four omitted counts, `omitted_diagnostics`, `omitted_declarations`, `omitted_reasons` and `omitted_references`, are decimal strings too, in canonical decimal, so a count above 2^53 − 1, such as `"9007199254740993"`, keeps its value in a reader that holds numbers as binary64. The maintainer chose this for the wide fields on 2026-11-22. It covers the third count since the seventh review, and the fourth from its start at the eighth.
  - *Bit patterns are hexadecimal.* A `FloatingPointValue` is a map of its `width` and its `bits` in lowercase hexadecimal: 8 digits for single precision and 16 for double, as in `"3ff0000000000000"` for 1.0.
- **Paths.** A `PortablePath` is written as its display string under the member's own name, so an entry's input reads `"input": "movie.mkv"`, as plan section 8.9 shows. A lossy path adds two members beside it, named after it, as the twins of large quantities are: `<name>_lossy` with `true`, and `<name>_raw`, a map of `encoding` (`unix_bytes` or `windows_wide`) and `data` (plan section 8.8). A path that is not lossy has neither, so an entry has `input`, `input_lossy` and `input_raw`, and a source-table entry `path`, `path_lossy` and `path_raw`. The flag is written only as `true`. A lossy path of a platform without an exact form of a path has the flag alone (section 6.15), as the maintainer chose at the review of the skeleton's first slice. Reading takes the raw form only with the flag: a raw form without the flag fails as malformed input does, and so does a flag of `false`. A flag without a raw form reads only beside a display string that holds U+FFFD, which every lossy decoding puts in place of what is not valid, and its `to_native()` gives `None`; it reads on every platform, whichever platform wrote it, as the second review of the skeleton's first slice confirmed against the spike's reader, which had refused it. For a known encoding, on every platform, the three members must describe one path (section 6.15):
  - the data is whole units of lowercase hexadecimal digits, two a byte or four a unit, so `"gg"`, an odd number of digits for `unix_bytes`, or a sign fails;
  - the data is not valid Unicode, since a path that is valid Unicode is never lossy, so the bytes `6f74686572`, which spell `other`, fail;
  - the display string is the data decoded with U+FFFD in place of what is not valid, so `input.bin` beside the bytes `ff2e62696e` fails, and `�.bin` reads.

  The data of an encoding that a newer version wrote is kept as written, unchecked.
- **Unknown members** are ignored on input. No type denies unknown fields. The catch-alls of an enum that carries data and of a typed detail keep theirs (above), and so do an entry of a newer outcome (below), a `Detection` of a newer outcome (section 8) and an `ErrorRecord` of a newer kind (section 10.2), as the maintainer chose at the fifteenth review.
- **`Document`** is what the CLI writes and what a library user can write too. A document holds either results or a usage error, never both (plan section 8.9). Its two constructors keep it so, and it has no method that adds an entry later:
  - `Document::from_results(generator: Generator, results: Vec<DocumentEntry>)`. With no entries it is the document of `--json --version`.
  - `Document::from_usage_error(generator, error: UsageError)`, whose `results` array is empty.

  `Generator::new(name, version)` and `UsageError::new(message)` build the parts. A `UsageError` is an object with `message() -> &str`, as plan section 8.9 writes it, so that it can gain members later.
- **Entries.** An entry is built by one of three constructors. They are not named `report`, `detection` and `error`, because those are the names of the getters below. `PortablePath::from_path(path: &Path)` gives the input.
  - `DocumentEntry::from_report(input: PortablePath, report: MediaReport) -> Result<DocumentEntry, DeriveOutcomeError>`;
  - `DocumentEntry::from_detection(input, detection: Detection) -> Result<DocumentEntry, DeriveOutcomeError>`;
  - `DocumentEntry::from_error(input, record: ErrorRecord) -> DocumentEntry`.

  The entry's `outcome` follows from what it holds, by the table of plan section 8.9:
  - a report gives `ok` when it is complete and `partial` otherwise;
  - a detection gives `ok` when the format was identified, `partial` for a family only, an ambiguous result or a hint only, and `error` for insufficient data or an unknown format;
  - an error record gives `error`. A source that fails during detection is such a record.
- **The index is the position.** As the maintainer chose at the sixth review, an entry has no index of its own. A document writes each entry's position in `results`, from 0, as its `index`, in `from_results` and in the writer below, and reading fails on an entry whose `index` is not its position, so no two entries share one. The CLI writes an entry for each input in the order of the command line, so the position is the input's place there (plan section 8.8). The writer stops with an error before a position beyond 2^53 − 1, the limit of every number of the form: beyond it, JSON implementations need not agree on an integer's value, since a double holds 2^53 but cannot tell 2^53 + 1 from it (RFC 8259 section 6; RFC 7493 section 2.2), as the second review of the third slice's second part asked to state. It counts the positions in a `u64` on every platform, never in the `usize` that `Iterator::enumerate` gives, which a 32-bit target overflows at 2^32 entries, long before that limit: a writer holds one entry at a time, so a scan can pass 2^32 entries on any platform. A reader holds as many entries as its memory allows.
- **An outcome that cannot be derived.** A record read from a newer version can hold a value that this version does not know: a completeness status of a report, or a detection outcome. A newer table may decide the outcome differently, so a derived outcome could make a newer reader reject the document. An unfamiliar value suspends only the decision that depends on it. A report with a shortfall in a status that this version knows, or with a first reason in its record, is `partial` whatever its newer statuses say, since no newer status makes it complete. Only a report whose known statuses are all complete and whose record holds no first reason, beside a newer status, and a detection outcome of a newer version, leave the outcome open. As the maintainer chose on 2026-11-22, `from_report` and `from_detection` then return `DeriveOutcomeError` instead of guessing, which the guidelines checklist of task 6 renamed from `UnderivableOutcome` after the verb-object-error order of the standard library's error types, as the maintainer chose (C-WORD-ORDER). It keeps the entry's parts behind one pointer and implements `std::error::Error`. It gives them back, as `String::from_utf8` gives back its bytes (C-INTERMEDIATE): `input() -> &PortablePath`, `report() -> Option<&MediaReport>` and `detection() -> Option<&Detection>`, of which exactly one is `Some`, and `into_report() -> Option<MediaReport>` and `into_detection() -> Option<Detection>`, which give the record back without a copy. Its `with_outcome(outcome: EntryOutcome) -> Result<DocumentEntry, DeriveOutcomeError>` builds the entry with an outcome that the caller gives, such as the one that a document recorded for the same record. It takes only an outcome that this version knows, `ok`, `partial` or `error`, and that the record allows. It refuses `error` for a report, and it refuses every outcome of a newer version, since such an outcome can need members that only its version builds, as `skipped` would need its `skip_reason`. Either refusal gives the refusal back unchanged, so every entry that it builds reads back. To pass on an entry of a newer outcome, a caller keeps the `DocumentEntry` that was read, which keeps those members (below). A report or detection that this version's own probe made always gives its outcome.
- **Reading a document.** `Document` has `schema_version() -> SchemaVersion`, `generator() -> &Generator` with `name()` and `version()`, `usage_error() -> Option<&UsageError>` and `results() -> &[DocumentEntry]`, in which an entry's position is its index. A `DocumentEntry` has `input() -> &PortablePath`. It also has `outcome() -> &EntryOutcome` (`Ok`, `Partial`, `Error` and the catch-all of rule 5), and `report()`, `detection()` and `error()`, of which exactly one is `Some` for an outcome this version knows. Section 15.6 reads a document back. Reading checks four rules, and input that breaks one fails as malformed input does:
  - A document with a usage error has an empty `results` array.
  - Each entry's `index` is its position.
  - An entry of a known outcome holds exactly one of the three records.
  - That record allows the outcome, by the table above. An error record labeled `ok` fails, and so does an incomplete report labeled `ok` or a detection of a family only labeled `error`. Where an unfamiliar value leaves the outcome open, the outcomes it could still take are allowed and the rest still fail: a report beside a newer status allows `ok` and `partial` while no status that this version knows records a shortfall and the record holds no first reason, and `partial` alone otherwise, as the thirteenth review asked to state; it never allows `error`, which a report never warrants, and a detection outcome of a newer version allows any outcome. A detection gives `error` for insufficient data or an unknown format, by the table above, so the prohibition holds for a `MediaReport` only. An outcome from a newer version is kept, whatever its entry holds.

  As the maintainer chose for the second part of the third slice of Phase 2, reading checks the last three rules of an entry as soon as it has read the entry, so the read stops at the first entry that breaks one, before the next is decoded, and the error has the place where the read stopped, just after that entry, such as serde_json's line and column. An entry that stands before the document's version is held with the other members before it and checked once the version has been read, so its error has the place where the read stopped after the version instead, as the review of the second part found: serde_json gives the place once it has looked for the end of the document, past the white space after the version's value and past a closing brace that ends the document there. The first rule is checked once the document has been read, since `usage_error` and `results` can stand in either order (`json-output.md` sections 2 and 3).
- **An entry of a newer outcome.** An outcome that a newer version wrote can need a member that only that version knows, as an outcome `skipped` would need its `skip_reason`, and an entry is a map like an enum that carries data, whose `outcome` decides the other members. Such an entry is therefore kept like the catch-all of such an enum. It keeps every member that this version does not read, as written in the sense above, and writes them back after its own members, in the order read. It does so also in a document that `from_results` or the writer rebuilt and stamped with its own version, so the version that wrote the outcome reads the entry again. What the entry does read is still checked: its input, and each record it holds against the document's version. A kept member that holds null fails. An entry of a known outcome ignores an unknown member and does not write it back, as any known struct does (section 14). A kept member is data to this version and comes back as it was read, so its contents keep the version that wrote them. As the maintainer chose at the ninth review, a minor version therefore never puts a root record in such a member (section 14).
- **Nested root records.** A report, detection result or error record inside a document carries the document's version as its own `schema_version` (plan section 8.8), and so does the partial report inside an error record, through `ErrorRecord::partial_report()`. A document gives each record it holds its own version, whatever version the record was read with: `from_results` and the writer below set it on every entry, down to the partial report. So a document rebuilt from the entries of a document of version 1.1 is a document of version 1.0 throughout. That holds because a root record stands only in a member that every version reads: an entry's `report`, `detection` and `error`, and an error record's `partial_report`. A later minor version that adds an outcome puts any record it carries in one of these members, never in a member of its own, which an older reader would keep unread and write back with the version that wrote it (section 14). A new kind of a typed detail or of an enum that carries data carries no root record at all, since an older reader keeps its whole payload unread, as the thirteenth review found. Reading checks every nested record of every entry against the document's version, the partial report of an error record included, and each record of an entry of a newer outcome that holds several. A nested record of another version is the version error. As the thirteenth review asked, a nested record compares its version with that of the record that holds it as soon as it has read it, before it decodes anything after it, so the version error comes first whatever the order of the members of either record; the record that holds it reads its members strictly in the order written, so a null or a repeated name before the nested version is malformed input.
- **Writing as it goes.** `Document::serialize_results(generator: &Generator, entries: impl IntoIterator<Item = DocumentEntry>, serializer: impl Serializer)` writes a document of results to any Serde serializer, one entry at a time, as the maintainer chose on 2026-11-22. It answers the question that G2.3 had left open:
  - it writes what `Document::from_results` with the same entries writes, also for no entries;
  - each entry is written with the document's version and its position as its index, counted in a `u64`, and released before the next one is taken;
  - the first error of the serializer ends the document, and no further entry is taken, so a caller who probes in the sequence stops probing. The entries are turned into their iterator only once the results have opened, so a source whose `into_iter` opens a first input or prepares a first probe does nothing for an output that fails before them, as the review of the second part asked;
  - the results are a sequence of unknown length, so a serializer that needs the length of a sequence up front cannot write them (Serde, `Serializer::serialize_seq`). A serializer that holds such a sequence in memory, as rmp-serde does, writes the document only once it ends, and one that writes a struct as an array writes no form at all (`json-output.md` section 2);
  - it writes nothing after the document's closing. A caller who ends the document with a line break, or whose output is buffered, writes the break and flushes through the same output, and returns a failure of either as it returns a failure of the writer. An output that fails at its last byte therefore fails as one that fails inside an entry does (section 15.6).

  The CLI writes its document with it, so a scan of any length holds one report at a time and has the framing of every other document (plan section 8.9). `from_results` stays for callers who hold their entries.

The stub of section 15 writes this form for every member that its document carries: the version as `"1.0"`, an input as its display string with its flag and raw form for a lossy path, outcomes and error kinds as `snake_case` strings with their catch-alls, a version on each nested record, the stable I/O error kind, identifiers as strings, and no member for an absent value. Its tests read the entry form of plan section 8.9 back, including a lossy input and a 32-bit identifier kept in an error's observations. They check the three rules and every nested version, the partial report of an error record included, in a document that is read and in one rebuilt from version 1.1 by either writer. A raw path of a known encoding whose data is not whole units of lowercase hexadecimal digits fails, while a foreign path and an encoding of a newer version are kept. They also check that the writer writes what `from_results` writes, for no entries and for mixed ones, and that an output failure leaves the next entry untaken. Since the sixth review the stub also writes and checks:

- each entry's position as its index, and the refusal of an index that skips or repeats a position;
- the outcomes that a report allows beside a status of a newer version, and `with_outcome`, which refuses `error` for a report;
- a path whose three members describe one path, on Unix and on Windows data alike;
- the flat form of chapters and tags, read back with serde_json's default recursion limit for a chain of 200,000 tags, which a recursive drop would not survive;
- the map form of `TagValue`, a kind of a newer version, and the twin `integer_exact`;
- the twin `bytes_read_exact` of a source entry, read only in its own range;
- `Rational`, read back only in the form that `Rational::new` gives;
- the version of a bare report and of a bare error record's partial report.

Since the seventh review it also writes and checks:

- the members of `TagValue`, kept as written until the kind is known, so that a kind of a newer version is read whatever its members hold and written back unchanged, in their order, while a known kind refuses a member of another known kind, null included, and a member named twice;
- `omitted_reasons` as a decimal string, read back above 2^53 − 1;
- the positions of the writer in a `u64`, past 2^32 entries and up to 2^53 − 1, through a first position set near each boundary in a unit test;
- the flat form of a standalone `Chapter` and `Tag`, with exactly one root;
- `Size::new`, and a size read back only within 2^53 − 1;
- one test of completeness for `is_complete()`, `Display` and an entry's outcome, with a part that fell short while `reasons()` is empty.

Since the eighth review it also writes and checks:

- the headers status, which `is_complete()`, `Display` and an entry's outcome read, and which reading a report checks against the header states of its streams, beside a state of a newer version too;
- the twin `size_exact` of a binary tag value, on both sides of 2^53 − 1;
- an entry of a newer outcome, whose members that this version does not read come back, in their order, from the document read and from one rebuilt, while an entry of a known outcome drops them;
- `ChromaFormat`, whose variants without a value are their kind alone, beside `Other` with its value;
- the scope of "as written": `kind` first, and a member's value, not its spelling;
- `omitted_references` as a decimal string;
- probes that never ask a source for zero bytes, blocking and async.

Since the ninth review it also writes and checks:

- the catch-alls bound to their enums: doc tests that fail to compile when a payload of `StreamKind`, `ChromaFormat` or `FormatDetails` is moved into `Limit`, `TagValue` or `CodecDetails`, and when an `UnrecognizedValue` is read on its own, beside a test that a payload put back into its own enum reads back;
- `with_outcome`, which refuses an outcome of a newer version and gives the refusal back unchanged, while the entry as read forwards that outcome with its members;
- a document rebuilt by this version, which gives its version to every record it reads and writes a kept member back as read;
- the flat form of chapters and tags, read only in depth-first order, so a node that returns to a closed subtree fails;
- `SourceIdentifier` at 64 bits, read only in canonical decimal.

Since task 5 the stub reads each of the four root records version first, wherever the version stands, as plan section 8.8 requires: it holds only the members written before the version, as the maintainer chose on 2026-11-23, and decodes every later member as it comes. It refuses null and a repeated name in every member, at any depth, and writes no null for an absent member. Its `tests/version_first.rs` shows each of these for the four root records, a bare error record with its partial report included. The rest of its model keeps Serde's default form for enums and typed details, since the stub builds no report; [`docs/guide/json-output.md`](../guide/json-output.md) fixes the complete form, which the skeleton of task 11 implements.

Since the thirteenth review it also writes and checks, in `tests/nested_versions.rs`, `tests/standalone.rs` and `tests/wire_values.rs`:

- a nested version compared with its holder's before the nested body is decoded, with the parent's `results` before and after the parent's version, and a bare error record's partial report the same way;
- a record read alone and the same record inside a document, refused alike for a null, a repeated name and an array of its values, a node of a flat tree and a tag value's binary member included;
- a schema version in canonical decimal of 32 bits, a `track_ID` and a source identifier in canonical decimal at their widths, binary data in hexadecimal of its size, a tag integer within 64 bits, and the spelling of raw codes;
- the record's first-stopped pairs as records, with two limits that stopped the same part read and a repeated limit or part refused;
- a bare report written again with the version it was read with, and the reader's own error for `1e400` before the version error.

Since the fourteenth review it keeps the scope of a read in its strict deserializer: a record asks the deserializer it is given with a newtype request of a reserved name, which only the strict deserializer answers, with the holder's version and itself, so an independent read on the same thread has a scope of its own. It also writes and checks, in `tests/detections.rs`, `tests/consistency.rs` and the earlier files:

- a read inside a reader's callback, of a document of version 1.1 and of a rational written as an array, while the outer document waits for its bytes;
- the members of each detection outcome, an `ok` entry whose identified detection lacks its format refused, and `bytes_needed` with its twin;
- a known header state that is not final beside a headers status of a newer version, which needs the first reason of the headers and gives `partial`;
- the record's declared order, a first reason without a detail, a stopped part with its first reason, and a limit reason whose limit is exhausted;
- a stream's index as its position, a report's size and a tag set's target level within 2^53 − 1, and the usage counters and a diagnostic's offset with their twins;
- an error record with its usage and record, which holds a partial report or observations, never both, and whose record is its partial report's;
- a version that is not a string, a `CodecID` of printable ASCII and U+FFFD only, `WaveSubformat`, and a catch-all that refuses a non-finite number and a byte string.

Since the fifteenth review it also writes and checks, in `tests/payloads.rs`, `tests/neutral_values.rs`, `tests/own_checks.rs` and `tests/detections.rs`:

- a detection of a newer outcome and an error record of a newer kind that write back the members they do not read, alone and in a rebuilt document, beside records of known outcomes and kinds that drop them;
- the private map of serde_json's `arbitrary_precision` feature, read as its number before the version and in a kept member, `1e400` in it refused as not finite, and a map of that name that holds no number kept as a map;
- a map with integer names, given by a self-describing reader of the tests' own, held before the version of a root record read alone and refused after the version and before a nested record's version;
- a standalone candidate, reason and completeness checked as inside a detection and a report;
- the omitted count against the kept reasons, a partial report beside each known kind, and an error's own limit reason against its record;
- candidates that name a format twice, the reason of insufficient data, and a detection's usage, written and required.

Since the sixteenth review it also checks, in `tests/private_numbers.rs`, `tests/neutral_values.rs` and `tests/record_rules.rs`:

- the private map as an object where a type is known and as its number where none is, `1e400` in a member that no type reads refused in either order, and the nearest double of `1.2234567890123456789`;
- a tagged value and an integer beyond 64 bits, given by the tests' own reader as ciborium gives them, held before a version of 2.0 and refused after a version of 1.0, and a nested record's version read before a later integer key whatever the order of its parent's members;
- the members of a source failure for `SourceFailed` only, the omitted count for each first reason that the kept reasons lack or change, a reason omitted beside no first reason, incomplete attachments without their first reason, and a first kept reason of another feature.

Since the seventeenth review it also checks, in the same files and `tests/version_first.rs`:

- the private map's name refused in a `Disposition` in either order and read alone, as one member and beside another, and `1e400` before a nested record's version refused in either order of its parent's members;
- a JSON integer beyond 64 bits written back as the nearest double where no type is known, and refused as an entry's index;
- a tag around a confidence refused in either order and in a `Candidate` read alone, and around a whole `Candidate`, through the tests' own reader, which now drops a tag on a typed request as ciborium does; a tagged value and 2^64 before a nested record's version refused in either order of its parent's members; and 2^64 in an entry of a newer outcome refused with the form's own message;
- a `LimitRecord` that counts an omitted reason without a first reason, refused alone and in an `ErrorRecord` without a partial report;
- an enum written as an object with a second member, refused in either order.

Since the second review of the skeleton's first slice it also checks, in `tests/document.rs`, `tests/archive.rs` and `tests/record_rules.rs`:

- a lossy input with its flag alone, which reads beside a display string that holds U+FFFD and gives no native path, and is refused beside one without it, while a raw form without the flag is still refused;
- an operating system's error code as a string, read in canonical decimal of 64 bits, signed or unsigned, and refused as a number, with a sign or leading zero too many, or beyond that range.

Since the third review of the skeleton's first slice it also checks, in `tests/archive.rs` and `tests/record_rules.rs`:

- a lossy path beside a raw form of an encoding that a newer version wrote, which is refused beside a display string without U+FFFD and otherwise reads and writes its data back as written;
- the form of an operating system's error code in a record of a newer kind, which is refused as it is beside `source_failed`.

**The library.** The third slice of the skeleton, Phase 2, task 11, implements the form in the library itself, behind the `serde` feature. Its first part ports the stub's strict reader into the private module `form`: the scope of a read, the root records read version first through `Rooted`, the held and kept values, the twins and the decimal strings. Every model type gains the form of `json-output.md`, the report, the detection and the error record are read alone as root records, and `document::SchemaVersion` gives their version. The library's serialization tests, in `tests/serialization/`, take over every case of the stub's tests that needs no document, with the unit tests of the samples that only the crate's test constructors build. Its second part adds the document of this section to the module `document`: `Document` with its two constructors and the writer `Document::serialize_results`, `DocumentEntry` with its three constructors, `EntryOutcome`, `DeriveOutcomeError`, `Generator` and `UsageError`. The library's tests take over the stub's cases that need a document, in `tests/serialization/documents.rs`, `document_outcomes.rs`, `document_versions.rs`, `document_inputs.rs`, `document_writer.rs`, `document_formats.rs` and `newer_entries.rs`, and the document joins the root records of `version_first.rs`. The fifth review's entry `ok` of a report beside a limit that stopped no part is among them, beside the entry `partial` of one that a limit cut short. As the review of the second part asked, an entry holds each of its records behind a pointer, so it costs 152 bytes on a 64-bit target whatever it holds, where its three records held in place cost 2,096; a document gives each record its version where the record stands, without moving it or its partial report; and `tests/serialization/declared_lengths.rs` writes documents to a serializer of the tests' own, which notes the length that every struct, map and sequence declares up front, since JSON ignores it.

## 13. Companion lookup

Lookup ships in the release of its first consumer, `0.7.0` with VobSub (R18, plan section 7.7). `0.1.0` has none of these items. This design shows that the earlier surface leaves room for it: lookup adds a builder option, a module and source-table entries, and changes nothing that exists, the traits of `Prober` among it (below).

- **Options.** Each kind of entry point has an option of its own, as the maintainer chose on 2026-11-22. A resolver therefore never meets an entry point that cannot call it, and a mismatch cannot be configured:
  - `Prober::with_companion_lookup(CompanionLookup)` serves the blocking entry points. `CompanionLookup::off()` is the default. `CompanionLookup::built_in()` turns on the resolver with the trusted root, containment and the second check. `CompanionLookup::custom(resolver)` takes `Arc<dyn CompanionResolver>`.
  - `Prober::with_async_companion_lookup(AsyncCompanionLookup)` serves the async entry points of section 9. `AsyncCompanionLookup::off()` is the default, and `AsyncCompanionLookup::custom(resolver)` takes `Arc<dyn AsyncCompanionResolver>`.
  - **`Prober` keeps its traits.** A `dyn CompanionResolver` is neither `UnwindSafe` nor `RefUnwindSafe`, so an `Arc` of one held as it is would take both from `Prober` (section 3.3). `CompanionLookup` and `AsyncCompanionLookup` therefore hold it in a `std::panic::AssertUnwindSafe`, which gives both for whatever it wraps. It has no `Clone`, so each implements `Clone` by cloning the `Arc` inside. The two traits concern logical invariants, never memory safety, and the documentation of `custom` says what the wrapper leaves to the caller: a resolver that panicked inside `catch_unwind`, and that the caller goes on using, answers with whatever state the panic left it in.
  - An async probe reads only the async option. Without it, its companions are "not enabled", whatever the blocking option says, so a blocking resolver never blocks an async task. A built-in async resolver, such as one on Tokio's file type, can come later as a new constructor of `AsyncCompanionLookup`.
- **Lookup off.** No request is made, as the maintainer chose on 2026-11-22. So an expected companion gets no source identifier and no source-table entry, and the source table lists requested sources only (plan section 7.7). The companion is listed as an external reference of kind `ExpectedCompanion`, with its validated identifier and the name a request would carry where one can be built (section 6.12), and the companions status is "not enabled". A stream whose header lies in the companion has the state `NotAttempted` with the reason `CompanionsNotEnabled` (section 5.4). Every external reference of this section is listed within the retained-data limit; beyond it, the reference is counted in the record and not listed (section 6.12).
- **Request.** A `CompanionRequest` has:
  - `source_identifier()`, assigned before anything is opened;
  - `role() -> &CompanionRole`, such as `VobSubData`;
  - `identifier() -> &str`, the validated identifier, which tells the companion from every other one of its role under its root: the stem of a VobSub index, as `movie`, and for an object file of a DVD title set the numbers of the title set and of the file, as `01_2` for `VTS_01_2.VOB`. An answer is kept by role, identifier and root, so object files that shared the identifier `01` would have shared the first one's answer (plan section 7.7; the maintainer's choice at the review of plan revision 284, for G14.3);
  - `name() -> &str`, built from a fixed folder and extension;
  - `primary_path() -> Option<&Path>`, the path that the caller gave to the blocking or Tokio `probe_file`, absent for a reader, a stream, bytes or a source.

  A request never carries a path taken from the media. The primary path is the caller's own.
- **The stem of a VobSub index.** The data file of an index has the index's stem (plan section 7.7). As the maintainer chose on 2026-11-22, the stem comes from the final component of the probed path, or else from the file-name hint (section 4.3). Both are the caller's own names, and the hint is still never opened. The stem is the name without its final extension, so `Movie (2026).idx` has the stem `Movie (2026)`. It is validated like any identifier, by one rule that the maintainer chose at the eighth review. The rule is the same on every platform, so a probe makes the same request everywhere and never asks for a name that Windows cannot hold. A stem is valid when all of these hold:
  - it is valid Unicode: UTF-8 bytes for a Unix name, and valid UTF-16 for a Windows name;
  - it is not empty, and it is neither `.` nor `..`;
  - it holds no control character, U+0000 to U+001F or U+007F to U+009F;
  - it holds none of `/`, `\`, `<`, `>`, `:`, `"`, `|`, `?` and `*`, the characters that Windows reserves in a name (Microsoft, "Naming Files, Paths, and Namespaces");
  - it ends with neither a space nor a period, which Windows does not keep at the end of a name;
  - its part before the first period, without the spaces at its end and compared without regard to ASCII case, is none of the device names that Windows reserves with any extension: `CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9`, `LPT1` to `LPT9`, `COM¹`, `COM²`, `COM³`, `LPT¹`, `LPT²` and `LPT³`. Windows removes the extension at the first period and then the spaces before it when it recognizes a device name, so `NUL .backup` names the device `NUL`, as the tests of the Python tracker's discussion of DOS device names show (bugs.python.org, message 273344);
  - the name it gives, with the period and the extension of the data file, is at most 255 bytes of UTF-8.

  So `Movie (2026)` asks for `Movie (2026).sub`, and `Film – Teil 2` and `.hidden` are valid too. `Movie: Part 2`, `a/b` from a hint, `CON`, `con.backup`, `NUL .backup`, `aux  .idx`, `movie.` and `movie ` fail, on Unix as on Windows.
  - A probe with neither, such as `probe_bytes` without a hint, cannot build a name, so it makes no request. The resolver is not called, and the source table gets no entry.
  - A stem that fails validation cannot become an identifier, so it is treated the same way: no request, no source identifier and no entry. A Unix stem whose bytes are not UTF-8 is such a stem, and so is one that breaks any other part of the rule above. The reason is `CompanionNameUnavailable`, with a detail, within the retained-data limit, that says the stem failed validation. A request carries only a validated identifier, so `Declined` is never the outcome of a failed validation (plan section 7.7).
  - The companion is still listed as an external reference of kind `ExpectedCompanion`, without an identifier or a location (section 6.12).
  - With lookup on, the companions status is cut short with the reason `CompanionNameUnavailable`. With lookup off, it is "not enabled", as for any companion.
  - A caller who probes an index from memory and wants its data file gives the hint, as in `Prober::new().with_file_name_hint("movie.idx")`. A per-probe resolver then receives the request for `movie.sub`.
- **Context for a shared resolver.** One `Prober` can probe `A/movie.idx` and `B/movie.idx` at the same time. Both ask for the role `VobSubData` with the identifier `movie` and the name `movie.sub`. A resolver shared by both tells the two requests apart by their primary paths. A caller whose input has no path, or who needs other context, gives each probe a resolver of its own. `Prober` holds its resolver in an `Arc` and is cheap to clone, so `prober.clone().with_companion_lookup(CompanionLookup::custom(resolver))` serves one probe.
- **The built-in resolver needs a folder.** Its trusted root is the folder of the probed file, or a folder that the plan derives from it (plan section 7.7), so it serves `probe_file` only. An input without a path gives it no root. It then declines each request: the source table lists the request with the outcome `Declined`, the reason says that the input has no folder, and the companions status is cut short. A later constructor that takes an explicit root would be a compatible change.
- **Resolvers.** Both traits are `Send + Sync`, and each has one method.
  - `CompanionResolver::resolve(&self, request: &CompanionRequest) -> Resolution`.
  - `AsyncCompanionResolver::resolve<'request>(&'request self, request: &'request CompanionRequest) -> Pin<Box<dyn Future<Output = AsyncResolution> + Send + 'request>>`. Each request keeps its state in its own future, so one shared resolver serves concurrent probes. A poll method on a shared resolver would have nowhere to keep that state, and an `async fn` in a trait still cannot be called through `dyn` in stable Rust. The companion-request limit bounds the allocations: one per request.
- **Resolution.** A `Resolution` and an `AsyncResolution` each give one of five results, with the same constructors. They differ only in the source that `found` and `found_with_identity` take:
  - `found(source)` and `found_with_identity(source, identity: SourceIdentityToken)`, with `Box<dyn PositionalSource + Send>` for `Resolution` and `Pin<Box<dyn AsyncPositionalSource + Send>>` for `AsyncResolution`. A source found without a token is distinct from every other (below). Two constructors say at the call site whether the resolver knows the source's identity, where one with an `Option` would pass a bare `None`, as the guidelines checklist of task 6 found (C-CUSTOM-TYPE);
  - `not_found()`;
  - `declined(reason: impl Into<String>)`, a refusal without supplying an open source. The resolver gives its reason, which the source entry keeps as the detail of its `CompanionDeclined` reason within the retained-data limit (section 6.15). Beyond it, the entry keeps the outcome and the kind of the reason, without the text, and the record keeps the first reason of the companions (section 5.3);
  - `limit_reached(limit: ResolverLimit)`, naming the limit that does not allow the request. The report names it (plan section 7.7). `ResolverLimit` is an enum of exactly the limits that a resolver can answer with, `CompanionRequests`, `SourcesOpened` and `BytesRead`, so that no other can be passed, as the maintainer chose at the review of plan revision 284, for G14.3, over a `Limit` whose other values the library would have had to refuse at run time. It is `#[non_exhaustive]`, has no catch-all, since no record holds it, and `Limit` implements `From<ResolverLimit>`.
  - `failed(failure)`, with the `std::io::Error`.
- **Custom resolver accounting.** Each call costs one request. Only `found` and `found_with_identity` supply a source and cost one opening, charged on return before the probe checks identity. This applies to both resolver traits. The probe does not count operations inside a custom resolver. For example, a resolver that opens a candidate, rejects it and returns `declined` gives the outcome `Declined` and spends no opening. `DeclinedAfterOpen` is specific to the built-in resolver.
- **The identity of a source.** Two requests can lead to one underlying source, and plan section 7.7 then keeps the first and records the second as its alias (D20). A custom resolver says so with a `SourceIdentityToken`:
  - `SourceIdentityToken::new(bytes: impl Into<Vec<u8>>)` builds one from bytes of the resolver's choosing, such as an object store's key with its version, or a device and a file number. `as_bytes() -> &[u8]` returns them.
  - Two tokens are equal exactly when their bytes are, and that is the only rule: equal tokens name one source. The token derives `Clone`, `PartialEq`, `Eq` and `Hash`.
  - The library compares a found source's token with the tokens of the companions already open in the same probe, which all come from the probe's one resolver. On a match, the new source is closed again, its entry's `alias_of()` names the first source's identifier, and all further reading uses the first source.
  - The primary input has no token, since the caller gave it without one. As the maintainer chose at the eleventh review, a companion that a custom resolver finds is therefore never an alias of source 0. A resolver that returns another handle to the primary input's data gives a source of its own, which is opened, counted against `SourcesOpened` and read under the shared budget. The async option has only custom resolvers, so an async probe never finds an alias of source 0 either.
  - A source found without a token is distinct from every other.
  - The token is held for the rest of the probe and charged to working memory. A token that cannot be charged closes its source again, with the outcome `LimitReached` and the limit named.
  - It is never written to the report; `alias_of()` is what the source table keeps.

  The built-in resolver uses an identity of its own (plan section 7.7). Which fields decide that two sources are one depends on what the standard library gives, as the tenth review asked:

  - **With file numbers.** On Unix, `std::os::unix::fs::MetadataExt` gives an opened file's device and file number, `dev()` and `ino()`. Two sources are one exactly when both numbers are equal, and the path is not compared. So two hard links, whose resolved paths differ, are one source, and the second gets its alias entry.
  - **Without them.** On Windows, the volume serial number and the file index of `std::os::windows::fs::MetadataExt` are not stable (feature `windows_by_handle`). The resolver therefore compares the resolved real path alone, as `std::fs::canonicalize` gives it. Two names that resolve to one path, such as a link and its target, are one source. Two hard links are two sources there: each is opened and counted, and `SourcesOpened` still bounds them.

  One probe runs on one platform, so all of its identities have the same form.

  - **The primary input.** The built-in resolver serves `probe_file` only (above), and the library opened that file itself. So, as the maintainer chose at the eleventh review, it takes the primary file's identity in the same form as a companion's: the device and file numbers of the opened file where the standard library gives them, and otherwise the resolved real path of the path that the caller gave. A companion with that identity is an alias of source 0, such as a VobSub data file that is a hard link to its own index on Unix. Its entry's `alias_of()` names source 0, and all further reading of it uses the primary input. The identity is held and charged as a companion's is, which plan Phase 14 fixes for both.
- **Declines by the built-in resolver.** A refusal before opening has outcome `Declined`. A path that changed or disappeared after a successful open, or an opened object that is not a regular file, gives `DeclinedAfterOpen`. Close the handle before reading or comparing identities. Both cases cost one request, give `CompanionDeclined` and are cached by key. Only the second costs one opening. The next distinct key must pass the usual budget checks. An I/O failure follows R19 and keeps the charge for any successful open. The extra source outcome adds no constructor to a caller's resolver.
- **Results in the report.** Each request becomes a `SourceEntry` (section 6.15), with the reason of any outcome but `Opened` and `Failed`. Its outcome sets the companions status (section 5.3), whose reason names the entry by its source identifier. A request that returned no companion to read gives the companions its reason once and without a stream, however many streams have a header in it, while the headers' reasons name theirs (section 5.4; the review of plan revision 280, for G14.3). Companions without a request have no source identifier that would tell their reasons apart, so all that one cause kept from being read share one reason: lookup that is off, a name that could not be built, or a refusal by the same limit (section 5.3; the review of plan revision 281). It is counted once where it is omitted. The external references list each companion that it stands for, as far as the retained data holds them (section 6.12). Beyond that no number of companions can be told: `omitted_references()` counts the references of every kind that were not kept, and says of none why (the review of plan revision 283). A companion with a request has an identifier, so its reason is its own. A failure gives the error of kind `SourceFailed` (R19).
- **What a request needs, checked before it is made.** A request is a resolver call. The probe must have room for one opening before it calls either kind of resolver. A request also needs its `SourceEntry`, which holds the attempted identity: the identifier and the name, text that the report owns. So, as the ninth review asked, a key that no request answered before makes a request only when all three of these hold, checked in this order before a source identifier is assigned (plan section 7.7):
  1. the companion-request limit allows one more request;
  2. the sources-opened limit allows one more source, since the built-in resolver may open a file or a custom resolver may return a source. With `SourcesOpened` at 0, no resolver is called;
  3. the probe can store the source-table entry with its attempted identity, which it charges to the retained-data limit and then reserves, both before the call. Where the allocator refuses the reservation, the charge returns and the companion is refused by `WorkingMemory`, as every such reservation is (plan section 7.5; the review of plan revision 284, for G8.1, which found that reading would have refused this reason).

  A companion for which one of them fails is refused. With `CompanionRequests` at 0, the first companion already meets the first. A refused companion is not a request, so it is not counted in `usage().companion_requests()`, and it gets:
  - no source identifier, no `SourceEntry` and no resolver call;
  - an external reference of kind `ExpectedCompanion`, with its validated identifier and the name that the request would have carried (section 6.12);
  - the companions status cut short, with a `PartReason` of `Part::Companions` whose reason is `CompanionLimited`, naming the first limit that failed, `CompanionRequests`, `SourcesOpened`, `RetainedData` or `WorkingMemory`, and whose `source_identifier()` is absent;
  - in the record, `exhausted(&limit)` true for that limit, and `first_stopped(&limit)` naming `Part::Companions` unless an earlier part had already met it.

  **Several limits at once.** The checks run in the order above and stop at the first that fails, so a refused companion's reason is `CompanionLimited` naming that first limit, as the tenth review asked. With `CompanionRequests` and `RetainedData` both at 0, it names `CompanionRequests`. It names `RetainedData` only when the first two checks passed, and `WorkingMemory` only when the charge fitted too. This order decides between the limits of one companion, and nothing more. The probe decides about the request before it lists the reference. A retained data that is full then also stops the listing, and that loss is counted on its own:

  - The external reference is not listed. It is counted in `omitted_references()`, and the companions get a second reason, `LimitExhausted` naming `RetainedData`, as for any reference that the limit cannot hold (section 6.12).
  - Neither `PartReason` fits in `reasons()`, so both are counted in `omitted_reasons()`.
  - The record keeps the companions status and their first reason: `CompanionLimited` with the first limit that failed, unless an earlier companion already recorded the first reason (below). `exhausted(&limit)` is true for that limit and for `RetainedData`, and `first_stopped()` names the companions for each, unless an earlier part met it first.

  The name that the request would have carried is then not kept anywhere, since the record holds no text.

  **Several companions.** The record has one slot for the first reason of the companions, and it holds the first reason recorded against them in the probe, whichever companion gave it, as the eleventh review asked. A later companion never replaces it. When a resolver declined the first companion and a companion-request limit of 1 then refuses a second one, of another key:

  - the record's first reason of the companions stays `CompanionDeclined`, with the first companion's source identifier;
  - the second refusal is recorded on its own: a `PartReason` of `CompanionLimited` naming `CompanionRequests`, without a source identifier, in `reasons()` within the retained-data limit and counted in `omitted_reasons()` beyond it;
  - `exhausted(&Limit::CompanionRequests)` is true, and `first_stopped(&Limit::CompanionRequests)` names `Part::Companions` unless an earlier part met that limit first;
  - the companions status is cut short once, by both.

  The same holds for any two outcomes of two keys, a refusal before a request or an answer of the resolver: the slot keeps whichever reason came first.

  A refusal is no answer that is kept, since no request was made. Where a file names a refused companion again, the checks run again. Where `RetainedData` or `WorkingMemory` had refused it, another limit can refuse it now, and it can be requested, once the limit has room again (the review of plan revision 285, for G8.1). The refusal stands in the report all the same: its reason, without a source, is that of whatever needed the companion first, as a header that was not attempted, and the companions stay cut short, whatever came of the request. The external reference names the companion that the new entry requested (section 6.12).

  **A refusal for good ends lookup** (the review of plan revision 286, for G8.1). The counts of the requests made and of the sources opened never fall, and these two limits are checked before the others. Once `CompanionRequests` refuses a companion, the first check refuses every later one. Once `SourcesOpened` does, no request is made any more, so the count of the requests stays where the first check passes, and the second check refuses every later one. So one of the two at most refuses companions in a probe, and after it no other limit does and no request is made. A key that a request answered before still has its answer. Reading holds the reasons to it (section 5.3).

  **A refusal by another limit says that both had room,** since they were checked before it. So where `RetainedData` or `WorkingMemory` refused a companion and one of these two later refuses for good, a request came between: any request where it is `CompanionRequests`, and one whose source was opened where it is `SourcesOpened` (the review of plan revision 287, for G8.1). With either limit at 0, the first companion meets it, and no other limit ever refuses one.

  **The requests are answered in order** (the review of plan revision 292, for G8.1). A request is made once the one before it was answered, and the reason of an answer that gives no companion is recorded against the companions at once, before anything else is recorded of the companions after it. So the order of `reasons()` is that of the requests, which take their identifiers in order, and reading holds it to them (section 5.3). What lies in a companion that was opened can be read, and fall short, at any time after its request.

  A resolver that answers `limit_reached` is different: its request was made, so it has a source identifier and an entry with the outcome `LimitReached`, which its reason names.

  **Reading checks the limit.** As the maintainer chose at the seventh review of the third slice's first part, which read a `CompanionLimited` naming `Streams` without a source identifier, reading holds the reason to the limits that can stop a companion where it stands (section 5.5). One without a source identifier, a refusal before the request, names `CompanionRequests`, `SourcesOpened`, `RetainedData` or `WorkingMemory`, for a source-table entry that the allocator refused (the review of plan revision 284). One with a source identifier, like the reason of an entry `LimitReached`, names `CompanionRequests`, `SourcesOpened` or `BytesRead`, the values of `ResolverLimit`, or `WorkingMemory`, for an identity token that cannot be charged (above). A header's state names no source, so its reason is held to the entries of the table, and to the four limits that can refuse a companion before its request where none gives it (section 5.4; the review of plan revision 283).

```mermaid
flowchart TD
  X["The format expects a companion"] --> EN{"The lookup option of<br/>the entry point's kind"}
  EN -->|off| NE["External reference*,<br/>no source-table entry;<br/>companions: not enabled"]
  EN -->|"built-in or custom"| NM{"Can a name be built<br/>from a validated stem?"}
  NM -->|no| NN["External reference* without a name,<br/>no request;<br/>companions: cut short"]
  NM -->|yes| K{"Key answered before?"}
  K -->|yes| SAME["The same Resolution again"]
  K -->|no| LIM{"Within CompanionRequests and<br/>SourcesOpened, and can the<br/>entry be charged and reserved?"}
  LIM -->|no| LR["No source identifier, no entry,<br/>no resolver call; external reference*<br/>with its name; companions: cut short<br/>by the first limit that failed"]
  LIM -->|yes| REQ["Source identifier assigned,<br/>SourceEntry added;<br/>resolver called"]
  REQ --> RES{"Resolution"}
  RES -->|found| READ["Count one built-in open or one source<br/>returned by a custom resolver.<br/>Apply identity and budget checks before reading."]
  RES -->|"not found, built-in decline before opening,<br/>custom decline or resolver limit"| INC["Report incomplete with the reason"]
  RES -->|"built-in decline after opening"| POST["Count the opening, close without reading,<br/>record DeclinedAfterOpen"]
  POST --> INC
  RES -->|failed| ERR["ErrorKind::SourceFailed with the aggregate report.<br/>Keep any successful built-in opening charge."]
```

\* Listed within the retained-data limit. As the eleventh review asked, the diagram marks the three branches where that applies: beyond the limit, the reference is not listed, `omitted_references()` counts it, and the companions get the reason `LimitExhausted` naming `RetainedData` (section 6.12).

The built-in resolver's containment holds on one condition: nobody else changes the folder tree while the probe runs. Its rustdoc states the condition, as do the README and the vulnerability section of `CONTRIBUTING.md` (plan section 7.7).

## 14. Compatibility

The rules of plan section 8.10 apply to every item above. This section names the mechanisms that keep a field usable from `0.1.0` to `1.0` without a breaking change.

**In Rust:**

| Change a later release may need | Why it is compatible |
|---|---|
| A new field of an existing type | A new accessor; fields are private and no type has a public constructor of its fields |
| A new format, codec, reason, kind or key | A new variant of a `#[non_exhaustive]` enum |
| More data about an existing variant | A new accessor of the struct that the variant carries (section 1, rule 6) |
| A value larger than any `0.1.0` format writes | Counts and sizes are `u64` and rationals hold both parts up to 2^53 − 1 from the start |
| A field that a format may now leave unknown | Every such accessor already returns `Option` |
| A new option or limit | A new `with_` setter; the options types are `#[non_exhaustive]` with defaults |
| A new provided method of a trait callers implement | A method with a default body that keeps the trait dyn compatible, as the sixteenth review asked: callers pass `Box<dyn PositionalSource + Send>` (section 4.4) and `Pin<Box<dyn AsyncPositionalSource + Send>>` (section 13), so a new method stays dispatchable, and carries no bound, only when it has no type or const parameter, a receiver of `&self`, `&mut self`, `Box<Self>`, `Rc<Self>`, `Arc<Self>` or a `Pin` of one of them, no other use of the type `Self` in its parameters or its return type, and no opaque return type, as an `async fn` or a return of `impl Trait` has; every other new method carries `where Self: Sized` (Rust Reference, "Dyn compatibility"), as the nineteenth review asked to state as one test. The bound would keep a trait object from calling a method that is dispatchable, as the seventeenth review asked. Lifetime parameters alone do not make a method dispatchable: `fn copy_from<'other>(&mut self, other: &'other Self)` uses `Self` and needs the bound, and rustc 1.100.0 refuses the trait object without it with E0038. An associated type of the trait is not such a use of `Self`: a trait object names it, as in `dyn Items<Item = u8>`, and rustc 1.100.0 dispatches `fn item(&self) -> Option<Self::Item>` through it. A const parameter counts as the eighteenth review found: the Reference's generics count constants among a function's generic parameters, and rustc 1.100.0 refuses `&dyn` of a trait with a provided `fn preview<const COUNT: usize>(&self)` with E0038. The Cargo SemVer guide counts losing dyn compatibility as a breaking change and a new defaulted item as possibly breaking, since a caller's type that implements another trait with a method of the same name must then name the trait in the call, so a new method gets a distinct name. The traits are otherwise kept minimal. |
| A new kind of input | A new entry point; existing ones keep their signatures |

Traits the library does not intend callers to implement are sealed, and the rustdoc of each says that it is sealed and not meant to be implemented outside the library (C-SEALED). In `0.1.0` callers implement every public trait, so none is sealed yet. Compile-fail tests prove that an exhaustive match and a struct literal on a public type do not compile (plan section 8.10). A struct literal already fails when one field is private, so it proves no other field private; the structure check of plan D23 does, refusing a field of the library declared `pub` without a restriction, as the maintainer chose at the review of tasks 12 and 13. `cargo-semver-checks` compares the API with the last release at the level "no breaking change", in every combination of its features (plan section 8.10; the review of plan revision 255).

**In the serialized form:** a field that a later minor version adds to a record that an earlier minor of the same major defines is optional on input and takes the default of its type, for a record of version 1.0, which `0.1.0` writes, as for one that a later minor introduces, such as the payload of a kind new in 1.1, which a reader of 1.2 reads without a field that 1.2 added, as the eighteenth review asked, in Rust and in the serialized form alike, as the thirteenth review asked: an optional value is absent, a list is empty and a plain flag is false. A newer version that reads and rewrites an older record writes those defaults, so a later version adds a list or a plain flag only where its default is true of every record that an earlier version wrote, and adds any other field as an optional value (`json-output.md` section 5.2). A new outcome or a new kind is a record of its own, which no earlier version wrote, so it may require its members whenever it is present, as `skipped` would require its `skip_reason` (section 12), as the fourteenth review asked to scope, but only where its record keeps the members that it does not read, so that an older reader writes them back: an entry's outcome, a detection's outcome, an error record's kind, and the kind of an enum that carries data or of a typed detail, as the maintainer chose at the fifteenth review. Any other new value, such as a reason's kind or a header state, adds only optional fields. Across major versions, an older reader gives the version error for a newer major version, always, and a newer reader for an older one, unless the release that raised the major version documents a migration, which the newer reader then applies in place of the version error (plan section 8.8; `json-output.md` section 9; `stability.md` section 5.4). No field is removed, renamed or given a new meaning within a schema major version, but for what only a withdrawn maintenance release wrote, which its replacement drops (`stability.md` section 5.6), and every field that the first version of a major requires stays in that major's output (plan section 8.8; `stability.md` section 5.3), as the seventeenth review asked to state here. An old reader ignores unknown members, reads unknown enum strings into the catch-all, reads unknown detail kinds into `UnrecognizedDetails`, and reads an unknown kind of an enum that carries data into its catch-all. Each catch-all's payload names its enum (section 1, rule 5), so it is written back only by that enum. Each catch-all writes back what it read: the string, or the kind with its other members kept by value, so a document that an old version rewrites stays readable by the version that wrote the kind (section 12). An entry of an outcome that a newer version wrote keeps and writes back the members it does not read in the same way. An unknown member of a known struct, kind or outcome is still ignored and not written back. A member that a minor version adds must therefore be of one of two kinds, as the nineteenth review asked to tell apart: an optional member of a known struct, which an older reader may drop, since the record stays readable without it; or a member of a new kind or outcome, which an older reader never drops, since the catch-all keeps it and writes it back, so the version that requires it, as `skipped` would require `skip_reason`, reads the record again. A member that the catch-all keeps never holds a root record, as the maintainer chose at the ninth review: an older version writes it back as it read it, with the version that wrote it, inside a document of its own version. A new outcome that carries a report, a detection or an error record puts it in `report`, `detection` or `error`, which every version reads and gives its own version, and a new kind of a typed detail or of an enum that carries data carries none (section 12). So a root record read alone gives the version error for a higher major always, and for a lower one unless such a migration applies, before it decodes any other member, and after only what the format's reader cannot read before the version (section 12), as the eighteenth review asked to state; no version writes null.

**Reported values can improve.** A later release that parses more fills more fields and can change a header status. `docs/guide/stability.md` defines these output changes as compatible, and each is listed in the changelog (plan section 9.6). As the maintainer chose on 2026-11-24, a fix that brings a value back to its documented rule and a shortfall newly found by reading further are compatible too (`stability.md` section 4.1).

**Public dependencies.** The public API names only the standard library and, behind their features, Serde's traits, Tokio's I/O traits and futures-io's I/O traits. futures-io is at version 0.3. If a later futures-io release changes its traits, a new module beside `asynchronous::futures` will serve it, and the existing module stays as it is.

## 15. Usage scenarios

Each scenario below is a program that a caller would write. Together they cover the list of plan Phase 2, task 3. The disposable spike `spikes/api-scenarios/` first type-checked them against a stub of this specification, which had the signatures of sections 3 to 13 and parsed nothing. Since task 12, on 2026-11-27, they are the library's shipped examples, `crates/cc-media-probe/examples/`, which [`examples.md`](examples.md) lists with their features. The code here is theirs, without their file headers and the tests of the quick start. They pass Clippy under the workspace's lint table, with no feature, with each feature alone and with all of them. Until a format is detected, every probe in them ends with an error, and what a program then does is its own: eleven return the error from `main`, which exits unsuccessfully, while `export_json` writes each error as an entry of its document and `scan_directory` reports each file's error and goes on, and both of those exit successfully. The spike was deleted with task 13, and [`deferred-cases.md`](deferred-cases.md) keeps the inputs and expected results of its cases that the library cannot run before a later phase: the typed details, and the reads of the source protocol. Task 12 brought the scenarios under the lint table, which needed no rule of this specification: a depth that grows with `saturating_add`, an indent with `saturating_mul`, a range read with `get`, and `map_or_default`.

Where a scenario read awkwardly, the specification was revised, and section 15.12 lists each change. The comments in the code are the annotations: they say which rule of this specification a line relies on.

### 15.1 List the streams

The rendering half of the quick start is `print_report`, a function of its own. It writes to any `io::Write`, so the example's own tests call it with a complete report and with one in which the media type, the duration, the display size, the sample rate and the channel count are all absent, and compare the text written byte for byte (plan section 9.7). As the maintainer chose on 2026-11-27, it renders the video size and the audio parameters of plan section 8.2 as well, so every value that the incomplete report lacks is shown absent. A kind prints by its stable name, and a codec by its name, or by the identifier the file wrote when the library does not know it. A title is the file's own text, so it is written as a quoted string with its quotes and control characters escaped and stays on its line, as the review of tasks 12 and 13 asked; a third test gives one with quotes, a line break and a tab. The tests' reports hold every language and title in the lists from which the primary language and the convenience title come (field guide section 3.2). The crate's front page shows the same program.

```rust
use std::io::{self, Write};

use cc_media_probe::{MediaReport, probe_file};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let report = probe_file("movie.mkv")?;
  print_report(&mut io::stdout().lock(), &report)?;
  Ok(())
}

/// Writes what the report holds. Every value that a file may not state is an `Option`, so each one says what an
/// absent value means here.
fn print_report(output: &mut impl Write, report: &MediaReport) -> io::Result<()> {
  writeln!(output, "{}", report.format())?;
  if let Some(media_type) = report.media_type() {
    writeln!(output, "media type: {media_type}")?;
  }
  match report.duration() {
    Some(duration) => writeln!(output, "duration: {duration}")?,
    None => writeln!(output, "duration: unknown")?,
  }
  for stream in report.streams() {
    // The codec displays its name, or for an unknown codec the identifier that the file wrote.
    write!(
      output,
      "#{} {} {}",
      stream.index(),
      stream.kind().as_str(),
      stream.codec()
    )?;
    if let Some(tag) = stream.language().and_then(|language| language.tag()) {
      write!(output, " [{tag}]")?;
    }
    // A title is the file's own text: written as a quoted string, its quotes and control characters escaped, it
    // stays on its line.
    if let Some(title) = stream.title() {
      write!(output, " {title:?}")?;
    }
    // `video()` and `audio()` are present exactly for their kinds, but every field inside them may be absent.
    if let Some(video) = stream.video() {
      match video.display_size() {
        Some(size) => write!(output, ", {size}")?,
        None => write!(output, ", size unknown")?,
      }
    }
    if let Some(audio) = stream.audio() {
      match audio.sample_rate() {
        Some(rate) => write!(output, ", {rate} Hz")?,
        None => write!(output, ", sample rate unknown")?,
      }
      match audio.channel_count() {
        Some(channels) => write!(output, ", {channels} channels")?,
        None => write!(output, ", channels unknown")?,
      }
    }
    writeln!(output)?;
    // A header that was not parsed says why.
    if !stream.header_status().is_parsed() {
      writeln!(output, "    headers: {}", stream.header_status())?;
    }
  }
  // An incomplete report names what stopped it.
  if !report.completeness().is_complete() {
    writeln!(output, "note: {}", report.completeness())?;
  }
  Ok(())
}
```

### 15.2 Video size and frame rate, with absent values

`video()` is present for every video stream, and any field inside it may be absent. The frame-rate mode is returned by reference, and the tuple pattern matches through it. A variable mode can stand beside a rate, which is then not every frame's, so the program says both, as the review of tasks 12 and 13 asked.

```rust
use cc_media_probe::model::{FrameRateMode, VideoInformation};
use cc_media_probe::{Error, probe_file};

fn main() -> Result<(), Error> {
  let report = probe_file("movie.mkv")?;
  for stream in report.streams() {
    // `video()` is present exactly for a video stream, but every field inside it may still be absent.
    let Some(video) = stream.video() else {
      continue;
    };
    println!("#{}: {}, {}", stream.index(), size(video), frame_rate(video));
  }
  Ok(())
}

fn size(video: &VideoInformation) -> String {
  match (video.display_size(), video.visible_size()) {
    (Some(display), _) => format!("{display} as displayed"),
    (None, Some(visible)) => format!("{visible} visible, display size not stated"),
    (None, None) => "size unknown".to_owned(),
  }
}

fn frame_rate(video: &VideoInformation) -> String {
  // A rate and its mode are separate: a declared rate can stand while the mode stays unknown.
  match (video.frame_rate(), video.frame_rate_mode()) {
    (Some(rate), FrameRateMode::Constant) => format!("{rate} fps ({:.3})", rate.to_f64()),
    // Two intervals were shown to differ, so the rate is not every frame's.
    (Some(rate), FrameRateMode::Variable) => format!("{rate} fps, variable"),
    (Some(rate), _) => format!("{rate} fps, constancy not shown"),
    (None, FrameRateMode::Variable) => "variable frame rate".to_owned(),
    (None, _) => "frame rate unknown".to_owned(),
  }
}
```

### 15.3 The default audio language

A disposition flag is `Option<bool>`. `None` means that the format states nothing, so the search asks for `Some(true)` and falls back to the first audio stream. The program says which way it chose, since that first stream can be one whose flag says it is not the default, as the review of tasks 12 and 13 asked.

```rust
use cc_media_probe::{Error, MediaReport, Stream, StreamKind, probe_file};

fn main() -> Result<(), Error> {
  let report = probe_file("movie.mkv")?;
  let Some((stream, chosen)) = default_audio(&report) else {
    println!("no audio stream");
    return Ok(());
  };
  match stream.language() {
    Some(language) => match language.tag() {
      Some(tag) => println!("{chosen}: #{} in {tag}", stream.index()),
      // `und` has no BCP 47 tag; `as_written()` still gives what the file stored.
      None => println!("{chosen}: #{}, language {}", stream.index(), language.as_written()),
    },
    None => println!("{chosen}: #{}, language not stated", stream.index()),
  }
  Ok(())
}

/// The audio stream marked as the default, or else the first audio stream, with how it was chosen. A format that
/// states no default leaves `is_default()` absent, which is not the same as "not the default", and the first audio
/// stream can be one whose flag says it is not the default.
fn default_audio(report: &MediaReport) -> Option<(&Stream, &'static str)> {
  let audio = || {
    report
      .streams()
      .iter()
      .filter(|stream| matches!(stream.kind(), StreamKind::Audio))
  };
  audio()
    .find(|stream| stream.disposition().is_default() == Some(true))
    .map(|stream| (stream, "default audio"))
    .or_else(|| {
      audio()
        .next()
        .map(|stream| (stream, "first audio, none marked default"))
    })
}
```

### 15.4 Tags with their targets

Phase 5, task 10 extends the example below to print an `Ambiguous` reference with its identifier and the fact that several entities match, without choosing one or calling it unmatched.

A tag set describes the whole file, or the entities its four target lists name, and the program prints all four. A resolved reference gives a location in the report. For a chapter, `ChapterEdition::chapter_at` turns that location into the chapter itself, and the program prints the edition and the chapter's path as well as its title, since titles can be missing or repeated, as the review of tasks 12 and 13 asked. An unmatched identifier is unresolved in this report, not proven absent from the file, since a skipped section leaves its entities out. The flat lookup `tag()` serves the common case of one file-level value. A level's number and name are each optional, and the program prints whichever the file gives, since Matroska's number often comes without a name. An incomplete scope says that the targets were not all read or kept, and a scope or a reference kind of a newer version is named as written, not read as one of this version, as the maintainer's second review of tasks 12 and 13 asked. The file's own text, a tag's name and value and the title, is written as a quoted string, so a value of several lines stays on its line. The rendering half, `print_tag_sets`, writes to any `io::Write`, and the example's tests compare its text byte for byte (plan section 9.7).

```rust
use std::io::{self, Write};

use cc_media_probe::model::{
  Tag, TagKey, TagSet, TagValue, TargetLevel, TargetReference, TargetReferenceKind, TargetScope,
};
use cc_media_probe::{MediaReport, probe_file};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let report = probe_file("concert.mka")?;
  Ok(print_tag_sets(&mut io::stdout().lock(), &report)?)
}

/// Writes each tag set's targets and its tree of tags, then the file-level title. The file's own text, a name, a
/// value or a title, is written as a quoted string: its quotes and control characters escaped, it stays on its line.
fn print_tag_sets(output: &mut impl Write, report: &MediaReport) -> io::Result<()> {
  for tag_set in report.tag_sets() {
    writeln!(output, "{}", describe_targets(report, tag_set))?;
    print_tags(output, tag_set.tags())?;
  }
  // The flat view: the file-level title, whatever name the format gives it.
  if let Some(TagValue::Text(title)) = report.tag(&TagKey::Title).and_then(Tag::value) {
    writeln!(output, "title: {title:?}")?;
  }
  Ok(())
}

fn describe_targets(report: &MediaReport, tag_set: &TagSet) -> String {
  let level = describe_level(tag_set.target_level());
  let mut targets = Vec::new();
  for reference in tag_set.stream_targets() {
    targets.push(describe(reference, "stream", |index, _| {
      report.stream(index).map(|stream| stream.codec().to_string())
    }));
  }
  for reference in tag_set.edition_targets() {
    targets.push(describe(reference, "edition", |index, _| {
      let edition = report.chapter_editions().get(index)?;
      edition
        .unique_identifier()
        .map(|identifier| identifier.as_str().to_owned())
    }));
  }
  for reference in tag_set.chapter_targets() {
    targets.push(describe(reference, "chapter", |edition, path| {
      let chapter = report.chapter_editions().get(edition)?.chapter_at(path)?;
      chapter.titles().first().map(|title| title.text().to_owned())
    }));
  }
  for reference in tag_set.attachment_targets() {
    targets.push(describe(reference, "attachment", |index, _| {
      report.attachments().get(index)?.name().map(str::to_owned)
    }));
  }
  let listed = if targets.is_empty() {
    "no target listed".to_owned()
  } else {
    targets.join(", ")
  };
  // Empty lists mean the whole file only once the probe read the targets in full.
  match tag_set.target_scope() {
    TargetScope::WholeFile => format!("the whole file ({level})"),
    TargetScope::Entities => format!("{listed} ({level})"),
    // The probe stopped before it read every target, or could not keep every target that it read.
    TargetScope::Incomplete => format!("{listed}; the targets were not all read or kept ({level})"),
    // A scope of a newer version, whose lists this version cannot interpret, is named as written.
    other => format!(
      "{listed}; the target scope {} is of a newer version ({level})",
      other.as_str()
    ),
  }
}

/// The level: its number and its name are each optional, and the number often comes alone, as Matroska's
/// `TargetTypeValue` does without a `TargetType`.
fn describe_level(level: Option<&TargetLevel>) -> String {
  match (
    level.and_then(TargetLevel::value),
    level.and_then(TargetLevel::type_name),
  ) {
    (Some(value), Some(name)) => format!("level {value} {name:?}"),
    (Some(value), None) => format!("level {value}"),
    (None, Some(name)) => format!("level {name:?}"),
    (None, None) => "no level".to_owned(),
  }
}

/// One reference: resolved to an entity of the report, a wildcard, an identifier that matches nothing the report
/// holds, or a reference of a kind of a newer version. An unmatched entity can still be in the file: chapters that
/// were skipped or cut short are not in the report.
fn describe(reference: &TargetReference, entity: &str, name: impl Fn(usize, &[usize]) -> Option<String>) -> String {
  let written = reference.identifier().map_or("?", |identifier| identifier.as_str());
  match (reference.kind(), reference.location()) {
    (TargetReferenceKind::Resolved, Some(location)) => {
      let name = name(location.index(), location.chapter_path()).map_or_default(|name| format!(" {name:?}"));
      // A chapter is found by its edition and its path of child indexes, since titles can be missing or repeated.
      match location.chapter_path() {
        [] => format!("{entity} {}{name}", location.index()),
        path => {
          let path: Vec<String> = path.iter().map(ToString::to_string).collect();
          format!("{entity} {} of edition {}{name}", path.join("."), location.index())
        }
      }
    }
    (TargetReferenceKind::Wildcard, _) => format!("every {entity}"),
    (TargetReferenceKind::Unmatched, _) => format!("{entity} {written}, unresolved in this report"),
    // A kind of a newer version, whose meaning this version does not know, is named as written.
    (kind, _) => format!("{entity} {written}, a reference of the kind {}", kind.as_str()),
  }
}

/// Writes a tree of tags in depth-first order with a stack of its own, since a tree can be as deep as its input
/// (section 3.3): a call per level could exhaust the call stack.
fn print_tags(output: &mut impl Write, tags: &[Tag]) -> io::Result<()> {
  // Each node waits with its depth; the children go on in reverse, so the first comes off first.
  let mut waiting: Vec<(&Tag, usize)> = tags.iter().rev().map(|tag| (tag, 1)).collect();
  while let Some((tag, depth)) = waiting.pop() {
    let value = match tag.value() {
      Some(TagValue::Text(text)) => format!(" = {text:?}"),
      Some(TagValue::Integer(integer)) => format!(" = {integer}"),
      Some(TagValue::Binary(binary)) => format!(" = {} bytes", binary.size()),
      Some(other) => format!(" = {other:?}"),
      // A node that only groups its children.
      None => String::new(),
    };
    let key = tag.key().map_or_default(|key| format!(" ({})", key.as_str()));
    writeln!(
      output,
      "{:indent$}{:?}{key}{value}",
      "",
      tag.name().as_written(),
      indent = depth.saturating_mul(2)
    )?;
    let child_depth = depth.saturating_add(1);
    waiting.extend(tag.children().iter().rev().map(|child| (child, child_depth)));
  }
  Ok(())
}
```

### 15.5 Chapters and their two timelines

Every chapter has its segment time. An ordered edition adds a playback duration, and each of its chapters a playback position. The report's duration is never replaced by either.

```rust
use cc_media_probe::completeness::SectionStatus;
use cc_media_probe::model::Chapter;
use cc_media_probe::{Error, Seconds, probe_file};

fn main() -> Result<(), Error> {
  let report = probe_file("movie.mkv")?;
  for (index, edition) in report.chapter_editions().iter().enumerate() {
    let ordered = edition.is_ordered() == Some(true);
    print!("edition {index}");
    // Playback time exists only for an ordered edition. The report's duration stays the segment's.
    if ordered {
      match edition.playback_duration() {
        Some(duration) => print!(", ordered, plays for {duration}"),
        None => print!(", ordered, playback length unknown"),
      }
    }
    println!();
    print_chapters(edition.chapters(), ordered);
  }
  if !matches!(report.completeness().chapters(), SectionStatus::Complete) {
    println!("chapters: {}", report.completeness().chapters().as_str());
  }
  Ok(())
}

/// Prints a tree of chapters in depth-first order with a stack of its own, since a tree can be as deep as its input
/// (section 3.3): a call per level could exhaust the call stack.
fn print_chapters(chapters: &[Chapter], ordered: bool) {
  // Each chapter waits with its depth; the children go on in reverse, so the first comes off first.
  let mut waiting: Vec<(&Chapter, usize)> = chapters.iter().rev().map(|chapter| (chapter, 1)).collect();
  while let Some((chapter, depth)) = waiting.pop() {
    let title = chapter.titles().first().map_or("(untitled)", |title| title.text());
    // Segment time, as written; a chapter that marks a point has no end.
    print!(
      "{:indent$}{title}: {} to {}",
      "",
      time(chapter.start()),
      time(chapter.end()),
      indent = depth.saturating_mul(2)
    );
    if ordered && let Some(position) = chapter.playback_position() {
      print!(", at {position} of playback");
    }
    if chapter.is_hidden() == Some(true) {
      print!(" (hidden)");
    }
    println!();
    let child_depth = depth.saturating_add(1);
    waiting.extend(chapter.children().iter().rev().map(|child| (child, child_depth)));
  }
}

fn time(value: Option<Seconds>) -> String {
  value.map_or_else(|| "?".to_owned(), |seconds| seconds.to_string())
}
```

### 15.6 JSON

A report is a root record on its own. The document form is the one the CLI writes, and a library caller writes it the same way, one entry at a time, so a scan holds one report at a time. An error enters a document as its record, and the document numbers its entries by their positions. Standard output carries only the document, so it stays valid JSON, and the summaries go to standard error. The line break after the document and the flush fail as the document does, so an output that fails at its last byte ends the program with an error, not a panic. This version's own probe always gives a report whose outcome it derives, so `report_entry` refuses nothing here. A refusal would end the scan, and its error is returned once the document is closed, so the program passes every error on with `?` (section 3.4), where it had called `expect`, as the guidelines checklist of task 6 found. An earlier catalog read back gives each entry's input and what it holds: a report, a detection or an error record. Only an outcome that a newer version wrote falls to the catch-all. A missing catalog is skipped, and one that cannot be read is an error.

```rust
use std::io::{self, Write};
use std::path::Path;

use cc_media_probe::document::{DeriveOutcomeError, Document, DocumentEntry, EntryOutcome, Generator};
use cc_media_probe::source::PortablePath;
use cc_media_probe::{MediaReport, probe_file};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  // A report is a root record: it carries `schema_version`.
  match probe_file("movie.mkv") {
    Ok(report) => {
      let text = serde_json::to_string_pretty(&report)?;
      // Reading checks the version before anything else, so a report of another major version fails here.
      let again: MediaReport = serde_json::from_str(&text)?;
      assert_eq!(again, report);
    }
    Err(error) => eprintln!("movie.mkv: {error}"),
  }

  // Several inputs in the document form that the CLI writes, an error among them. The writer takes one entry at a
  // time and releases it before the next input is probed, so a scan of any length holds one report at a time. The
  // document writes each entry's position as its index. An entry that cannot be built ends the scan, and its error
  // is returned once the document is closed.
  let mut refused = None;
  let entries = ["movie.mkv", "notes.txt"].into_iter().map_while(|path| {
    let input = PortablePath::from_path(Path::new(path));
    let entry = match probe_file(path) {
      Ok(report) => report_entry(input, report),
      Err(error) => Ok(DocumentEntry::from_error(input, error.to_record())),
    };
    entry.map_err(|error| refused = Some(error)).ok()
  });
  let generator = Generator::new("media-catalog", env!("CARGO_PKG_VERSION"));
  // Standard output carries the document and nothing else, so it stays valid JSON. An output error stops the scan,
  // and so does one in the final line break or the flush, which return their errors as the document does.
  let mut output = io::stdout().lock();
  Document::serialize_results(&generator, entries, &mut serde_json::Serializer::pretty(&mut output))?;
  writeln!(output)?;
  output.flush()?;
  if let Some(error) = refused {
    return Err(error.into());
  }

  // An earlier catalog, read back, gives each entry's input and what it holds. Each nested record has the
  // document's version. Only a missing catalog is skipped; one that cannot be read is an error.
  let text = match std::fs::read_to_string("catalog.json") {
    Ok(text) => text,
    Err(error) if error.kind() == io::ErrorKind::NotFound => {
      eprintln!("catalog.json: none yet");
      return Ok(());
    }
    Err(error) => return Err(error.into()),
  };
  let document: Document = serde_json::from_str(&text)?;
  for entry in document.results() {
    let input = entry.input().display();
    match (entry.outcome(), entry.report(), entry.detection(), entry.error()) {
      (EntryOutcome::Unrecognized(outcome), ..) => eprintln!("{input}: {}, from a newer version", outcome.as_str()),
      (_, Some(report), _, _) => eprintln!("{input}: {}, {}", report.format(), report.completeness()),
      (outcome, _, Some(detection), _) => eprintln!("{input}: {}, {}", outcome.as_str(), detection.outcome().as_str()),
      (_, _, _, Some(record)) => eprintln!("{input}: {}", record.message()),
      // Reading checks that an entry of a known outcome holds exactly one record, so nothing else remains.
      (_, None, None, None) => {}
    }
  }
  Ok(())
}

/// The entry of a report. This version's own probe always gives a report whose outcome it derives. Only a report
/// read from a newer version can be refused, when only a status of that version decides its outcome; it then takes
/// an outcome that the caller gives. `with_outcome` refuses `error`, which no report allows, and an outcome of a
/// newer version, which only the entry as read can pass on; either refusal is returned.
fn report_entry(input: PortablePath, report: MediaReport) -> Result<DocumentEntry, DeriveOutcomeError> {
  DocumentEntry::from_report(input, report).or_else(|refused| refused.with_outcome(EntryOutcome::Partial))
}
```

### 15.7 Async probing

**Tokio.** The path convenience of section 9.2 runs inside the caller's runtime. A file that the caller opened goes through the prober's handle. The future is `Send`, so it can run on another task.

```rust
use cc_media_probe::asynchronous::tokio::probe_file;
use cc_media_probe::{Limits, Prober};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  // The path convenience opens the file with Tokio's file type, so it must run inside a Tokio runtime.
  let report = probe_file("movie.mkv").await?;
  println!("{}: {} streams", report.format(), report.streams().len());

  // A reader the caller opened, probed with options through the prober's Tokio handle.
  let prober = Prober::new().with_limits(Limits::default().with_bytes_read(4 * 1024 * 1024));
  let file = tokio::fs::File::open("clip.mp4").await?;
  let report = prober.tokio().probe_reader(file).await?;
  println!("{}: {} streams", report.format(), report.streams().len());

  // The future is `Send` because the path and the file are, so it can run on another task.
  let task = tokio::spawn(probe_file("song.webm"));
  let report = task.await??;
  println!("{}: {} streams", report.format(), report.streams().len());
  Ok(())
}
```

**futures-io.** Any executor can poll the probe. `futures-lite`, a development dependency of the dossier, supplies one and the adapters.

```rust
use cc_media_probe::asynchronous::futures::{probe_reader, probe_stream};
use futures_lite::io::{AssertAsync, Cursor};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  futures_lite::future::block_on(run())
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
  // Any reader with futures-io's `AsyncRead` and `AsyncSeek` will do, such as a runtime's own file type.
  // `AssertAsync` wraps a blocking file, which suits a small program.
  let file = AssertAsync::new(std::fs::File::open("movie.mkv")?);
  let report = probe_reader(file).await?;
  println!("{}: {} streams", report.format(), report.streams().len());

  // A forward-only reader: here, bytes already in memory.
  let bytes = std::fs::read("clip.webm")?;
  let report = probe_stream(Cursor::new(bytes)).await?;
  println!("{}: {} streams", report.format(), report.streams().len());
  Ok(())
}
```

**A custom async source.** No feature is needed. The source keeps one range request in flight, together with the range it asks for. Within one probe the library repeats a request after `Pending` (section 9.3). A probe that was dropped can leave a request behind, and the next probe may ask for another range, so the source keeps its request only while the range matches. A file that cannot be read is reported as itself, before any probe.

```rust
use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, ready};

use cc_media_probe::asynchronous::{AsyncPositionalSource, probe_source};

/// A stand-in for a store's client, whose `fetch` resolves to the bytes of one range.
#[derive(Clone)]
struct Store {
  object: Arc<Vec<u8>>,
}

impl Store {
  fn fetch(&self, position: u64, length: usize) -> impl Future<Output = io::Result<Vec<u8>>> + Send + 'static {
    let object = Arc::clone(&self.object);
    async move {
      let start = usize::try_from(position).unwrap_or(usize::MAX).min(object.len());
      let end = start.saturating_add(length).min(object.len());
      Ok(object.get(start..end).unwrap_or_default().to_vec())
    }
  }
}

/// One range request in flight.
type RangeRequest = Pin<Box<dyn Future<Output = io::Result<Vec<u8>>> + Send>>;

/// One range request in flight, with the range it asks for.
struct PendingRange {
  position: u64,
  length: usize,
  request: RangeRequest,
}

/// The source: one range request in flight at a time.
struct RemoteObject {
  store: Store,
  length: u64,
  pending: Option<PendingRange>,
}

impl AsyncPositionalSource for RemoteObject {
  fn poll_read_at(
    self: Pin<&mut Self>,
    context: &mut Context<'_>,
    position: u64,
    buffer: &mut [u8],
  ) -> Poll<io::Result<usize>> {
    let this = self.get_mut();
    // Within one probe the library repeats a request after `Pending`. A dropped probe can leave a request for
    // another range behind, so the request in flight is kept only while it asks for this range.
    if this
      .pending
      .as_ref()
      .is_some_and(|pending| (pending.position, pending.length) != (position, buffer.len()))
    {
      this.pending = None;
    }
    let pending = this.pending.get_or_insert_with(|| PendingRange {
      position,
      length: buffer.len(),
      request: Box::pin(this.store.fetch(position, buffer.len())),
    });
    let bytes = ready!(pending.request.as_mut().poll(context));
    this.pending = None;
    let bytes = bytes?;
    let count = bytes.len().min(buffer.len());
    buffer.iter_mut().zip(&bytes).for_each(|(target, byte)| *target = *byte);
    Poll::Ready(Ok(count))
  }

  fn poll_length(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<io::Result<Option<u64>>> {
    // The store gave the length when the object was opened.
    Poll::Ready(Ok(Some(self.length)))
  }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  // A file that cannot be read is reported as itself, never as a format the probe could not recognize.
  let object = Arc::new(std::fs::read("movie.mkv")?);
  let source = RemoteObject {
    length: object.len() as u64,
    store: Store { object },
    pending: None,
  };
  let report = futures_lite::future::block_on(probe_source(source))?;
  println!("{}: read {} bytes", report.format(), report.usage().bytes_read());
  Ok(())
}
```

### 15.8 Bytes, standard input and a source that serves ranges

The report owns what it keeps, so the bytes can be dropped as soon as the probe returns. Standard input is forward-only, and a name hint only orders the candidates. A custom blocking source answers positional reads, and a short read is allowed.

```rust
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

use cc_media_probe::source::PositionalSource;
use cc_media_probe::{Prober, probe_bytes, probe_source};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  // Bytes in memory. The report copies what it keeps, so the bytes can go once the probe returns.
  let bytes = std::fs::read("clip.webm")?;
  let from_bytes = probe_bytes(&bytes)?;
  drop(bytes);
  println!("bytes: {}", from_bytes.format());

  // Standard input is forward-only. A name hint orders the candidates; it is never opened.
  let prober = Prober::new().with_file_name_hint("upload.mkv");
  let from_input = prober.probe_stream(io::stdin().lock())?;
  println!("standard input: {}", from_input.format());

  // A source that is neither a file nor a reader.
  let from_ranges = probe_source(RangedObject::open("movie.mkv")?)?;
  println!(
    "ranges: {}, read {} bytes",
    from_ranges.format(),
    from_ranges.usage().bytes_read()
  );
  Ok(())
}

/// Each read is one range request, as against an object store; a local file stands in for the store.
struct RangedObject {
  file: File,
  length: u64,
}

impl RangedObject {
  fn open(path: &str) -> io::Result<RangedObject> {
    let file = File::open(path)?;
    let length = file.metadata()?.len();
    Ok(RangedObject { file, length })
  }
}

impl PositionalSource for RangedObject {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    // A short read is fine: the library asks again for the rest.
    self.file.seek(SeekFrom::Start(position))?;
    self.file.read(buffer)
  }

  fn length(&mut self) -> io::Result<Option<u64>> {
    Ok(Some(self.length))
  }
}
```

### 15.9 Scanning a directory

One prober serves every file and every thread. A fixed number of workers, one per available processor, shares the files, so a directory of any size starts no more threads than that. An error says what kind of failure stopped the probe and carries what was established before it. A limit that ended detection names the part `Detection` in the error's record (section 5.3). The usage counters are there for an error too. A worker writes a file's lines under one lock of standard output once its probe has ended, so the lines of two files never interleave, as the review of tasks 12 and 13 asked, and a failure of the output ends the scan with its error.

```rust
use std::io::{self, Write};
use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use cc_media_probe::completeness::{Part, Reason};
use cc_media_probe::{Error, ErrorKind, Limits, Prober};

fn main() -> io::Result<()> {
  // One prober serves every file. It is `Sync`, so the threads share it.
  let prober = Prober::new().with_limits(Limits::default().with_bytes_read(8 * 1024 * 1024));
  let mut paths = Vec::new();
  for entry in std::fs::read_dir("media")? {
    let path = entry?.path();
    if path.is_file() {
      paths.push(path);
    }
  }
  // A fixed number of workers, however many files there are: each takes the next path until none is left.
  let workers = thread::available_parallelism().map_or(1, NonZeroUsize::get);
  let next = AtomicUsize::new(0);
  thread::scope(|scope| {
    let handles: Vec<_> = (0..workers.min(paths.len()))
      .map(|_| {
        scope.spawn(|| -> io::Result<()> {
          while let Some(path) = paths.get(next.fetch_add(1, Ordering::Relaxed)) {
            scan(&prober, path)?;
          }
          Ok(())
        })
      })
      .collect();
    // A worker whose output failed gives its error, and one that panicked passes the panic on.
    handles
      .into_iter()
      .try_for_each(|handle| handle.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
  })
}

/// Probes one file, and then writes all of its lines under one lock of standard output, so the lines of the files
/// that other workers finish meanwhile never come between them.
fn scan(prober: &Prober, path: &Path) -> io::Result<()> {
  let outcome = prober.probe_file(path);
  let mut output = io::stdout().lock();
  match outcome {
    Ok(report) => {
      let status = if report.completeness().is_complete() {
        "complete"
      } else {
        "incomplete"
      };
      writeln!(
        output,
        "{}: {} with {} streams, {status}",
        path.display(),
        report.format(),
        report.streams().len()
      )
    }
    Err(error) => {
      writeln!(output, "{}: {error}", path.display())?;
      print_partial_data(&mut output, &error)
    }
  }
}

fn print_partial_data(output: &mut impl Write, error: &Error) -> io::Result<()> {
  match error.kind() {
    // The source failed. If the stream inventory was reached first, the report so far comes with the error.
    ErrorKind::SourceFailed => {
      if let Some(partial) = error.partial_report() {
        writeln!(output, "  before the failure: {} streams", partial.streams().len())?;
      }
    }
    // The probe stopped before any stream list; what it saw is kept as observations.
    ErrorKind::NoStreamInventory => {
      for diagnostic in error
        .observations()
        .map_or(&[][..], |observations| observations.diagnostics())
      {
        writeln!(output, "  {}: {}", diagnostic.code(), diagnostic.message())?;
      }
    }
    // Detection could not decide. A limit that ended it, such as a read limit of zero, stopped the part `Detection`,
    // before stream discovery began.
    ErrorKind::FormatNotDetermined => {
      if let Some(limit) = error.reason().and_then(Reason::limit) {
        let part = error.record().first_stopped(limit).map_or("no part", Part::as_str);
        writeln!(output, "  the {} limit stopped {part}", limit.as_str())?;
      }
    }
    // Not a media file, or none this version reads, and the kinds of later versions: nothing more to show.
    _ => {}
  }
  // The usage is known for an error too, so a scan can total its reads.
  writeln!(output, "  read {} bytes", error.usage().bytes_read())
}
```

### 15.10 Format-specific details

The details are reached through the two open enums. A caller matches the variant it knows, and a stored flag tells a stored value from a default. A track entry or a parameter set cut short keeps the fields read before the cut, so each of them is optional, even an element that the specification makes mandatory. Conflicts are read the same way for every format.

In Phase 2 each of the two enums has only its catch-all (plan Phase 2, task 11), so the shipped example shows what every kind shares: its stable name through `as_str()`, and the conflicts, the observed lower bounds and the exact values, read without matching on a variant. As the maintainer chose at the approval review of 2026-11-27, the typed cases join it when their variants ship: the Matroska part with plan Phase 5 and the H.264 part with Phase 4, which plan Phase 4, task 8, part 8b, added with what the first picture's activation named. The approved sketch of those parts follows the example; the stub type-checked it. A kind of a newer version keeps its three lists unread (section 11.1), so the example says so instead of printing nothing for it, and an observed value of a kind that a newer version wrote prints as a bound of that kind, never with its kind's name as the value, as the review of tasks 12 and 13 asked.

```rust
use cc_media_probe::details::{CodecDetails, Conflict, ExactValue, FormatDetails, ObservedBound, ObservedValue};
use cc_media_probe::{Error, probe_file};

fn main() -> Result<(), Error> {
  let report = probe_file("movie.mkv")?;
  // The container's own facts.
  if let Some(details) = report.format_details() {
    println!("format details: {}", details.as_str());
    if matches!(details, FormatDetails::Unrecognized(_)) {
      println!("  a kind of a newer version, whose lists this version does not read");
    } else {
      print_lists(
        details.conflicts(),
        details.observed_lower_bounds(),
        details.exact_values(),
      );
    }
  }
  // The coded values of each stream's codec.
  for stream in report.streams() {
    if let Some(details) = stream.codec_details() {
      println!("#{}: codec details {}", stream.index(), details.as_str());
      if matches!(details, CodecDetails::Unrecognized(_)) {
        println!("  a kind of a newer version, whose lists this version does not read");
      } else {
        print_lists(
          details.conflicts(),
          details.observed_lower_bounds(),
          details.exact_values(),
        );
      }
    }
  }
  Ok(())
}

/// The three lists that every kind of details keeps, the same for formats and codecs.
fn print_lists(conflicts: &[Conflict], bounds: &[ObservedBound], exact_values: &[ExactValue]) {
  // Two sources that disagree keep their raw values.
  for conflict in conflicts {
    let values: Vec<String> = conflict
      .values()
      .iter()
      .map(|value| format!("{} says {}", value.source(), value.value()))
      .collect();
    println!("  {} disagrees: {}", conflict.field(), values.join("; "));
  }
  // A count or a time observed while its total was not established: a partial count is never a total.
  for bound in bounds {
    match bound.value() {
      ObservedValue::Count(count) => println!("  {} is at least {count}", bound.field()),
      ObservedValue::Time(time) => println!("  {} is at least {time}", bound.field()),
      // A value of a kind that a newer version wrote: its name is known, its value is not read.
      other => println!("  {} has a lower bound of the kind {}", bound.field(), other.as_str()),
    }
  }
  // A value beyond the exact range of the serialized form, kept as decimal text.
  for value in exact_values {
    match value.denominator() {
      Some(denominator) => println!("  {} is exactly {}/{denominator}", value.field(), value.numerator()),
      None => println!("  {} is exactly {}", value.field(), value.numerator()),
    }
  }
}
```

**The typed part.** The approved sketch, which the stub type-checked, as the example becomes once `FormatDetails::Matroska` and `CodecDetails::H264` exist. The variant of each format and codec, and the names of its accessors, are reviewed at the gate of its phase (plan Phase 2, task 2).

```rust
use cc_media_probe::details::{CodecDetails, FormatDetails};
use cc_media_probe::{Error, probe_file};

fn main() -> Result<(), Error> {
  let report = probe_file("movie.mkv")?;
  // The container's own facts. Its per-track details are found by stream index.
  if let Some(FormatDetails::Matroska(matroska)) = report.format_details() {
    let writer = matroska.writing_application().unwrap_or("not stated");
    println!("DocType {}, WritingApp {writer}", matroska.document_type());
    for stream in report.streams() {
      let Some(track) = matroska.track(stream.index()) else {
        continue;
      };
      // A track entry cut short leaves an unread flag absent: the effective default holds only after an omission.
      let flag = match track.flag_default() {
        Some(flag) if flag.is_stored() => format!("{} (stored)", flag.value()),
        Some(flag) => format!("{} (the default)", flag.value()),
        None => "unknown".to_owned(),
      };
      // A track entry cut short can end before any element, `TrackNumber` and `CodecID` included.
      let number = track
        .track_number()
        .map_or_else(|| "not read".to_owned(), |number| number.to_string());
      let codec = track.codec_identifier().unwrap_or("not read");
      println!(
        "#{}: TrackNumber {number}, CodecID {codec}, FlagDefault {flag}",
        stream.index()
      );
    }
  }
  for stream in report.streams() {
    // The coded values of the set that supplied the normalized profile and level, which are in `stream.codec()`.
    let Some(CodecDetails::H264(h264)) = stream.codec_details() else {
      continue;
    };
    // The primary set was read up to its identifier, which follows `profile_idc` and `level_idc`, so a cut falls after
    // them. A set cut short keeps the fields read before the cut.
    if let Some(set) = h264.primary_sequence_parameter_set() {
      match set.picture_width_in_macroblocks_minus_one() {
        Some(width) => println!("#{}: primary set, pic_width_in_mbs_minus1 {width}", stream.index()),
        None => println!("#{}: primary set, cut before pic_width_in_mbs_minus1", stream.index()),
      }
    }
    // Any set read can be cut before its profile or its level; such a set is never primary.
    for set in h264.sequence_parameter_sets() {
      match (set.profile_indication(), set.level_indication()) {
        (Some(profile), Some(level)) => println!("#{}: profile_idc {profile}, level_idc {level}", stream.index()),
        (Some(profile), None) => println!("#{}: profile_idc {profile}, cut before level_idc", stream.index()),
        _ => println!("#{}: cut before profile_idc", stream.index()),
      }
    }
  }
  // Conflicts are reached the same way for every format, without matching on its variant.
  for conflict in report.format_details().into_iter().flat_map(FormatDetails::conflicts) {
    let values: Vec<String> = conflict
      .values()
      .iter()
      .map(|value| format!("{} says {}", value.source(), value.value()))
      .collect();
    println!("{} disagrees: {}", conflict.field(), values.join("; "));
  }
  Ok(())
}
```

### 15.11 An estimated duration

The normalized duration and the estimate are separate accessors, so an estimate can never be mistaken for a stated value. The estimate names its method.

```rust
use cc_media_probe::model::Provenance;
use cc_media_probe::{Error, probe_file};

fn main() -> Result<(), Error> {
  let report = probe_file("broadcast.ts")?;
  // The normalized duration is never an estimate; the estimate is a separate accessor (R25).
  match (report.duration(), report.estimated_duration()) {
    (Some(duration), _) => {
      let origin = report
        .duration_provenance()
        .map_or("origin not recorded", Provenance::as_str);
      println!("duration {duration} ({origin})");
    }
    (None, Some(estimate)) => println!("about {} (estimated: {})", estimate.value(), estimate.method().as_str()),
    (None, None) => println!("duration unknown"),
  }
  // The streams have the same pair of accessors.
  for stream in report.streams() {
    if let (None, Some(estimate)) = (stream.duration(), stream.estimated_duration()) {
      println!("#{}: about {}", stream.index(), estimate.value());
    }
  }
  Ok(())
}
```

### 15.12 What the scenarios changed

Writing and checking the scenarios revised the specification as follows. G2.1 approved the names, and G2.2 the rest.

| Change | Found in | Sections |
|---|---|---|
| **Enums by reference.** No enum with a catch-all can be `Copy`, because the catch-all holds text. Accessors that the draft gave as `Option<Provenance>`, `FrameRateMode`, `InventoryClass`, `Option<Rotation>`, `FloatingPointWidth`, `StoredValue<…>` and `Option<Estimate<…>>` now return references, and `first_stopped()` returns `Option<&Part>`. A pattern still matches without `*` or `&`. | 15.2, 15.10, 15.11 | 1 (rule 7), 5.2, 5.3, 6.1 to 6.5, 11.2, 11.4 |
| **Stable names.** Printing a kind needed text that does not change. `Debug` is not stable, and `Display` is for people. Every enum with a catch-all now has `as_str()`, its serialized name. | 15.1, 15.5, 15.11 | 1 (rule 7), 2 |
| **A codec's display.** Listing streams needed the name of an unknown codec. `CodecInformation` displays its name, or else the first raw identifier as written. `Codec::name()` returns `Option<&str>`, which is absent for `Unknown` and `Unrecognized`. The draft did not say what those two variants give. | 15.1 | 3.3, 6.4 |
| **Whole-file tag sets.** A caller had to test four lists to see whether a set describes the whole file. `TagSet::targets_whole_file()` did it, until the third review replaced it by `target_scope()` (section 16). | 15.4 | 6.9 |
| **Locations of targets.** The draft said what a resolved reference locates, but not as a type. `EntityLocation` has `index()` and `chapter_path()`. `ChapterEdition::chapter_at()` turns a path into a chapter, which a caller would otherwise walk by hand. | 15.4 | 6.8, 6.9 |
| **Tag values.** The draft named `BinaryValue` without accessors. It now has `size()` and `data()`, the bytes kept within the retained-data limit. `IntegerValue` displays itself, and `TagValue` has the catch-all of rule 5. | 15.4 | 3.3, 6.9 |
| **What a catch-all implies.** A value that a newer version wrote has no counter, no angle and no support level in this version. So `Limits::get()` returns `Option<u64>`, and `with()` leaves the limits unchanged for such a limit. `Rotation::degrees()` returns `Option<u16>`, and `Format::support()` returns `Option<SupportLevel>`. Limits are passed as `&Limit`, as tag keys are. | the stub | 4.5, 5.3, 6.4, 6.5, 6.14 |
| **Repeated requests.** A poll-based source that keeps one request in flight needs to know that the next call asks for the same range. The library now promises it. | 15.7 | 9.3 |
| **Building a document.** The draft named the constructors without their arguments. They are now `Generator::new(name, version)`, `PortablePath::from_path(&Path)` and `DocumentEntry::error(index, input, ErrorRecord)`, which the first review renamed `DocumentEntry::from_error` (section 16). An entry's index is a `usize`. The scenario's `push(&mut self)` gave way at the second review to `Document::from_results`, so that a usage error cannot stand beside results. | 15.6 | 12 |
| **Whole words (R32).** The name check of D23 rejected the spike's `Io`, `io` and `Id`. `ErrorKind::Io` becomes `ErrorKind::SourceFailed`, and `io_error()` becomes `source_failure()`. `io_error_kind()` becomes `source_failure_kind()`, and `os_error_code()` becomes `operating_system_error_code()`. The namespace `MatroskaCodecId` becomes `MatroskaCodecIdentifier`. `Feature` keeps only `Zlib`, the one feature that can make information unavailable, so `FuturesIo` is gone too. | the check of the spike | 4.1, 4.4, 5.1, 5.5, 6.4, 10, 13 |

**Left open by the scenarios:**

- **A document written as it goes (G2.3).** `Document` holds all its entries, while the CLI writes its document incrementally and keeps one report at a time (plan section 8.9). The fourth review settled it: `Document::serialize_results` writes the entries one at a time (section 12).
- **Repeated requests in the I/O layer (G3.1).** The promise of section 9.3 has to hold for the block cache and the forward-only window as well. The I/O spike of Phase 3 confirmed it, and G3.1 accepted it on 2026-11-27 (section 16).

## 16. Decisions for the gates

**G2.1, naming:** approved by the maintainer on 2026-11-22, at the fourth review, for these names, which are those of revision 36 of the plan. The names that the fourth review added are confirmed at G2.2.

- The binary name `cc-media-probe`.
- The feature names of section 3.1.
- The async module names `asynchronous::tokio` and `asynchronous::futures`.
- The names `MediaReport` and `Stream`, and the other names of this document.
- The names that replace abbreviations (section 15.12): `ErrorKind::SourceFailed`, `source_failure()`, `source_failure_kind()`, `operating_system_error_code()` and `CodecNamespace::MatroskaCodecIdentifier`.
- The names of the first review, below: the constructors `DocumentEntry::from_report`, `from_detection` and `from_error`; `AsyncCompanionLookup`, `Prober::with_async_companion_lookup` and `AsyncResolution`; `ProtectionDeclaration` and `ProtectionScope`; `EntryOutcome`; and `H264Details::primary_sequence_parameter_set()`.
- The names of the second review, below:
  - protection: `Protection::is_fully_examined()` and `sample_descriptions()`, `SampleDescriptionProtection`, `SampleDescriptionState`, `ProtectionScope::EncodingSettings` and `Other`, `ProtectionDeclaration::encoding_order()`, and `has_next_encoding()` since plan revision 317;
  - codecs: `Identification::UnsupportedCompression`; the third review replaced `CodecInformation::candidate_codecs()`;
  - details: `EntityKind`, `EntityLocation::kind()` and the `owner()` of the three detail entries;
  - documents: `Document::from_results`, `Document::from_usage_error` and `UsageError`;
  - lookup: `CompanionRequest::primary_path()`.
- The names of the third review, below:
  - protection: `Protection::sample_description_count()` and `sample_description_state()`;
  - codecs: `CodecCandidate` with `sample_description_index()`, and `CodecInformation::candidates()`, which replaces `candidate_codecs()`;
  - tags: `TargetScope` with `WholeFile`, `Entities` and `Incomplete`, and `TagSet::target_scope()`, which replaces `targets_whole_file()`;
  - lookup: `SourceEntry::reason()`, `PartReason::source_identifier()` and `ReasonKind::CompanionNameUnavailable`.

**G2.2, API approval:** approved by the maintainer on 2026-11-23 for revision 38 of the plan (`198991f`), after the fifth review, for:

- This specification as a whole, with D10 (errors, section 10), D11 (stability mechanics, section 14), D20 (companion files, section 13) and D21 (normalized values, section 7).
- The fifteen field-guide proposals as specified, and the amendment of plan section 8.2 that F3 implies.
- The public usage summary (section 6.14).
- The tags and chapters options (section 4.3).
- The Tokio path convenience (section 9.2). Tokio's `fs` feature was approved through GS.1 on 2026-11-22.
- The usage scenarios (section 15), and the revisions they made (section 15.12).
- The revisions of the first review, below, with the three choices that the maintainer made at it.
- The revisions of the second review, below, with the three choices that the maintainer made at it, and the plan amendments of revision 35 that they need.
- The revisions of the third review, below, with the three choices that the maintainer made at it, and the plan amendments of revision 36 that they need.
- The revisions of the fourth review, below, with the three choices that the maintainer made at it, and the plan amendments of revision 37 that they need.
- The revisions of the fifth review, below, with the choice that the maintainer made at it, and the plan amendments of revision 38 that they need.
- The names that the fifth review added:
  - completeness: `Completeness::detection()` and `DetectionStatus`;
  - details: `IsoBaseMediaDetails::track()`, and `IsoBaseMediaTrackDetails` with `first_sample_description_index()`.
- The names that the fourth review added, after G2.1:
  - completeness: `Part::Detection`;
  - codecs: `CodecInformation::has_every_candidate()`;
  - documents: `Document::serialize_results`, and `UnderivableOutcome` with `with_outcome()`;
  - paths: `RawPathEncoding`, and the members `input_lossy`, `input_raw`, `path_lossy` and `path_raw` with the encodings `unix_bytes` and `windows_wide`;
  - lookup: `SourceIdentityToken::new()` and `as_bytes()`.

**After G2.2.** Writing the CLI contract (plan Phase 2, task 4) found that a partial report could not name why a source failure left its parts incomplete, since no reason said that a source failed. On 2026-11-23 the maintainer chose to add `ReasonKind::SourceFailed`, with `PartReason::source_identifier()` naming the source (section 5.5). A new variant of an open set is compatible, so the approval stands. The sixth review amended the approved specification further, below; the joint review of G2.3 confirms those amendments. Its new names are `Confidence::value()`, `SourceOffset` with `source_identifier()`, `offset()` and `logical_offset()`, `LimitRecord::first_reason()` and `omitted_reasons()`, and `TagValue::as_str()`. It removes `DocumentEntry::index()` and the index argument of the three entry constructors, and changes the return types of `UnderivableOutcome::with_outcome()`, of the three track accessors of section 11.4 and of the two endpoints of `DeclarationRange`. The seventh review adds `CheckState::Outranked`, `UnrecognizedKind` and the two Serde traits of a standalone `Chapter` and `Tag`. It changes the return type of `Size::new()` to `Option<Size>`, the catch-alls of the enums that carry data and of the typed details, which now keep their members, and the meaning of `primary_sequence_parameter_set()`, which a sole candidate no longer establishes. The eighth review adds `Completeness::headers()` with `HeadersStatus`, and `LimitRecord::omitted_references()`. It names `UnrecognizedKind` and `UnrecognizedDetails` among the types without a serialized form of their own, and changes the doc comments of the two positional read methods, whose signatures stay. The ninth review gives `UnrecognizedValue`, `UnrecognizedKind` and `UnrecognizedDetails` the type parameter `Owner`, adds `UnrecognizedValue` to the types without a serialized form of their own, widens `SourceIdentifier` to a `u64`, and narrows `with_outcome()` to the outcomes that this version knows.

**G3.1, I/O architecture:** approved by the maintainer on 2026-11-27 for revision 72 of the plan (`2de60bf`), after the I/O spike's two reviews (its README, section 6; plan Phase 3, task 6, deleted the spike on 2026-11-29, and the development log keeps its results). It confirms D15, the async surface of section 9 with both runtime modules enabled together, and that the block cache and the forward-only window keep the promise of repeated requests of section 9.3: a pending request is held by the future that made it, and a source reused after a dropped probe answers the new request. It also confirms D9, the forward-only window that `probe_stream` and the `RangeUnavailable` reason rely on, and D8 and D17, which are internal to the library. It changes nothing in this specification.

**After G3.1, plan Phase 3, task 10.** On 2026-11-30 the maintainer chose to add the 18 speakers of a WAVEFORMATEXTENSIBLE channel mask to `Speaker`, from `FrontLeft` to `TopBackRight`, with the positions that a mask gives (section 6.6). A new variant of an open set is compatible, so the approvals stand, and G3.6 confirms the addition with the rest of the phase. The maintainer's review of that task, the same day, scoped the guarantee of `MediaType`'s rustdoc: a report's media type, which the library infers, is one that the IANA registry holds or an approved specification names, while an attachment's is the one that its file declares, whatever names RFC 6838 section 4.2 allows, registered or not (field guide section 3.9). No signature changed.

**G3.4.** On 2026-11-30 the maintainer approved the in-house decoders of D22 and chose the default of the legacy text encoding, `TextEncoding::Windows1252`, which section 4.3 left to the gate. The option keeps its type, so a caller can name an encoding that no in-house decoder reads; text that needs such an encoding, or whose bytes its decoder refuses, keeps its bytes in the typed details with a diagnostic, as does text whose declared encoding no in-house decoder reads, which no guess replaces. No signature changed. Plan Phase 3, task 12, then added the option's setter `Prober::with_legacy_text_encoding` and its getter `Prober::legacy_text_encoding`, and `UndecodedText` (section 11.3) with its twin in `downstream/`, and moved `TextEncoding` and `EncodingName` from the subtitle module to a text module of their own, whose public paths stay `model::TextEncoding` and `model::EncodingName`. The additions are compatible, and G3.6 confirms them with the rest of the phase.

**The review of plan Phase 3, task 12.** On 2026-11-30 the maintainer's review of the task found that a caller could not name an encoding that no in-house decoder reads, since `EncodingName` had no public constructor: `EncodingName::new` is public in every build now (section 4.3). Reading refuses an `UndecodedText` whose bytes its encoding decodes (section 11.3). The maintainer chose that a byte-order mark is looked for only among the encodings that a field allows and that no decoder drops one, which the review found dropped twice, and that each format pairs an undecoded text with a locator of its own (section 11.3). The additions are compatible, and G3.6 confirms them with the rest of the phase.

**Plan Phase 3, task 13.** On 2026-12-01 the maintainer chose that the recording that every format's walk needs, which the toy walker held, moves into the library's shared modules: what a walk records of its parts builds the statuses, the reasons and the record of section 5.3, a source failure names the source that failed in every part that it stopped (section 5.5), the headers status follows the streams' header states, as section 5.3 has the library set it, and each diagnostic names its source (section 6.13). The maintainer also chose that each part, state and ending that no probe of this build reaches joins with the task that first reaches it, among them `ErrorKind::FeatureDisabled` and `ErrorKind::UnsupportedFormat` (section 5.1) and the header states other than `Identified` (section 5.4). No signature, type or serialized form changed.

**The review of plan Phase 3, task 13.** On 2026-12-01 the maintainer's review of the task found that the shared recording could build a completeness or a record that reading refuses, and each case now follows the rules of section 5.3 as written: a reason recorded before the stream inventory is kept in `reasons()` once the walk reaches the inventory, where the review read it left out beside its first reason; a limit is paired in `first_stopped()` only with a part that the walk finds; a cause is recorded once whatever its detail, and a first reason carries no detail; a source failure names only the parts that it cut short, with the source that failed (section 5.5); and a probe that detection ended pairs with `Part::Detection` the limits that its causes name and no other, and counts its diagnostics, where the review read the diagnostics limit paired with detection. The error of a walk stopped before the inventory names the cause that ended the walk (section 10.1). Each diagnostic still names its source (section 6.13); as the maintainer chose at the review, the library keeps the source once for a walk's diagnostics rather than with each, so the working memory that a diagnostic takes is as it was. No signature, type or serialized form changed.

**The second review of plan Phase 3, task 13.** On 2026-12-01 the maintainer's second review of the task found nine issues. Three let the shared recording build a record that reading refuses, and each now follows section 5.3 as written: a limit that stopped detection is paired in `first_stopped()` with `Part::Detection` whatever the order in which an event named the parts that it stopped, since detection comes first; a limit that only one activity charges is recorded only against a part of that activity (section 4.5); and a probe that detection ended pairs with detection each limit that a check's cause names, the error's `reason()` and its candidates' causes. After the first review this section had said that only the limit of the first reason was paired, which section 5.3 does not allow beside a later candidate whose cause names a limit. A source failure while detection reads keeps the limits that detection exhausted and the diagnostics that it counted before the failure (section 10.2). A reason's `detail()` is held only where a limit pays for it, as section 5.5 keeps it within the retained-data limit: no copy is held beside the one that the report keeps, a reason that the list cannot keep holds none, and an error's `reason()` holds none, as an error keeps its reason at a fixed size (plan section 7.5). A reason before the stream inventory waits with its text in the working memory, and a text that the working memory cannot hold is left out, with `WorkingMemory` exhausted and no part stopped, as a path that the retained data cannot hold is left out of its entry (section 6.15); section 5.3 now says so. No signature, type or serialized form changed.

**The third review of plan Phase 3, task 13.** On 2026-12-01 the maintainer's third review of the task found six issues. Three let the shared recording build a record that reading refuses, and each now follows section 5.3 as written: a reason that the report's list cannot keep marks the limit that refused it exhausted as the omission becomes final, so that a record built without the report's completeness counts it beside that limit too; `Diagnostics` is never recorded as stopping a part, whatever part a reason names; and a cause ends a walk only where it strikes one of the parts that it names, so the `reason()` of an error of kind `NoStreamInventory` names a limit that its record pairs with a part (section 10.1). A reason's text that the allocator refuses once the retained data's charge fit leaves the reason out beside `WorkingMemory`, which names an allocator's refusal (plan section 7.5), rather than `RetainedData`. A source failure while detection reads keeps what detection recorded before it: the cause of an earlier check that a limit stopped stays the first reason of detection, with its limit paired with `Part::Detection`; section 5.3 now says so. And a walk that ends before the stream inventory frees the texts of its reasons as it ends, since its error keeps no list, so that they no longer take the working memory that its diagnostics need. No signature, type or serialized form changed.

**The fourth review of plan Phase 3, task 13.** On 2026-12-01 the maintainer's fourth review of the task found five issues. Section 5.3 gave the first reason of detection, where the source fails while detection reads, to an earlier check only where a limit had stopped it; the recording keeps the earliest check's cause whatever it is, and section 5.3 now says so, with `SourceFailed` first only where no check recorded a cause. Two of the others concern memory: the text of a reason that waits for the stream inventory is optional memory (plan section 7.5, "Optional memory gives way"), which takes back a cache's optional blocks before it is left out, so that a larger cache never keeps less of a reason's detail, and which a buffer that the walk requires takes back, the one recorded last first, before it ends the walk, each text left out so beside `WorkingMemory` exhausted and no part stopped, as before. The last two, a test hook of the library and a diagram of `docs/design/limits.md`, change nothing here. No signature, type or serialized form changed.

**Plan Phase 3, task 14.** On 2026-12-01 the `zlib` feature of section 3.1 joined the library with its inflater, `miniz_oxide`, and the decompressed output of section 4.5 counts its output exactly. The toy format reaches the two outcomes of a build without the feature that sections 5.1 and 5.4 tell apart, as the maintainer chose before the task: a file whose stream inventory compressed declarations hold ends with `ErrorKind::FeatureDisabled`, whose `reason()` is `FeatureDisabled` naming `Zlib`, and a stream whose header only an inflate could read has the state `CompressionUnavailable` with that reason, which `reasons()` keeps with the stream against `Part::Headers`. The error of a disabled feature is a stop before the stream inventory, so it carries what one carries, the observations and the offset where reading stopped, as the endings table of section 5.1 now says; reading took such a record already. No signature, type or serialized form changed.

**The review of plan Phase 3, task 14.** On 2026-12-01 the maintainer's review of the task found nine issues. One let a report break section 6.2's rule that what it names exists in it: where the list of streams is refused, the reason that `reasons()` kept for a stream's headers named a stream of a report of none, beside headers complete, since no stream's state is unfinished. As the maintainer chose at the review, such reasons are forgotten with the list and counted in `omitted_reasons()`, beside the limit that refused it, as section 5.3 allows: a reason omitted stands beside the first reason of discovery, which that limit stopped. A diagnostic of such a stream keeps its source and its offset without the stream, as before. And the decompressed output of section 4.5 no longer names its limit for a stream that ends with exactly the output allowed and needs only more input. The other issues concern the inflater, the toy walker, the measured peak and the tests; none changed a signature, a type or a serialized form.

**The second review of plan Phase 3, task 14.** On 2026-12-01 the maintainer's second review of the task found twelve issues. Three bear on this specification. The error record of section 5.1 could name a stream before the stream inventory, which section 6.2 refuses, since the observations of such an error hold no stream: a reason of a stream recorded then now stands against its part alone, as the maintainer chose. The count of `omitted_reasons()` of section 5.3 could count one reason twice where the working memory could not store it and its caller recorded it again: a walk records each stream's reason once, as its header state takes it, as the maintainer chose. And the decompressed output of section 4.5 now names its limit wherever the inflate holds output to write, which a step that took the last byte of its input left unnamed, and nothing is decompressed beyond the limit. The others concern the toy walker, the measured peak, the test kit's example and the design documents; none changed a signature, a type or a serialized form.

**The third review of plan Phase 3, task 14.** On 2026-12-01 the maintainer's third review of the task found six issues. Two bear on this specification. A report could break section 6.2's rule that what it names exists in it, the other way round: a reason of a stream's headers recorded before the stream inventory, which the second review's fix kept without its stream, outlived a list of streams that the report could not keep, beside headers complete, which section 5.3 refuses. As the maintainer chose, such a reason keeps its stream until the record of a walk that stops before the inventory, whose observations hold no stream, so a report lists it with its stream and forgets it with a refused list. And `omitted_reasons()` of section 5.3 counts a reason of a further stream that the retained data cannot list beside the retained data alone, where the working memory was marked exhausted too. The work units of section 4.5 now count each declaration of the toy format's compressed declarations, as the maintainer chose, as plan section 7.5 counts each table entry visited. The others concern the toy walker's reads, the recorder's work and `docs/design/limits.md`; none changed a signature, a type or a serialized form.

**The approval of plan revision 114.** On 2026-12-01 the maintainer approved revision 114 for plan Phase 3, task 15, and found one issue, which bears on this specification. A report could break the rule of section 5.4 that the reason of a known header state is kept with the stream, is the first reason of the headers, or was counted among the omitted reasons: two streams whose headers fell short for one cause before the stream inventory gave a report that listed both streams and the first stream's reason alone, beside no reason counted, which reading refuses, where the same reasons recorded past the inventory read back. As the approval asked, the JSON contract stands: a report keeps each stream's reason in `reasons()` within the retained-data limit, in the order recorded, and counts in `omitted_reasons()` each that a limit refused, and an error that ends before the inventory keeps its fixed-size record, whose first reason names no stream. No signature, type or serialized form changed.

**The first review.** On 2026-11-22 the maintainer's review held back the approval on 21 findings. Each was checked against the plan, the field guide and the stored sources, and each one holds. The specification changed as follows:

| Finding | Change | Sections |
|---|---|---|
| A dropped probe left its pending request with a source that a second probe could reuse, which could copy bytes from the wrong offset | The repeated-request promise holds within one probe. A source that outlives a probe keeps the range of its request in flight, as the scenario now does. A spike test drops a probe while its request is pending and reuses the source. | 9.3, 15.7 |
| One scheme and a list of protected parts could not tell a clear sample description from an encrypted one on the same track (F22) | `Protection` lists its declarations, each with its scheme and scope; a sample-description scope names the description's index | 6.3 |
| One rejected candidate beside one that could not be checked matched neither error | That case is `FormatNotDetermined`, with the candidates that were not rejected and why each could not be checked | 5.1 |
| A valid FLV file that ends after its header would have been `NoStreamInventory` | An observed end of input reaches an observed format's inventory where its entry says so; a limit that stops at the same byte does not | 5.2 |
| No header state fit an input that ends before the first header field | `NotFoundWithinBudget` takes truncated input as its reason, as plan section 7.4 says | 5.4 |
| The attachments option and the cover-art option promised different things for the same picture | The options split the attachments by role, and the section status covers the requested roles (the maintainer's choice) | 4.3 |
| Tokio's `detect_file` went through `probe_reader` | It goes through `detect_reader`, with the file-name hint | 9.2 |
| The async resolver could return only a blocking source, and one option served both kinds of entry point | Each kind of entry point has its option. The async resolver returns a boxed future of an `AsyncResolution`, whose source is async (the maintainer's choice). | 13 |
| `limit_reached()` named no limit | `limit_reached(limit)` | 13 |
| The mastering display needed every primary and both coordinates | Each primary and each coordinate is optional | 6.5 |
| One provenance could not describe color components from two sources | Each component has its provenance | 6.5 |
| A metadata key's bytes could not survive as `&str` | `TagName::bytes()` keeps them | 6.9 |
| A truncated parameter set could not be represented | Each field of a parameter set is optional, and the set that supplied the normalized fields is named. Section 11.2 states the rule for every detail. | 11.2, 11.5, 15.10 |
| The EBML versions did not follow the stored-default convention | `Option<&StoredValue<u64>>`, as for `TimestampScale` | 11.4 |
| Raw 64-bit values and floating-point bit patterns had no exact wire form | Detail integers of 64 bits and the two omitted counts are decimal strings, and floating-point bits are hexadecimal (the maintainer's choice) | 12 |
| An instant after year 9999 had no RFC 3339 form | `UtcTime` holds years 0 to 9999. A stated instant outside them is absent, with a diagnostic, and its raw timestamp stays in the details. | 6.1, 7 |
| Errors exposed no offsets, although the wire contract has twins for them | `offset()` and `logical_offset()` on `Error` and so on `ErrorRecord` | 10.1 |
| A path that was not lossy has no raw form, so it could not be rebuilt | `to_native()` rebuilds it from the display string | 6.15 |
| A document read back had no getters | Getters for the document and each entry; nested records carry the document's version, which reading checks. The spike showed that the constructors `report`, `detection` and `error` would clash with the getters, so they are `from_report`, `from_detection` and `from_error`. | 12, 15.6 |
| The directory scenario started one thread per file | A fixed number of workers | 15.9 |
| The async scenario turned a missing file into an empty object | It returns the file's error | 15.7 |

**The second review.** Later on 2026-11-22 the maintainer's review of the revision held back the approval on 14 findings. Each was checked against the plan, the field guide, RFC 9559, ITU-T H.264 and Tokio's documentation, and each one holds. The run of section 15.6 through `jq` failed as the review said. The specification changed as follows:

| Finding | Change | Sections |
|---|---|---|
| A sample description that the probe never read, or whose declaration it could not keep, was labeled clear, and a declaration read as if every sample were encrypted | Absence of `Protection` is proof, and a description is `Clear`, `Declared` or `Unknown`. A declaration establishes a mechanism, not that every byte is encrypted (the maintainer's choice). | 6.3 |
| With `WithData` and a retained-payload limit of zero, a section without any payload was still complete | A requested payload that a limit stopped leaves the section incomplete, with the limit named | 4.3, 6.10 |
| On a forward-only source, the data of a skipped attachment cannot go unread | It is never kept; on such a source it is read and discarded, and those bytes count toward `BytesRead` | 4.3 |
| A header-only FLV file read through `probe_bytes` needed a further read that a known length makes unnecessary | A known length establishes the end; only a source of unknown length needs the read that returns no bytes | 5.2 |
| An unproven first-sample description whose candidates name different codecs had no representation | `codec()` returns `Option<&Codec>`, and `candidate_codecs()` lists the candidates (the maintainer's choice); the third review made them `candidates()` | 6.4 |
| A header under a compression that the library cannot undo had no header state | `Identified` with `UnsupportedCompression`, final like `PendingParser` | 5.4 |
| Matroska's "next encoding" scope fitted none of the scopes | `ProtectionScope::EncodingSettings` with `has_next_encoding()` and `encoding_order()`, and `Other` for a scope this version does not know | 6.3 |
| Nothing said which parameter set is primary when several disagree | The set that the first picture activates (ITU-T H.264 7.4.1.2.1), or none; no set is chosen by its position | 11.5 |
| An exact value of a chapter named no chapter | The three detail entries have `owner()`, an `EntityLocation` that now has a kind | 6.9, 11.3 |
| A resolver shared by concurrent probes could not tell their companions apart, and the built-in resolver had no root for a reader or bytes | `CompanionRequest::primary_path()`, a resolver per probe for other context, and the built-in resolver declines when the input has no folder | 13 |
| The plan put an expected companion in the source table when lookup is off; this specification did not | External reference only; plan section 8.3 is amended to match section 7.7 (the maintainer's choice) | 6.12, 13 |
| Dropping an async probe was said to cancel it, while Tokio's blocking pool keeps running a file operation | What stops and what runs to its end are stated | 9.1 |
| A document could hold a usage error beside results | `Document::from_results` and `Document::from_usage_error`, with no `push`. Reading refuses such a document, and an entry without exactly one record. The usage error is the object of plan section 8.9. | 12, 15.6 |
| The JSON scenario wrote its summaries after the document on standard output, and read a detection entry as one from a newer version | Summaries go to standard error, and detection entries have their own arm | 15.6 |

**The third review.** Later on 2026-11-22 the maintainer's review of revision `ed2f78a` held back the approval on 12 findings. Each was checked against the plan, the field guide, RFC 9559, ITU-T H.264, the committed description of ISO/IEC 14496-15 and the W3C ISO BMFF byte stream format, and each one holds. The spike's display of an unresolved codec paired identifiers with candidates by position, as the review said. The specification changed as follows:

| Finding | Change | Sections |
|---|---|---|
| One entry for every declared sample description could exceed the retained-data limit | The list is sparse and bounded. `sample_description_count()` gives the declared count, and `sample_description_state(index)` tells an unknown index from one outside it. | 6.3 |
| For `avc3`, sets read from the record can all agree while the first sample carries another | Agreement counts only once the probe has every candidate: the record of a binding that keeps sets out of the samples, or the first access unit up to its first slice. Agreeing sets give their common fields without naming a primary set. | 11.5 |
| Every `ContentEncoding` gave protection declarations, compression included | Only an encryption with a nonzero `ContentEncAlgo` declares protection, as field guide section 4.1 says | 6.3 |
| A clear configuration beside protected packets was always `Parsed` | The header status is the parser's outcome, and protection is reported separately | 5.4 |
| A seekable source skipped all attachment data, so a picture without declared dimensions could not get them | The image header is read within the per-stream header limit (the maintainer's choice); the rest is skipped | 4.3, 4.5 |
| The unresolved-codec rule read as covering an initialization segment, for which the plan picks the first declared description | The three cases of plan Phase 6, task 7 are stated; only an observed use with an unproven first sample leaves fields unresolved | 6.4 |
| A flat list of identifiers could not be paired with the candidates, and two unknown codecs merged into one | `CodecCandidate` keeps each description's index, codec and identifiers. Two unknown codecs name one codec only when their identifiers match. | 6.4, 15 |
| Empty target lists of a tag set cut short read as the whole file | `TagSet::target_scope()`, and the whole-file lookups take only an established `WholeFile` (the maintainer's choice) | 6.9, 15.4 |
| A track entry cut short forced a choice between an unread flag and its default | Every defaulted detail element is `Option<&StoredValue<…>>`, absent until its omission is established | 11.2, 11.4, 15.10 |
| Reading accepted an entry whose outcome its record did not warrant | Reading derives the outcome where this version can, and fails on a mismatch | 12 |
| A VobSub index without a path had no stem for its companion | The stem comes from the path or the file-name hint; with neither, no request is made, and the companion is listed without a name (the maintainer's choice) | 6.12, 13 |
| Two companions declined for different reasons could not be told apart | `SourceEntry::reason()`, and `PartReason::source_identifier()` names the entry | 5.3, 6.15, 13 |

The review also noted that the spike's document was not in the wire form of section 12. It now is, for every member it writes, and its tests read that form back (section 12).

**The fourth review.** Later on 2026-11-22 the maintainer's review of revision `dbeec40` approved G2.1, answered G2.3's open question with the writer of section 12, and held back G2.2 and G2.3 on nine findings. Each was checked against the plan, Serde's documentation and the spike. Each one holds, and the spike reproduced the four problems of the document that its tests had missed. While revising, `from_report` turned out to share the flaw of `from_detection`: a report whose statuses include one from a newer version got `partial`, which a newer reader may reject. The specification changed as follows:

| Finding | Change | Sections |
|---|---|---|
| A probe that read two sample descriptions and stopped before the first fragment took the fallback of an initialization segment, and agreement could count a description that the probe never read | The fallback needs a track proven to have no sample. A stopped probe leaves the selection unresolved, `has_every_candidate()` says whether a candidate is missing, and the candidates name a codec only when none is | 6.4 |
| A header whose bytes had left the window of a forward-only source had no reason in its state | `NotFoundWithinBudget` and `PartiallyParsedForLackOfBytes` take `RangeUnavailable` | 5.4 |
| A limit that stopped detection had no part to be recorded against | `Part::Detection` (the maintainer's choice), shown for a read limit of zero and printed by the scan | 5.1, 5.3, 15.9 |
| A custom resolver had no way to build an identity token, and no rule said when two tokens are one source | `SourceIdentityToken::new(bytes)`; equal bytes are one source, which becomes an alias | 13 |
| `from_detection` turned a detection outcome of a newer version into `error` | `from_report` and `from_detection` refuse an outcome that this version cannot derive, and `UnderivableOutcome::with_outcome()` takes a recorded one (the maintainer's choice) | 12 |
| The tag example skipped editions and attachments, and called an unmatched identifier absent from the file | All four lists are printed, and an unmatched identifier is unresolved in this report, as `Unmatched` now says | 6.9, 15.4 |
| A document rebuilt from entries of version 1.1 wrote a 1.0 document around 1.1 records, and reading checked only the first record of an entry | A document gives every nested record its version, in `from_results` and in the writer, and reading checks every record | 12 |
| The spike wrote an input as an object, and its reader refused the string of plan section 8.9 | An input is its display string; a lossy one has `input_lossy` and `input_raw` beside it. The tests read the plan's entries and a lossy input back. | 6.15, 12 |
| An identifier of the typed details narrower than 64 bits met both the rule for identifiers and the rule for integers | Identifiers are strings at every width, and that rule comes first; a test keeps a 32-bit `track_ID` in an error's observations | 12 |

**The fifth review.** Later on 2026-11-22 the maintainer's review of revision `69f83bb` held back G2.2 on three findings. It confirmed the two caveats of the fourth revision, the 32-bit identifier and the refused report, and carried three findings and a smaller one into the joint review of G2.3. Each was checked against the plan, ISO/IEC 14496-12:2015 and the spike, and each one holds. Tests written first failed on the partial report, read and rebuilt by either writer, and on the raw data `"gg"`. The scenario exited 0 with a catalog that is not UTF-8. While revising, two more turned up: `HeaderStatus::identification()` returned a stored enum by value as well, and the spike's reading of hexadecimal data took a leading `+` and uppercase digits. The specification changed as follows:

| Finding | Change | Sections |
|---|---|---|
| The completeness table returned its statuses by value, while rule 7 and the spike borrow a stored enum | Every status getter returns a reference, and so does `HeaderStatus::identification()`; a spike test fixes the types | 5.3, 5.4 |
| A limit could stop one candidate's check while another validated, and the text said that only an error names `Part::Detection` | The report is incomplete: `Completeness::detection()` is `Incomplete`, a reason names the limit against `Part::Detection`, and the record names detection as the part stopped first (the maintainer's choice) | 5.1, 5.3 |
| A first sample known to use a description that the probe could not keep fitted none of the three cases | The codec is absent, no other description is a candidate, `has_every_candidate()` is false, and `IsoBaseMediaTrackDetails::first_sample_description_index()` keeps the index | 6.4 |
| A document of version 1.0 accepted an error record whose partial report was of version 2.0, and a rebuilt document kept a partial report of version 1.1 with either writer | The partial report is a nested root record too: the writers give it the document's version, and reading checks it | 12 |
| The JSON scenario panicked when standard output failed at its last byte | The line break and the flush go through the locked output and return their errors | 12, 15.6 |
| Reading took the `unix_bytes` data `"gg"`, which `to_native()` then could not rebuild on its own platform | The data of a known encoding is whole units of lowercase hexadecimal digits, or the input is malformed. A foreign path and the data of a newer encoding are kept. | 6.15, 12 |
| A catalog that could not be read was treated as missing | Only a missing catalog is skipped, and any other failure to read it is returned | 15.6 |

The review raised the last four under G2.3. Three of them carry into the joint review of tasks 4 and 5: the last-byte failure is a test of the CLI contract, and the partial report's version and the raw data are rules of the JSON contract (plan sections 8.8 and 8.9).

**The sixth review.** On 2026-11-23 the maintainer's review of revision 39 (`5447dea`) found cases in the approved specification where two implementations could report differently, and held G2.3 open. It raised eight findings under G2.2 and seven under G2.3, and named two evidence gaps for task 5. Each was checked against the plan, RFC 9559, ITU-T H.264, futures-io's and Serde's documentation and the spike, and each one holds. Tests written first reproduced every archive case of the review: the three labels accepted beside a known shortfall, a report labeled `error`, the path `other`, a tree of 61 tags that serde_json's default limit refused in a document, a bare report of version 2.0, a bare error record with a partial report of version 2.0, a zero denominator and an unread twin. The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The specification changed as follows:

| Finding | Change | Sections |
|---|---|---|
| A header read that a source failure interrupted after its first field had no state | The two byte-shortage states take `SourceFailed` in an error's partial report, and so does `NotAttempted`; `reasons()` names the stream and the source | 5.4, 5.5 |
| A full budget could drop the only reason of an incomplete part, and the diagnostic that names an unchecked candidate | The record keeps the first reason of each part and counts the reasons not kept; reasons, their text and diagnostics are kept within their limits, and the CLI falls back to the record (the maintainer's choice) | 5.3 |
| Two validated candidates could tie, and a check that needs bytes outside a forward-only prefix had no completeness result | Candidates are ranked by confidence, the format hint, the file-name hint and the inventory's order, checked in that rank, and the first that validates is used; a candidate ranked ahead that a limit or an unavailable range left unchecked makes detection incomplete (the maintainer's choice) | 5.1, 5.3, 8 |
| A track proven to have no sample could have lost its fallback description | The codec and its fields are absent, `has_every_candidate()` is false, and the details still label the fallback, so three cases without a codec read apart | 6.4 |
| A slice header alone was taken to establish the primary sequence parameter set | The chain from `pic_parameter_set_id` through the picture parameter set, or the buffering-period SEI message, must be followed; a missing link establishes nothing | 11.5 |
| A detection's confidence could not be read | `Confidence::value() -> u8` and `Display`; a number in JSON | 3.3, 8 |
| A Matroska track entry cut short before `CodecID` still had to return one | `codec_identifier()`, `track_number()` and `track_unique_identifier()` are optional | 11.4, 15.10 |
| A declaration range's offsets named no source | Each endpoint is a `SourceOffset` with its source, its offset and its logical offset, and the two can lie in different sources | 3.2, 6.3, 12 |
| The blanket implementation for `&mut Source` omitted its `Unpin` bound | `&mut Source` and `Box<Source>` need `Unpin`; `Pin<Pointer>` serves a source that is not, as futures-io does | 9.1, 9.3 |
| A reader accepted `ok`, `partial` and `error` for a report with a known shortfall beside a newer status | An unfamiliar status suspends only the decision that depends on it: a known shortfall gives `partial`, and a report never allows `error` | 12 |
| A display string and raw bytes that spell different paths read back, and so did a flag of `false` | The three members describe one path: the data is not valid Unicode and decodes to the display, and the flag is only `true` | 6.15, 12 |
| An index could pass the exact range, overflow a 32-bit `usize`, or repeat | The index is the entry's position, which the document writes and reading checks; the constructors lose their index (the maintainer's choice) | 12, 15.6 |
| Each level of a tree took two levels of JSON, so serde_json's default limit refused a document of 61 tag levels | Chapters and tags are flat arrays with a parent position on each node (the maintainer's choice), and no operation on a tree recurses on its depth | 3.3, 6.8, 6.9, 12 |
| The wire form of an enum that carries data was not specified | A map of `kind` and the member named after the kind; an unknown kind keeps its name and its payload is ignored | 6.9, 12 |
| The number rule had no place for an identifier that is text | A textual identifier stays its own text | 6.8, 12 |
| `PortablePath` was promised both traits and given a form only inside its parent | It is named, with `DocumentEntry`, as a type that its parent writes and that implements neither trait | 3.3, 6.15, 12 |
| Evidence gap: a bare error record's partial report and version precedence | A bare error record checks its partial report's version; the version error comes before any other failure in each root record, and task 5 shows the neutral form that reads it first wherever it stands | 12 |
| Evidence gap: a zero denominator read back, and a valid twin read as absent | `Rational` reads back only in the form `Rational::new` gives; a twin is read, each form only in its own range | 12 |

**Found while revising the sixth review:**

- **An entry that its own reader refuses.** `with_outcome()` could label a report `error`, which the stricter reading refuses. It now returns a `Result` and refuses an outcome that the record rules out.
- **Recursion on a tree.** The derived `Drop`, `Clone`, `PartialEq`, `Hash` and `Debug` of a chapter or tag recurse on its depth. A probe with a raised nesting limit could already build a tree too deep for them, and the flat form lets any document hold one. They walk the tree with an explicit stack now, as plan section 7.6 requires of input-driven work; the spike drops and clones a chain of 200,000 tags.
- **The other mandatory elements of a track entry.** `TrackNumber` and `TrackUID` can be cut off as `CodecID` can, so they are optional too.
- **A boxed async source.** The blocking trait had `Box<Source>` and the async one did not; it has it now.
- **The stub's `IntegerValue::to_i64()`** could not return `i64::MIN`, which the twin's test found.
- **The order of members.** `serde_json::Value` orders a map's members by name, so a test built with it puts `generator` before `schema_version`. The stub decodes members in that order, so only the neutral form of task 5 can show the version error first for every order.

**The seventh review.** On 2026-11-23 the maintainer's review of revision 40 (`0902e26`) raised seven findings under G2.2 and seven under G2.3. Each was checked against the plan, ITU-T H.264 7.4.1.2.1, the documentation of `Iterator::enumerate` and Serde, RFC 7493 and the spike, and each one holds. Tests written first reproduced the four cases of the review that the stub can show:

- `is_complete()` true, and `Display` "complete", for tags marked `Incomplete` with an empty list and the tags reason in the record;
- a kind of a newer version refused because a member that a known kind names held a number;
- `integer` beside `integer_exact: null`, and `text` beside `boolean: null`, both accepted;
- `omitted_reasons` read and written as a number.

The rest were confirmed by reading: `Tag` and `Chapter` derive neither trait, and on a 32-bit target `enumerate` panics or wraps at 2^32 entries, as its documentation says. This machine has no 32-bit target, so a unit test starts the writer's count near each boundary instead. The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The specification changed as follows:

| Finding | Change | Sections |
|---|---|---|
| `is_complete()` could say true for a part that fell short while `reasons()` was empty, and a document entry of the same report said `partial` | `is_complete()` reads the statuses, the header states and the record, never `reasons()`; `Display`, the quick start and the entry's outcome use the same test | 5.3, 12 |
| A candidate ranked behind the validated one had no truthful state | `CheckState::Outranked`: its check never ran because one ranked ahead validated; it leaves detection complete | 5.1, 10.1 |
| `FormatNotDetermined` had to report an end of input or a limit, although an ambiguous result can have neither | Insufficient data names the end or the limit; an ambiguous result gives each candidate its own cause, and the error's `reason()` is absent. A limit that ends detection gives an error from `probe_*` and an `InsufficientData` result from `detect_*` | 5.1, 5.3 |
| Detection, interrupted headers and a resolver's decline text promised reasons beyond the retention budget | Each site says what survives: the status, the first reason of each part and a stream's header reason always; `reasons()`, detail text and diagnostics within their limits | 5.3, 5.4, 6.15, 13 |
| A sole H.264 set could contradict the first picture, and one was named primary with no picture at all | Only an observed chain establishes the primary set; a sole candidate gives its values by agreement; a link that names a set no candidate has is a damaged stream, `Malformed` with `DamagedStructure` (the maintainer's choice) | 5.4, 11.5 |
| A companion refused by the request limit before the resolver, and a stem that fails validation, had no reporting rule | The refused request gets no source identifier and no entry, an external reference with its name, and `CompanionLimited` without a source; a stem that fails validation is a name that cannot be built, never `Declined` | 6.12, 13 |
| `Size::new` had no exact-range rule | `Size::new -> Option<Size>`, `None` beyond 2^53 − 1, and reading checks the same | 6.1, 12 |
| The writer counted positions in a `usize`, which overflows on a 32-bit target at 2^32 entries | Positions are a `u64` on every platform | 12 |
| `Tag` and `Chapter` had no serialized form, although only two exceptions were named | A standalone node is the flat array of its subtree, itself first and without a parent, with exactly one root (the maintainer's choice) | 3.3, 12 |
| An older version wrote back a newer kind without its payload, which the version that knows the kind then refused | The catch-all keeps the other members as written and writes them back unchanged, and so does `UnrecognizedDetails` (the maintainer's choice) | 1, 11.1, 12, 14 |
| Validating a tagged value depended on members other than the kind, and null counted as absent | The members are kept until the kind is known; a known kind reads its own and refuses another known kind's; null fails as malformed input in every member (the maintainer's choice), and a member named twice fails | 12 |
| `omitted_reasons` had no exact encoding | A decimal string, as the other two omitted counts are | 12 |
| The CLI could count a printed reason again as one not kept | It counts the reasons that remain unprinted | `cli.md` 8.4 |
| The reading rules said that only an error record warrants `error`, which a detection also does | The prohibition is scoped to a `MediaReport` | 12 |

**Found while revising the seventh review:**

- **The name check and Serde's `Visitor`.** The spike's reader of kept values implements `visit_str` and `visit_seq`, whose names Serde fixes. R32 exempts such names, so they joined the check's list of fixed names, with a test.
- **A fixture that contradicted itself.** The sixth review's full-budget test put a first reason of discovery beside a discovery status of `Complete`. It now marks discovery incomplete. A reason in the record still counts as a shortfall, so such a report is never complete.
- **A binary value written with null.** `BinaryValue` wrote `"data": null` for data that was not kept, which the rule of no null now refuses. It leaves the member out.
- **Null in the test fixtures.** The fixtures of the spike wrote null for absent members. They leave them out now.

**The eighth review.** On 2026-11-23 the maintainer's review of revision 41, staged on top of `0902e26`, raised twelve findings on this specification and four on `cli.md`. Each was checked against the plan, ITU-T H.264 7.4.1.2.1, 7.4.1.2.3 and D.2.2, Microsoft's rules for naming files, and the two spikes, and each one holds. Tests written first reproduced the four cases that the spikes can show:

- `is_complete()` true and an entry `ok` for a report whose one stream has a header state of a newer version, and also for one whose stream's state is `NotFoundWithinBudget`, since the stub never read the header states;
- `size_exact` of a binary tag value refused with "missing field size", and a size beyond 2^53 − 1 written as a number;
- an entry of the outcome `skipped` written back without its `skip_reason`, in the document read and in one rebuilt;
- `--bogus=value` named `--bogus`.

The rest were confirmed by reading. The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The specification changed as follows:

| Finding | Change | Sections |
|---|---|---|
| An unknown header state could still give `ok`: `Completeness` cannot see the streams, and the seventh review's table said it read the header states | `Completeness::headers()` keeps whether every header state is final; reading checks it against the known states, and beside a newer state it is the writer's verdict (the maintainer's choice) | 5.3, 5.4 |
| Rewriting an entry of a newer outcome lost its only payload | Such an entry keeps the members it does not read and writes them back, like a catch-all of an enum that carries data; a known outcome still drops them | 12, 14 |
| A binary tag's size, which is always present, had no twin | `size`, or `size_exact` beyond 2^53 − 1 | 12 |
| H.264 activation was resolved at the slice even for a buffering-period SEI message, and an unresolved SEI reference was not covered | Each link resolves at its activation point; an SEI reference without a set before the message, two chains that disagree, and a set whose content changes after activation are damaged streams | 11.5 |
| A check that the input's end cut short was complete by exclusion | It leaves detection incomplete with `TruncatedInput`, kept as detection's first reason, so `--strict` exits with 1 (the maintainer's choice) | 5.1, 5.3 |
| A companion found after the retained data was full needed storage that the record cannot hold | A reference that the limit cannot hold is not listed: the record counts it in `omitted_references()`, and the part that found it is incomplete with `RetainedData` named (the maintainer's choice) | 5.3, 6.12, 13 |
| An empty buffer could return 0 and look like an end | A read into an empty buffer returns 0 and says nothing; the library never makes one, so only a read of at least one byte establishes the end | 4.4, 9.3 |
| `UnrecognizedKind` had neither Serde trait, although section 3.3 promised them | It and `UnrecognizedDetails` join the types without a form of their own, since the enum's map writes them | 3.3, 11.1 |
| The tree scenarios recursed on the input's depth | They print with a stack of their own | 3.3, 15.4, 15.5 |
| The rules for a known kind without a value disagreed | Such a kind is its `kind` alone and needs no member; no member of another known kind may remain | 12 |
| "As written" promised more than the catch-all keeps | It keeps each member's value and the order of the members other than `kind`, which comes first; spelling is the writer's own | 12 |
| The pattern of a valid VobSub stem was undefined | One rule on every platform: valid Unicode, no control or reserved character, no trailing space or period, no Windows device name, and at most 255 bytes (the maintainer's choice) | 13 |

The four findings on the CLI contract are listed in `cli.md` section 13.

**Found while revising the eighth review:**

- **A claim of the seventh round that never landed.** The seventh review's table said that `is_complete()` reads the header states. Neither the specification nor the stub could: `Completeness` holds no stream, and the stub's test used a report of no streams. The headers status closes that gap.
- **The other catch-all.** The finding named `UnrecognizedKind`; `UnrecognizedDetails` had the same gap, and both are exceptions now.
- **The other unlisted references.** The finding named a companion refused by the request limit. With lookup off, or with a stem that fails validation, a companion is listed too, and so is every other kind of external reference. The rule of section 6.12 covers them all.
- **A minor version's new members.** Dropping an unknown member of a known struct while keeping a newer version is safe only for a member that a reader may lose. Section 14 now says so.
- **A test of member order.** `serde_json::Value` orders a map's members by name, so the spike's test of the order that an entry keeps is written as text.

**The ninth review.** On 2026-11-23 the maintainer's review of revision 42, staged on top of `0902e26`, raised fourteen findings on this specification and four on `cli.md`. Each was checked against the plan, RFC 9559 Table 21, ITU-T H.264 7.4.1 and 7.4.1.2.1, the Python tracker's discussion of DOS device names, the committed description of ISO/IEC 14496-15, the field guide and the two spikes, and each one holds. Tests written first reproduced the six cases that the spikes can show:

- an unknown `ChromaFormat` kind `text`, moved into `TagValue::Unrecognized`, written as `{"kind":"text"}`, which the tag reader refused for its missing `text`;
- a stream kind's catch-all holding `error`, given to `with_outcome` for a report, which built an entry of the outcome `error` whose document did not read back;
- an entry of the outcome `skipped`, rebuilt through `from_detection` and `with_outcome`, written without its `skip_reason`;
- a document rebuilt from version 1.1, of version 1.0, holding a record of version 1.1 in a member that its entry kept;
- a flat array of a root, a second root and a child of the first root, read and reordered, for tags and for chapters;
- an unknown option holding a newline and an escape, written to standard error unescaped by the CLI spike.

The rest were confirmed by reading. While the revision was under way, the maintainer stated a rule of their own: a property holds its last known good value. The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The specification changed as follows:

| Finding | Change | Sections |
|---|---|---|
| A catch-all's payload could move into another enum and write a value that its reader rejects | Each payload names its enum as a type parameter, so moving it does not compile; `UnrecognizedValue` has no serialized form of its own either (the maintainer's choice) | 1, 3.3, 11.1, 14 |
| Recovering an unknown outcome through `with_outcome` dropped its members | `with_outcome` takes only an outcome that this version knows; an entry of a newer outcome is forwarded as read | 12 |
| Rebuilding an entry of a newer outcome could mix versions | A minor version puts a root record only in `report`, `detection`, `error` and `partial_report`, never in a member that a catch-all keeps (the maintainer's choice) | 12, 14 |
| A companion lookup could need a source-table entry after the retained data was full | The probe reserves the entry before the call; a companion whose entry does not fit is refused, with `CompanionLimited` naming `RetainedData` | 13 |
| A custom resolver could open a source while `SourcesOpened` allowed none | The sources-opened limit is checked before the call too; a refused companion makes no request and is not counted as one | 13 |
| Source identifiers of 32 bits ran out before a request limit of 64 bits | `SourceIdentifier` wraps a `u64`, read in canonical decimal | 6.15, 12 |
| `NUL .backup` passed the stem rule and names a Windows device | The part before the first period is compared without its trailing spaces | 13 |
| An encoding under a "next" encryption lost its readable scope | Its type and scope are read and kept; only what its covered algorithm decides stays unknown | 6.3 |
| The H.264 content comparison did not say which bytes | The RBSP, without the NAL unit header and without emulation prevention bytes | 11.5 |
| Profile and level provenance could not tell the primary set from agreement | A table combines the provenance with `primary_sequence_parameter_set()`, and the record is the fallback whenever the sets establish no value, a disagreement included | 11.5 |
| The origin of a seekable reader was undefined | A seekable reader is the input from its byte 0; a forward-only reader starts where it stands and is left after exactly the bytes read from it (the maintainer's choice) | 4.1 |
| `bytes_needed()` could be a total or a remainder | The least length of the input from its start (the maintainer's choice) | 8 |
| The tree reader accepted arrays out of depth-first order | Reading takes depth-first order only, so a tree has one form | 12 |
| The Serde guarantee had three scopes | Section 3.3 holds the only list, of five types, and sections 3.1 and 12 refer to it | 3.1, 3.3, 12 |
| The maintainer's rule: a property holds its last known good value | A damaged or truncated structure of a newer version of a specification establishes no value, and the older one's stands; a suppression rule applies only to a newer value that reads | 6.9, 7 |

The four findings on the CLI contract are listed in `cli.md` section 13.

**Found while revising the ninth review:**

- **A payload read on its own.** Binding a payload to its enum by type is not enough while the payload can be read alone: a caller could read an `UnrecognizedValue<EntryOutcome>` from the text `error`. So `UnrecognizedValue` joins the types without a serialized form of their own, and the enums write their text, as a doc test shows that fails to compile.
- **The details catch-all.** The finding named the enums that carry data. `FormatDetails` and `CodecDetails` share `UnrecognizedDetails`, so a format's kind could become a codec's, and that payload is bound too.
- **A compression under a "next" encryption.** The old text made every such encoding leave `is_fully_examined()` false. A compression declares no protection whatever its algorithm, so only an encryption leaves the protection unknown.
- **Identifiers in canonical decimal.** The stub read a source identifier with Rust's integer parser, which takes `"+1"`; it now takes canonical decimal only, as the twins do.
- **The last known good value and RFC 9559.** The field guide said that the presence of `LanguageBCP47` suppresses `Language`. RFC 9559 ties that to the element being used, so a damaged `LanguageBCP47` now leaves `Language` in place. An older structure that covers less of the file, such as AVI's first-segment frame count beside OpenDML's total, is a different property and no fallback.

**The tenth review.** On 2026-11-23 the maintainer's review of revision 43, committed as `1fec2b5`, raised fifteen findings on this specification and four on `cli.md`. Each was checked against the sources below, and each one holds:

- the plan, the field guide and the two spikes;
- RFC 9559 5.1.4.1.31.3 and 5.1.4.1.31.4, with Table 21;
- the Matroska tags draft, sections 3 and 4.1;
- ITU-T H.264 7.3.2.1.1;
- the standard library's documentation of `std::os::windows::fs::MetadataExt`.

A test written first reproduced the one case that a spike can run: the CLI spike exited with 1 when a usage error could not be written to a closed standard error. Reading the stub confirmed three more:

- the tag lookups saw only the top level, and `tags_with_key` was missing;
- `SourceIdentifier` had neither `value()` nor `Display`;
- a codec that the input never named displayed as "unknown codec", a text that this specification never gave.

The rest were confirmed by reading. The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The specification changed as follows:

| Finding | Change | Sections |
|---|---|---|
| With `CompanionRequests` and `RetainedData` both at 0, the text named `RetainedData` as the first reason, although the checks stop at the first | The first limit that failed is the first reason. The reference that a full retained data cannot list is counted on its own, with its own reason | 13 |
| A protection declaration that was not examined or kept fell short against no part | Discovery records every shortfall of protection and names the stream; a declaration that this version cannot read at all is no shortfall (the maintainer's choice) | 5.3, 6.3 |
| Overlapping Matroska scopes left `is_configuration_clear()` absent although one declaration already protects the configuration | One kept declaration that covers the configuration makes it `Some(false)`, whatever else stays unknown | 6.3 |
| An encoding cut short lost a readable field, and a diagnostic had to name an algorithm that was never read | Each field is kept as observed, a scope that was not read is `ProtectionScope::Unread`, and the diagnostic names the unread fields | 6.3, 11.4 |
| The tag lookups did not say whether they visit descendants | Every lookup sees the top level only, in report order and stored order; a nested tag is an attribute of its parent (the maintainer's choice) | 6.9 |
| A mastering display or content light level from two sources had one origin at most | Each coordinate, luminance and light level has its own provenance accessor (the maintainer's choice) | 6.5 |
| A read of 0 bytes at a position was taken as the exact end | The length is that position only when the byte before it was delivered; a read beyond a gap establishes no length | 4.4, 5.2 |
| `bytes_needed()` prescribed a read budget | It is a length of the input and prescribes no value for `BytesRead` | 8 |
| A seekable reader promised the report of `probe_file` | It promises the report of the same reader at byte 0; offsets of the primary input count from byte 0, companions and logical offsets keep their own origins, and `size()` stays within the exact range | 4.1 |
| H.264 candidates that disagree left the profile absent while the table took it from the record | A disagreement rules the sets out as evidence, and the profile and level then come from the record | 11.5 |
| Two hard links with the same device and file numbers were two sources | Where the standard library gives the numbers, they alone decide; without them, on Windows, the resolved path alone decides | 13 |
| A codec that the input never named had no value or display | No codec, no name, no identifiers and every candidate, displayed as "a codec that was not read" | 6.4 |
| An error without a partial report was said to hold statuses that no accessor gives | The statuses are a report's; such an error has none, and its record names the first reason of each part that the stop reached | 5.3 |
| The H.264 example handled a primary set cut before its profile, which cannot happen | The primary set always has its profile and level; the example shows a cut after its identifier, and cuts before the profile or the level on the sets read | 11.5, 15.10 |
| `Tier` was missing from the list of `Display` types | Added, with `SourceIdentifier`, which the CLI needs | 3.3 |

The four findings on the CLI contract are listed in `cli.md` section 13.

**Found while revising the tenth review:**

- **Encryption that this version cannot read.** An encryption under a "next" encryption leaves `is_fully_examined()` false. Nothing falls short there, so no part records it, and the report can still be complete, as plan section 8.3 lets a file with an encrypted stream be. Section 6.3 says so now.
- **An encryption whose scope was not read.** Keeping its scheme needed a scope to give it, so `ProtectionScope` gains `Unread`, a compatible variant.
- **The defaults of a content encoding.** A field omitted from an encoding read in full takes its RFC 9559 default: type 0, a compression, and scope 1, the block. Only a cut makes a field unread.
- **The scenario of section 15.10** printed the same unreachable branches. It and the spike's example now match section 11.5, and the stub's set gained `picture_width_in_macroblocks_minus_one()`.
- **A clean end at an unknown length** (section 5.2) rests on the same rule as the length.
- **The stream of a discovery reason.** `PartReason::stream()` names a stream for discovery too, which `cli.md` writes as `discovery of stream N`.
- **The record and the statuses.** Plan section 7.5 calls both the fixed-size record. This specification keeps the statuses on `Completeness` and the rest on `LimitRecord`, as the stub has them. Section 5.3 now calls the two together the fixed-size data.

**The eleventh review.** On 2026-11-23 the maintainer's review of revision 44, staged on top of `1fec2b5`, raised ten findings on this specification, eight of priority 2 and two of priority 3, and three on `cli.md`. Each was checked against the sources below, and each one holds:

- the plan, the field guide and the two spikes;
- RFC 9559 5.1.4.1.31.3 to 5.1.4.1.31.9, with Tables 21, 23 and 24;
- RFC 8794, which fixes the position of a `CRC-32` element and of no other child of a master element.

The stub models neither companion lookup nor Matroska encodings, and its H.264 details hold data without the rules that choose it, so no spike test could reproduce these findings, and they were confirmed by reading. The stub's display does tell the two cases of the second finding apart through `has_every_candidate()`, which section 6.4 had set to true for both. The maintainer chose the answer to the eighth finding. The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The specification changed as follows:

| Finding | Change | Sections |
|---|---|---|
| The order of the request checks was applied across companions, so a second companion's refusal took the first-reason slot from an earlier decline | The record's first reason of the companions is the first recorded in the probe, whichever companion gave it; the order decides between the limits of one companion; a later refusal goes to `reasons()` on its own | 13 |
| The rule for a codec that the input never named covered an ISO track whose selected description was cut off before its format code, giving `has_every_candidate()` true against section 6.4's false | The rule holds for formats without sample descriptions only; such an ISO description is a description that was not read, displayed as such | 6.4 |
| H.264 candidates that disagreed on the coded size left it absent although the container declares it | A field ruled out of the sets takes the next source of its own precedence, the container's coded size, bit depth and chroma format among them | 11.5 |
| The provenance table let the record or nothing supply the profile beside an observed primary set, and the rules for disagreeing candidates applied to it | An observed primary set decides every field it holds, with the provenance `Bitstream`; agreement and the fallback apply only while the primary is unknown | 11.5 |
| Settings that a "next" compression covers had no rule, though zlib can recover them in one build and not in another | Settings that this build recovers are read; a disabled `zlib` is a shortfall with `FeatureDisabled`; an encoding that this version cannot undo leaves them unread by design | 6.3, 11.4 |
| An encryption algorithm of 0 read before a type that the cut left unread still left the configuration's clarity unknown | That algorithm settles that the encoding declares no protection whatever its type; the cut is still a shortfall of discovery | 6.3 |
| A source failure during protection discovery was no cause of a shortfall, and no field could be unread because of one | A source failure is a cause, with `SourceFailed` naming the stream and the source in the error's partial report | 6.3, 11.4 |
| A companion could be compared with source 0, which has no token | Only the built-in resolver, through the identity of the file that `probe_file` opened, can find an alias of source 0; a custom resolver's tokens are compared with earlier companions' only (the maintainer's choice) | 13 |
| An error's `reason()` was said to give the reason of the stop, while an ambiguous `FormatNotDetermined` has none | Its causes are in `candidates()`, in rank, and the record's first reason of detection is the first of them | 5.3 |
| The companion diagram showed an external reference in three branches where the retained data can leave none | The three branches are marked, and a note says what happens beyond the limit | 13 |

The three findings on the CLI contract are listed in `cli.md` section 13.

**Found while revising the eleventh review:**

- **The tenth review's choices** were missing from the list at the top of this document. They are there now, with the eleventh's.
- **The stream of a discovery reason.** Section 5.3 said that `PartReason::stream()` names a stream for discovery only where its protection was not established, while section 6.3 records every cut inside a content encoding with the stream, a compression's included. It now names the stream wherever a stream's declaration fell short, and `cli.md` section 8.4 says the same.
- **A codec that the input never named** can also be cut off by a source failure, in the partial report of an error, so section 6.4 and the field guide's `codec` row list it.
- **An encryption with algorithm 0 under the "next" bit** changes nothing (Table 24), so its covered settings are read, and a covering encoding whose type or algorithm a cut left unread recovers nothing.
- **An ambiguous error's record.** The record's first reason of detection in an error of kind `FormatNotDetermined` had no rule. It is the first cause in rank, as in a report.
- **The plan's companion diagram** had the same omission, so plan section 7.7 marks the same three branches.
- **An observed primary set beside other sets.** Another set can describe another coded video sequence, so a different level there is no conflict. A record that disagrees with the primary set is one, with a diagnostic (field guide section 2).

**Choices made without asking in the eleventh review,** each open at the gate named:

- Settings of a "next" zlib compression with the feature off as a shortfall with `FeatureDisabled`, as `CompressionUnavailable` is not final (G2.3, G5.2).
- Covered data that do not inflate as a shortfall with `DamagedStructure` (G5.2).
- An encoding settled by an algorithm of 0 counted as examined for protection, so `is_fully_examined()` stays as the other structures leave it (G2.3, G5.2).
- The record's first reason of detection in an ambiguous error, the first cause in rank (G2.3).
- A mark on three branches of the diagrams, with a note, rather than three more branches (G2.3).
- How the built-in resolver charges the identities it holds, the primary file's among them, left to plan Phase 14 (G14.3).
- No diagnostic for another set that differs from an observed primary set (G4.1).

**The twelfth review.** On 2026-11-23 the maintainer's review of revision 45, staged on top of `1fec2b5`, raised eleven findings on this specification, eight of priority 2 and three of priority 3, and one on `cli.md`. Each was checked against the sources below, and each one holds:

- the plan, the field guide, the committed description of ISO/IEC 14496-15 and the two spikes;
- RFC 9559 sections 5.1.4.1.31.3 to 5.1.4.1.31.9, 5.1.8 and 23.2;
- ITU-T H.264 7.3.2.2, 7.3.3 and D.1.2, for the identifiers that the details keep;
- the MP4RA registries of sample entries (stored) and track references (read at the stored commit, `59a6b51b8c9d`).

The review cites ISO/IEC 14496-15:2024, a paid standard, for two rules: that a record's level may be higher than a set's, and how a linked parameter-set track supplies sets. The project reads public specifications only and never a paid document, so the link that it gave was not opened, and neither rule is adopted from it. What the public sources do support decides instead: a record that differs from a set is no conflict, and a linked track lacks candidates until a public source says which of its samples count. Both stay open for a public source (below).

The review reproduced two findings, and the stub reproduces them too. Before the fix, the four tests of `tests/agreement.rs` failed: the report that lists a reason of the tags beside complete statuses read, and its `is_complete()` was false while its twin's was true. In `tests/report.rs`, `a_codec_of_a_newer_version_displays_the_name_that_it_wrote` failed with "a codec that was not read" where `future_codec` was expected. The surface that the seventh, ninth and eleventh findings add did not compile in the stub before (`is_superseded()`, `picture_parameter_sets()`, `activation()`, and `schema_version()` on the three bare records). The stub models neither Matroska encodings, H.264 activation nor companion lookup, so the other findings were confirmed by reading. The maintainer chose the answers to the first, second, seventh and eighth findings. The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The specification changed as follows:

| Finding | Change | Sections |
|---|---|---|
| Two reports with the same statuses and the same record differed in `is_complete()` when only `reasons()` differed | `is_complete()` reads the statuses and the record only; reading fails when the reasons, the first reasons and the statuses disagree part by part, in a bare report, a partial report and a document (the maintainer's choice) | 5.3 |
| An `avc1` track can take its parameter sets from a linked parameter-set track, so a reference that the record does not answer may be valid | The linked track's sets are candidates, read once an approved source describes that track; until the probe has them all, the track lacks candidates and no link is called broken (the maintainer's choice) | 11.5 |
| A record of level 4 beside a set of level 3.1 was a conflict, though the record may describe more than that set | No public source says how the record must relate to the sets, so a record that differs from the set that supplies a value is no conflict: the set's value stands, and the details keep both | 11.5 |
| An observed primary set was said to supply every field it holds, against the field guide's overrides by `colr`, `clap` and Matroska's cropping | The primary set stands for the parsed header in each field's precedence; a source ranked above it still comes first | 11.5 |
| A first encoding of type encryption whose algorithm was unread still declared protection of the settings, though its algorithm can be 0 | Its declaration needs a nonzero algorithm that the probe read; a diagnostic names only the fields observed, and an unread one as unread | 6.3 |
| Covered settings that do not inflate had no discovery reason in the list, and the definition of an unread field excluded settings that could not be decoded | `DamagedStructure` joins the reasons; a field that a cut left unread and settings that stayed undecoded are two cases, each with its reason | 6.3, 11.4 |
| In a live Matroska segment, `tag(key)` could return a value that a later Tags element had reset | A set of a replaced element is superseded: `tag_sets()` keeps it as history, and no lookup sees it (the maintainer's choice) | 6.9 |
| A codec of a newer version without a raw identifier displayed "a codec that was not read" | It displays the serialized name that its version wrote, and the unread text is only for an absent codec (the maintainer's choice) | 6.4 |
| `H264Details` promised every parameter set read and exposed no picture parameter set | `picture_parameter_sets()` with both identifiers, `activation()` with the identifiers that the first picture named, and `origin()` on each set | 11.5 |
| `SourceEntry::reason()` said that the record names the same entry, though the record names only the first | The record names the entry whose reason came first; a second one's is in `reasons()` within the budget and on its entry whatever the limits; the diagram says the same | 6.15, 13 |
| Only `Document` gave its version, so a bare report, detection or error record had to be written again to show its own | Each root record has `schema_version()` | 12 |

The finding on the CLI contract is listed in `cli.md` section 13.

**Found while revising the twelfth review:**

- **The reverse of a reason without its record.** A status that records a shortfall without a first reason of its part breaks the same promise, that an incomplete report always says why (sixth review), so reading refuses it too. Three fixtures of the stub broke one of the two rules (a reason of detection and one of discovery without their first reasons, and a headers status of `incomplete` without one), and they now hold both.
- **The profile and the compatibility byte** differ from a set for the same reason as the level can, so neither is a conflict either.
- **A first encoding cut before its type or algorithm** leaves the settings it covers undecoded too, so section 6.3 lists it among the causes, recorded with the cut's own reason.
- **An `Unknown` codec without a raw identifier,** which only a record of another writer can hold, needed a display that is not the unread one: "an unknown codec".
- **Where each H.264 set came from.** With a linked track, sets of three origins share one list, so both lists give `origin()`.

**Choices made without asking in the twelfth review,** each open at the gate named:

- A live segment is a segment of unknown size, and there a Tags element read after a Cluster replaces every Tags element read before it; a segment of known size never supersedes a set (G5.2).
- The reverse check, a status that records a shortfall without a first reason, refused on reading (G2.3).
- "An unknown codec" for an `Unknown` codec without a raw identifier (G2.3).
- `activation()` and `origin()` beside the list of picture parameter sets (G4.1).
- No conflict for any difference between the record and a set, the profile and the compatibility byte included, rather than a conflict for some differences (G4.1).
- A field that `colr`, `clap` or Matroska's cropping takes from the container gets the provenance `Declared`, with the set's values in the details and no conflict recorded (G4.1, G6.2).
- A track whose references were not read in full lacks candidates, since a link may exist unseen (G6.2).
- `schema_version()` on the root records under the `serde` feature, which defines `SchemaVersion` (G2.3).

**Open points of the twelfth review:**

- **Parameter-set tracks and the record's relation to the sets.** No public source describes either. Phase 6 needs one for which samples of a linked track the first picture can use, through GS.2, and until then a linked track's sets stay missing candidates. A public source on the record's relation to the sets would let the H.264 phase say more than "no conflict". The paid standard is not a source.
- **The MP4RA registry of track references** is not among the stored documents. Its `avcp` row was read at the commit that the stored registries pin, and Phase 6 adds it to `docs/specs/manifest.tsv` (GS.2).

**Task 5, the JSON contract.** On 2026-11-23 the maintainer chose how task 5 goes: `docs/guide/json-output.md` first, reviewed for G2.3 before `docs/guide/stability.md` is written for G2.4; a reader that holds only the members before the version; and a contract in prose, with no JSON Schema beside it. Writing the guide and its spike changed section 12 in two places, the last paragraph and the version's bullet, and found:

- **A nested root record** is read strictly from its first member once the record that holds it has its version: within a document, a null or a repeated name before a nested record's version is malformed input, while every other failure still comes after that record's version error. The record that holds it already has a version of this major, and the form writes neither (`json-output.md` section 4.5).
- **A null where a struct is expected** fails as the reader's own type error, as serde_json reports it, and every other null fails with the form's own message. Both are malformed input.
- **The member `format`** of an error record, after the accessor; the example of plan section 8.9 wrote `detected`, which revision 47 corrects.
- **RFC 8259 erratum 5318** and **noncharacters** (RFC 7493 section 2.1) need a position, which `json-output.md` section 11 proposes for G2.3.

**Open points found while writing:**

- **Item-list track and disc numbers.** Plan Phase 6, task 12 reads the item list "including cover art, track and disc numbers". The approved QuickTime documentation defines the item list only with keys from a `keys` table, and none of its keys is a track or disc number. No approved source defines the four-character item codes that carry them. Until one is approved through GS.2, `TrackNumber` and `DiscNumber` have no source in `0.1.0`, and such items keep their names (section 6.9).
- **Repeated requests** (G3.1, section 9.3): the I/O spike confirmed that the block cache and the forward-only window keep the promise, and G3.1 accepted it on 2026-11-27.
- **The first normalized keys.** `Date` is the date of the content's creation, and Matroska's four dates stay unmapped. The QuickTime key `com.apple.quicktime.year` has no key. G2.2 added none; a later release can, since a new key is a compatible change.

**The thirteenth review.** On 2026-11-23 the maintainer's review of revision 47, committed as `6dbbaa8`, read the JSON contract with this specification and `cli.md`. It raised four findings on this specification, thirteen on `json-output.md`, one of them of priority 1 and the rest of priority 2, and two on `cli.md`, whose section 13 lists them. Each was checked against the sources below, and each one holds:

- the plan, the field guide, `json-output.md` and the two spikes;
- RFC 8794 section 7.4, RFC 9559 sections 5.1.4.1.31.9 and 5.1.8.1.1.3 to 5.1.8.1.1.6, and RFC 2361, for the codes and identifiers that the form keeps;
- the source of rmp-serde 1.3.1 on docs.rs, which the review cited: its default configuration writes a struct as a tuple, `Serializer::with_struct_map()` writes it as a map, and a map or sequence of unknown length is held in memory until it ends; and the source of ciborium 0.2.2, which writes a struct as a map and an unknown length as an indefinite one;
- serde_derive 1.0.229, whose `remote` attribute gives the stub's record types their entry, and whose struct visitors read a struct from a sequence too.

A scratch test against the stub reproduced every case that the review reported, and two more: `"01.0"` and `"1.00"` read as version 1.0, beside the review's `"+1.+0"`. The tests written first then failed, eleven of them: in `tests/nested_versions.rs`, a nested error of version 1.1 whose message is `42` and one of version 2.0 with a null after its version, in either order of the document's members, and a bare error record whose partial report of version 1.1 holds streams that do not decode; in `tests/standalone.rs`, a record alone and in a document with a null, a repeated name and an array of its values, an error record with a positional diagnostic, and a tag value with a positional binary member; and in `tests/wire_values.rs`, the version's spelling, identifiers at their widths, binary data in hexadecimal, raw codes and the fixed-size record. Three new tests passed before the change: the bounds of a tag integer, which the tag value already checked, the reader's own error for `1e400`, which the guide now states, and a bare report written again with its version, which the guide did not say. The maintainer chose the answers to the second and third findings. The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The contracts changed as follows:

| Finding | Change | Where |
|---|---|---|
| A standalone `Rational` took an unknown member that holds null and one named twice, which a root record refuses | Every type that implements `Deserialize` reads by the same rules alone and nested; in the stub, each record reads through one entry that wraps a standalone read in the strict reader | 3.3, 12; guide 2, 10 |
| `IntegerValue` read `{"magnitude": 18446744073709551615, "negative": true}`, which neither `to_i64()` nor `to_u64()` returns | It has no form of its own, and the tag value that holds it checks its bounds (the maintainer's choice) | 3.3, 12; guide 6.2, 10 |
| `RawCodecIdentifier::value()` returned text for a four-byte code and for a numeric WAVE tag, so two unknown candidates could not be compared exactly | A byte code is its bytes in lowercase hexadecimal, a text code its text, a coded number canonical decimal; reading checks the spelling (the maintainer's choice) | 6.4, 12; guide 7.3, 10 |
| A field added later defaulted to absent here and to `[]` or `false` in the guide | The default goes by the field's type in both; a later list or plain flag only where that default is true of every older record | 14; guide 5.2, 9 |
| A nested record's version error came after a type error, or a null, depending on the order of its parent's members (priority 1) | The nested record compares its version with its holder's before it decodes anything after it, and held members are decoded in the order written | 12; guide 1, 2, 4.5, 10 |
| `"generator": ["catalog", "1"]` and `[1, 2]` for a rational read as records | A record written as an array fails, at the root and below it | 12; guide 2, 10 |
| `1e400` before the version failed in serde_json, and a parsed value cannot show a repeated name | The guarantee of the version first is limited to what the format's reader can represent, and the check of a repeated name to a record read from the text | 12; guide 2, 10 |
| MessagePack was called readable while rmp-serde writes a struct as a tuple by default | A format must write records as maps, read self-describing values and take lengths that are not given up front; rmp-serde's `with_struct_map()` is named, and in-memory and streaming writes are told apart | 12; guide 2 |
| `--json --help` writes help text, not a document | The guide states the exception | Guide 3 |
| A shortfall that this version can see was not said to rule out `ok` beside a newer status | `ok` only while no known status records a shortfall and the record holds no first reason | 12; guide 3 |
| The version's digits, range and leading zeros were not fixed, and the version that a rewritten root carries was not | Two canonical decimal numbers of 32 bits; a built record carries 1.0, a root written again its read version, a document's records the document's | 12; guide 4.1, 10 |
| An error's candidates without a check, and their missing reason, did not fit the table | `reason` is optional; candidates without a check run are listed | Guide 4.4 |
| An optional flag that the specification's default establishes was not to be written | A flag is written when established, a default whose omission was established included | Guide 5.2 |
| Every identifier had to be canonical decimal, and the stub read `"01"` and `"+1"` for a `track_ID` | The decimal rule holds for integer identifiers at their width, tested at 32 and 64 bits | 12; guide 5.4, 10 |
| The guide's binary example did not read, and size 2 with one byte did | Data is hexadecimal of exactly `size` bytes, read back by a test | 12; guide 6.2, 10 |
| A protection scheme's namespace and a target's identifier namespace had no wire values | `iso_scheme_type` and `matroska_content_encryption_algorithm`, and `matroska_unique_identifier`, for G5.2 and G6.2 to confirm | 6.3, 6.9; guide 7.3, 7.8 |
| The guide made an exact value's numerator optional and its inputs' names decimal | The numerator is required, the names are text, and a computed example shows both | Guide 8 |
| A new kind could put a root record in a payload that an older reader keeps unread | Root records stand only in the entry locations of the guide's section 4.5; a new kind carries none | 12, 14; guide 4.5, 9 |
| The rule that no limit or part appears twice rejected a limit named in both arrays and two limits that stopped one part | Each array names each limit or part once, and the first-stopped pairs name exactly the exhausted limits, in their order | Guide 7.2, 10 |

**Found while revising the thirteenth review:**

- **Nodes of a flat tree** read their members through Serde's `flatten`, whose buffer reads a record from an array too, so a chapter's title written as an array read inside a node. The nodes now read from the members kept as written, whose reader refuses an array where a record stands, as it now does inside a tag value's members.
- **A repeated top-level name held before the version** was refused before an earlier member that did not decode. Held members are now read in order, so the first broken rule in the input decides, as it does after the version.
- **The display of an unknown ISO code** is its hexadecimal spelling, such as `66757431` for `fut1`, which the CLI's stream line shows.
- **Writing needs unknown lengths,** too, apart from the writer's results: the stub writes an entry and a node of a tree as maps whose length it does not count first, so the guide states the condition for every map rather than claiming that a document in memory gives every length.

**Choices made without asking in the thirteenth review,** each open at the gate named:

- The stub keeps the scope of one read on its thread, to give a nested record its holder's version and to make a record read alone wrap itself in the strict reader once; the library may pass both another way (G2.3, task 11).
- The stub's record types take their entry from `serde(remote = "Self")`, which also gives them public inherent `serialize` and `deserialize` functions; the library writes the entry without them (task 11).
- A version that is not canonical decimal of 32 bits is the version error rather than malformed input (G2.3).
- A root record written again on its own keeps the version that it was read with, as `schema_version()` already said, rather than this version's (G2.3).
- The default of a later field by its type, and a later list or plain flag only where its default is true of every older record (G2.3, G2.4).
- A `CodecID` with a byte outside printable ASCII decoded with U+FFFD, its bytes kept in the details (G5.2).
- The names `ProtectionSchemeNamespace` with `IsoSchemeType` and `MatroskaContentEncryptionAlgorithm`, and `IdentifierNamespace::MatroskaUniqueIdentifier`, with one namespace for the four Matroska target lists, since the list already names the entity kind (G2.3, G5.2, G6.2).
- `--json --help` keeps writing help, as R21 and `cli.md` section 3 require, and the guide states the exception, rather than help as a document (G2.3).

**The fourteenth review.** On 2026-11-24 the maintainer's review of revision 48, committed as `89a9f0f`, raised three findings on this specification, fifteen on `json-output.md` and two on `cli.md`, whose section 13 lists them; all are of priority 2 but two of priority 3. Each was checked against the sources below, and each one holds:

- the plan, the field guide, `json-output.md` and the two spikes;
- RFC 8794 sections 7.4 and 13, on the text of an EBML string and its terminating null octets, and RFC 9559 sections 5.1.7.1.4.3 and 11.1, on `ChapterTimeStart` in nanoseconds;
- serde_json 1.0.154, whose reader from an `io::Read` asks for its bytes while it reads, and whose writer writes a non-finite number as null and bytes as an array of numbers; and serde_derive 1.0.229, whose struct reads stay as the thirteenth review found.

A scratch test against the stub reproduced every case that the review reported: a `CodecID` with an emoji read; a document of version 1.1 read inside a reader's callback was refused as a nested record of another version, and a rational `[1, 2]` read there; an `ok` entry with a cut header beside a headers status of a newer version read; a complete report whose record said that the read limit stopped discovery read, with `is_complete()` true; a limit reason without its counter, limits out of their order, a first reason with a detail, a stream of index 7, an identified detection without its format in an `ok` entry, and an error with both a partial report and observations read; `bytes_read` of 2^53 + 1 read as a number, its twin was refused, and a report's size of 2^53 + 1 read; `1e400` after a version of 2.0 gave the version error; a version of `17` or `null` gave Serde's type error; and an entry's wrong index reported line 0, column 0. The scope was moved into the strict deserializer first, and the reader's callback then read both values as reads of their own; `tests/nested_versions.rs` keeps the case. The tests written then failed: the seven of `tests/consistency.rs`, five of `tests/wire_values.rs` and one of `tests/data_enums.rs`, while `tests/detections.rs` did not compile, since the stub's `Detection` had no `bytes_needed()`. The maintainer chose the answers to four findings. The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The contracts changed as follows:

| Finding | Change | Where |
|---|---|---|
| Replacing every byte of a `CodecID` outside printable ASCII made `A_OPUS` with its terminating null an unknown codec, and the reader took any character | The terminating null octets go first (RFC 8794 section 13); reading takes printable ASCII and U+FFFD only | 6.4, 12; guide 7.3, 10 |
| The scope of a read on the thread let an independent read inside a reader's callback inherit another document's version and skip the strict reader | The scope belongs to the strict deserializer, which answers a reserved newtype request; a format's deserializer answers with a plain newtype, so an independent read has a scope of its own | 12, 16; guide 2 |
| An unfamiliar headers status beside a known cut header and no first reason let an entry be `ok` | A known header state that is not final records a shortfall of the headers whatever the headers status: the record holds its first reason, and the entry is `partial` | 5.3; guide 3, 10 |
| A complete report could say that a limit stopped discovery, and a limit reason could name a counter that was not exhausted | A part in `first_stopped` has its first reason; a `LimitExhausted` reason's limit is in `exhausted` | 5.3; guide 7.2, 10 |
| The record kept limits out of their declared order and a first reason with a detail | Known limits and parts in their declared order; a first reason with a detail is malformed (the maintainer's choice) | 5.3; guide 7.2, 10 |
| A stream of index 7 was the report's only stream | A stream's index is its position | Guide 7.3, 10 |
| An identified detection without format or confidence made an `ok` entry | Each outcome has the members it needs and none that another needs | 8; guide 4.3, 10 |
| An error held a partial report and observations at once, and its record was not compared with the report's | Never both; a partial report's record is the error's | 5.3, 10.2; guide 4.4, 10 |
| The usage counters and a report's size had no read-back evidence beyond 2^53 − 1 | The stub's usage counters and diagnostic offset have their twins, a report's size and a target level their range, and the evidence claims only what the stub holds | 12; guide 10, 11 |
| `bytes_needed` beyond 2^53 − 1 had no wire form | Its twin `bytes_needed_exact` (the maintainer's choice) | 8, 12; guide 4.3, 5.5 |
| A catch-all read from CBOR kept NaN and byte strings, which serde_json writes as null and arrays | Only values that JSON carries read, in every format and in a catch-all (the maintainer's choice) | 12; guide 2, 10 |
| The reader's own failures were said to come first wherever they stand, and nulls before a nested version contradicted section 2 | The order of the failures stated apart for a bare and a nested root record | 12; guide 2 |
| A version of `17` or `null` gave Serde's type error | A version that is not a string is the version error; a nested `null` is malformed input | 12; guide 4.1, 10 |
| A rule checked after a record is read reported line 0, column 0 | The location kept only for an error raised while the input is consumed | Guide 2 |
| The extensible WAVE `SubFormat` had no namespace | `WaveSubformat`, 32 hexadecimal digits, in `0.1.0` (the maintainer's choice) | 6.4; guide 7.3 |
| The exact-value example reported a Matroska start time that the probe cannot establish | A chapter's `ChapterTimeStart` of 2^64 − 1 nanoseconds instead | Guide 8 |
| A whole rational had two exact forms | A rational field always writes its denominator, `"1"` for a whole one; only an integer field writes none | 11.3; guide 8 |
| The rule that every later member is optional on input contradicted the required `skip_reason` of a future outcome | The default applies to members added to an existing record; a new outcome or kind may require its own | 14; guide 5.2, 9 |

**Found while revising the fourteenth review:**

- **A fixture of the stub** held the contradiction of the review's case: `tests/archive.rs` wrote a record in which the stream limit stopped discovery beside a complete discovery and no first reason, for five tests. It now writes that record only for an incomplete discovery.
- **The strict reader also takes a byte string or a non-finite number** wherever a typed member stands, from any format, so it refuses them everywhere, not only in a catch-all.
- **The stub's `Detection`** held only its outcome and format, so every detection fixture gains the members of its outcome and the empty list of candidates that every detection holds; `Format::is_family()` joins the stub, false for a format of a newer version.
- **The stub's `ErrorRecord`** held neither usage nor record, so the comparison with a partial report had nothing to compare; both are now members of it, as the guide lists them.
- **A growing `Detection`** made the stub's record of an underivable outcome lopsided, so it holds the detection behind a pointer, as it holds the report.
- **The name check** flagged `visit_byte_buf`, a method of Serde's `Visitor`; it joins `FIXED_NAMES` with a test, beside `visit_borrowed_str`.

**Choices made without asking in the fourteenth review,** each open at the gate named:

- The scope answered through a newtype request of the reserved name `$cc_media_probe::read_scope`, which a format's deserializer answers with a plain newtype, rather than through any state outside the deserializer (G2.3, task 11). The thirteenth review's thread-local scope is gone.
- The strict reader refuses a byte string and a non-finite number everywhere, not only in a catch-all (G2.3).
- A hint only for `hint_only`, and a reason of insufficient data optional, as the CLI already prints it "where known" (G2.3).
- A value of a newer version may stand anywhere in the record's arrays (G2.3).
- In a nested root record, a `null` version is malformed input rather than the version error, since the record that holds it reads strictly (G2.3).
- The location guarantee limited rather than kept for later checks (G2.3, task 11).
- The order of a report and its warning tested through one ordered log in process and one shared pipe through the binary (G2.3).

**The fifteenth review.** On 2026-11-24 the maintainer's review of revision 49, committed as `dec979f`, raised three findings on this specification, eleven on `json-output.md` and one on `cli.md`, whose section 13 lists it: two of priority 1, ten of priority 2 and three of priority 3. Each was checked against the sources below, and each one holds:

- the plan, `json-output.md` and the API spike;
- RFC 8259 section 6, the grammar of a JSON number;
- serde_json 1.0.154, whose `arbitrary_precision` feature hands a number that is not an integer within 64 bits to `deserialize_any` as a map of one member, `$serde_json::private::Number`, while a typed request parses the number as usual; ciborium 0.2.2, which reads a map with integer keys and refuses them as a struct's field names; and Cargo's reference on features, which builds a dependency once with every feature that any dependent asks for.

A scratch crate outside the repository, with the stub, ciborium 0.2.2 and serde_json with `arbitrary_precision`, reproduced every case that the review reported: a detection `deferred` of version 1.1 lost `retry_after`; `1.25` in an entry of a newer outcome came back as the private map; a CBOR map with an integer key before a version of 2.0 gave "expected string"; a standalone candidate of confidence 101 and a standalone completeness with incomplete tags and no first reason read, while a detection and a report refused the same; two candidates of MP4 made an ambiguous detection; a `limit_exhausted` reason without its limit read beside an empty `exhausted`, and an insufficient detection took `range_unavailable`; a limit name of 32 KiB read in both arrays of the record; no kept reason beside a first reason, and a kept reason other than the first, read with no reason omitted; an `unknown_format` error carried a partial report; and a detection lost its usage when written and read without one. The spike's tests written then failed: four of the six of `tests/payloads.rs`, two of the three of `tests/neutral_values.rs`, with the review's "expected string", and the six of `tests/own_checks.rs`, while `tests/detections.rs` did not compile, since the stub's `Detection` had no `usage()`. The maintainer chose the answers to four findings, one of them an amendment of R21 through GS.4. The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The contracts changed as follows:

| Finding | Change | Where |
|---|---|---|
| A detection of a newer outcome dropped a member that its outcome requires (priority 1) | A detection of a newer outcome and an error record of a newer kind keep the members they do not read and write them back; only records that keep their payload let a new value require members (the maintainer's choice) | 8, 10.2, 12, 14; guide 3, 4.3, 4.4, 5.2, 9 |
| Under serde_json's `arbitrary_precision`, `1.25` in a catch-all came back as an object (priority 1) | The private map reads as the number that a build without the feature reads, in the neutral form, a catch-all and a kept member (the maintainer's choice) | 12; guide 2 |
| A CBOR map with integer keys before the version gave "expected string" instead of the version error | The neutral form holds a map whose names are not strings, and a root member whose name is not one, as it holds a null; both fail once the version is known | 12; guide 2 |
| The table of the version across majors gave no direction for a migration | An older reader refuses a newer major always; a newer reader refuses an older one unless a documented migration applies | 14; guide 9 |
| A standalone candidate took a confidence of 101 and a standalone completeness took incomplete tags without a first reason | Every check that needs only a value's own members runs at both entry points | 3.3, 5.3; guide 2, 10 |
| Two copies of MP4 made an ambiguous detection | The candidates name each format once, in a detection and in an error record | 5.1, 8; guide 4.3, 4.4, 10 |
| A `limit_exhausted` reason without its limit read, and an insufficient detection took `range_unavailable` | A reason of a known kind has the members of its kind; insufficient data names the input's end or a limit | 5.5, 8; guide 4.3, 7.2, 10 |
| The first reasons and the omitted count could contradict the kept reasons | The omitted count covers each first reason that the kept reasons lack; with none omitted, the first kept reason of each part is its first reason apart from the detail | 5.3; guide 7.2, 10 |
| An `unknown_format` error carried a partial report | Only `source_failed`, of the known kinds, carries one | 10.2; guide 4.4, 10 |
| A record read back held a limit name of 32 KiB and was called fixed-size | Fixed-size as a probe builds it; read back, it keeps the values of a newer version as written, bounded by the input (the maintainer's choice) | 5.3; guide 7.2 |
| The detection spike dropped the usage that section 4.3 requires | The stub's detection writes and requires `usage`, and the evidence names the counters that it lacks | 12; guide 11 |
| The table of codec namespaces lacked `wave_subformat` | Added | Guide 6.1 |
| The chart of section 2 held a null before a nested version and then gave the version error | The chart asks the nested record's question before holding a member | Guide 2 |
| The missing-file example had no operating-system error code | `"operating_system_error_code": 2` | Guide 5.8 |

**Found while revising the fifteenth review:**

- **`1e400` before the version** fails in serde_json's reader only without `arbitrary_precision`. With the feature, serde_json reads it as text, so the neutral form holds it and the version error comes first; the guide says so.
- **A CBOR map with integer keys after the version,** inside a member that no type reads, read: the strict reader passed the integer names through. A name that is asked for as text now fails when it is not text, while a type that asks for its names as numbers still gets them.
- **A value that JSON does not carry before a nested record's version** is refused at once, since the record that holds it reads strictly, so the order of the failures lists it beside a null.
- **An error record of a newer kind** had the gap of the detection, so the maintainer's choice covers both.
- **An error record's own reason** was not compared with its record, and `CompanionLimited` names a limit too, so the rule of the limit covers both.
- **The rule of the omitted count** needs `reasons()` in the order recorded, which no section stated.
- **The stub's `ErrorRecord`** had no `reason()`, so it gains one, as section 10.2 lists it.
- **Fixtures of the stub** held a first reason with no kept reason and no reason omitted, in `tests/agreement.rs`, `tests/consistency.rs` and `tests/report.rs`, and partial reports beside the stub's `unsupported_format` error, in `tests/document.rs`, `tests/archive.rs`, `tests/writer.rs`, `tests/version_first.rs` and `tests/nested_versions.rs`; they now count the reason as omitted and carry a source failure. Every detection fixture gains its usage.
- **`statuses.rs` of the stub** would pass 500 lines with the checks of a reason, so `Reason` and `ReasonKind` move to `completeness/reason.rs`, and the agreement of a completeness to `completeness/agreement.rs`.

**Choices made without asking in the fifteenth review,** each open at the gate named:

- A member name that is not a string is refused only where the type asks for text, so a map whose keys a type reads as numbers stays readable (G2.3, task 11).
- A map named like the private number whose value is not the text of a JSON number stays a map, and a document that holds such a map with a number reads it as the number in every build (G2.3).
- The members of each known reason kind, including `CompanionLimited` with its limit (G2.3).
- `RangeUnavailable` and every known kind but `TruncatedInput` and `LimitExhausted` refused as the reason of insufficient data, as section 8 defines it (G2.3).
- `reasons()` in the order recorded, and the first kept reason compared in its part, stream, source, kind and limit (G2.3).
- A partial report allowed beside an error kind of a newer version (G2.3).
- The stub's usage kept at two counters, with the evidence saying so, rather than all eight (task 11).

**Task 5, the stability policy.** On 2026-11-24, after the fifteenth review, the maintainer chose to draft [`docs/guide/stability.md`](../guide/stability.md) for G2.4 while revision 50 waits for its review, and made seven choices for it, which its section 9 lists with the choices made without asking: the schema keeps major version 1 before 1.0; improvements and fixes are the compatible kinds of output change, a shortfall newly found among them; a patch release only fixes; a default limit is raised in a minor release and lowered only for security; the CLI's options are as stable as this API; and fixes go to the newest minor line only. Two sentences follow here, in section 4.5 on default limits and in section 14 on fixes and new shortfalls. The guide also says that the default of every option other than a limit is part of this API, so changing one is a breaking change.

**The sixteenth review.** On 2026-11-24 the maintainer's review of revision 50, committed as `51dab2e`, read with the staged drafts of revision 51, raised four findings on this specification, six on `json-output.md`, one on `cli.md`, whose section 13 lists it, and eight on `docs/guide/stability.md`, whose section 9 lists them: two of priority 1, fourteen of priority 2 and three of priority 3. Each was checked against the sources below, and each one holds:

- the plan, `json-output.md`, `stability.md` and the API spike;
- serde_json 1.0.154, whose default parser of floating-point numbers is best effort, while its `float_roundtrip` feature reads the nearest double; ciborium 0.2.2, which gives a tagged value to `deserialize_any` as an enum of one value and a bignum as an integer of 128 bits; and Serde's `IgnoredAny`, which takes both;
- the Rust Reference on dyn compatibility, and the Cargo SemVer guide on trait items.

A scratch crate outside the repository, with the stub, ciborium 0.2.2 and serde_json 1.0.154 with and without `arbitrary_precision`, reproduced every case that the review reported: `{"$serde_json::private::Number": "60"}` as a candidate's confidence read before the version and was refused after it, and in an entry of a newer outcome came back as `60`; with the feature, `1e400` in a member that no type reads was refused before the version and read after it; `1.2234567890123456789` came back as `1.2234567890123456` without the feature and as `1.2234567890123458` with it, the nearest double, which `float_roundtrip` also gives; a CBOR tag and 2^64 before a version of 2.0 gave a type error; a detection of 2.0 with an integer key after its version gave the version error only when its document's version came first; a `source_failed` record without `source_failure_kind` and an `unknown_format` record with one read; a completeness with complete statuses, no first reason and one reason omitted read, with `is_complete()` true; two parts whose first kept reasons both differed read with one reason omitted; and incomplete attachments read with no reason at all. The spike's tests written then failed: two of the five of the new `tests/private_numbers.rs`, the three new tests of `tests/neutral_values.rs`, and the five of the new `tests/record_rules.rs`. The other three of `tests/private_numbers.rs` pin what already held: the number in a kept member, a map of that name beside another member, and the nearest double. The maintainer chose the answers to four findings, two of them here (section 12) and one of them an amendment of R12 through GS.4. The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The contracts changed as follows:

| Finding | Change | Where |
|---|---|---|
| An object of the private map's shape read as a confidence of 60 before the version, was refused after it, and came back as a number from an entry's payload (priority 1) | The map is its number only where no type is known: a catch-all, a kept member and a member that no type reads; a typed member takes it as the object it is, before the version as after it, and the form states the restriction (the maintainer's choice) | 12; guide 2, 10, 11 |
| With `arbitrary_precision`, `1e400` in a member that no type reads read after the version | Such a member is walked by the form's own walker, which reads the private map's number and refuses what JSON does not carry | 12; guide 2, 10 |
| The two builds wrote different doubles for `1.2234567890123456789` | Through the map, the correctly rounded nearest double; serde_json's default parser is best effort, and `float_roundtrip` gives the same; a test pins the decimal (the maintainer's choice) | 12; guide 2, 11 |
| A CBOR tag and 2^64 before a version of 2.0 gave a type error, and the order of a document's members decided between two errors of a nested record | The neutral form holds a tagged value and an integer beyond 64 bits, refused once the version is known, and keeps a name that is not a string in its place | 12; guide 2, 4.5, 10 |
| A `source_failed` record without `source_failure_kind`, and an `unknown_format` record with one, read | A source failure holds `source_failure_kind`, and no other known kind holds it or `operating_system_error_code` | 10.2; guide 4.4, 10 |
| Section 7.2 of the guide promised no text of unbounded length in a record read back | The promise holds for the record that a probe builds | Guide 7.2 |
| One reason omitted beside no first reason gave `is_complete()` true, and one omission covered two changed first reasons | Each first reason that the kept reasons lack or change is counted on its own, and a count above 0 needs a first reason | 5.3; guide 7.2, 10 |
| Incomplete attachments read without any reason | The rule named the three sections already; the stub's check now covers the attachments | The stub |
| The comparison of the first kept reason left out the feature | Compared in its feature too | 5.3; guide 7.2, 10 |
| A new provided method could make `dyn PositionalSource` unusable | A provided method keeps the trait dyn compatible, and gets a distinct name | 14; `stability.md` 2.2 |

**Found while revising the sixteenth review:**

- **A tagged value and 2^64 after a version of 1.0,** in a member that no type reads, read: Serde's `IgnoredAny` takes an enum and an integer of 128 bits, while the same member before the version failed. The walker of such a member refuses both, in either order.
- **The stub had no `Part::Attachments`,** so its check of the statuses could not cover the attachments status that it holds. The part joins the declared order after the chapters.
- **The stub's reasons had no feature,** so the comparison of the feature could not be shown. It gains `ReasonKind::FeatureDisabled`, `Reason::feature()` and `Feature`, with `Zlib` and a catch-all.
- **The stub's `ErrorRecord` had no `operating_system_error_code()`,** which section 10.2 lists; it gains one, from `raw_os_error()`.
- **A tagged value or 2^64 in an entry of a newer outcome** is refused by Serde's own buffer of the members that the entry keeps, with Serde's message, before the kept value sees it. It is refused, as the rule asks, and task 11 decides whether the skeleton keeps such members without that buffer.
- **The fifteenth review's wording,** "the number that a build without the feature reads", was true only with `float_roundtrip`, so the maintainer's second choice corrects it.
- **Fixtures of the stub** set `source_failed` without `source_failure_kind`, in `tests/archive.rs`, `tests/consistency.rs`, `tests/document.rs`, `tests/nested_versions.rs`, `tests/own_checks.rs`, `tests/version_first.rs` and `tests/writer.rs`. They now carry `"source_failure_kind": "not_found"`.

**Choices made without asking in the sixteenth review,** each open at the gate named:

- A tagged value and an integer beyond 64 bits refused as values that JSON does not carry, rather than read as another value (G2.3).
- A name that is not a string kept in its place in a held map (G2.3).
- A map named like the private number beside another member kept as a map (G2.3).
- `operating_system_error_code()` refused beside a known kind other than `SourceFailed`, as `source_failure_kind()` is (G2.3).
- A new provided method named apart from the methods of common traits, beside the rule of dyn compatibility (G2.3).
- The stub's `Feature` with `Zlib` and a catch-all, and `FeatureDisabled` among its four reason kinds (task 11).

**The seventeenth review.** On 2026-11-24 the maintainer's review of revision 52, staged on top of `51dab2e`, found four defects of the spike's reader, three of them filed against `json-output.md` and one against the stub's `agreement.rs`, and eight findings on the contracts: two on `json-output.md`, one on this specification, three on `cli.md`, whose section 13 lists them, and two on `stability.md`, whose section 9 lists them; one of priority 1, six of priority 2 and five of priority 3. The review noted that both spike suites passed. Each finding was checked against the sources below, and each one holds:

- the plan, `json-output.md`, `stability.md` and the API spike;
- ciborium 0.2.2, whose `deserialize_any` gives a tag as an enum, while its requests of a typed value, such as `deserialize_map`, `deserialize_str` and those of integers, drop a tag with `Header::Tag(..) => continue` ([source](https://docs.rs/crate/ciborium/0.2.2/source/src/de/mod.rs));
- serde_json 1.0.154, whose `deserialize_any` reads a number with `parse_any_number`, which with `arbitrary_precision` gives the private map, while a typed request reads it with `parse_integer`, which never does ([source](https://docs.rs/crate/serde_json/1.0.154/source/src/de.rs));
- the Rust Reference on dyn compatibility: a dispatchable function has no type parameters, "although lifetime parameters are allowed", and neither an `async fn` nor a return of `impl Trait` ([traits](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)).

A scratch crate outside the repository, with the stub, ciborium 0.2.2 and serde_json 1.0.154 with and without `arbitrary_precision`, reproduced every defect: with the feature, `"disposition": 1.25` was refused with the version first and read with the version last; a confidence of 60 in CBOR tag 42 read with the version first and in a standalone `Candidate`, and was refused with the version last; a tagged value and 2^64 before a nested detection's version of 2.0 in a document of 1.0 gave the version error with the document's version first and malformed input with its results first, and `1e400` with the feature gave the version error in both orders; a `LimitRecord` with no first reason and one reason omitted read alone and in an `ErrorRecord` without a partial report. It also confirmed what the review stated: JSON `18446744073709551617` in a member of a future entry came back as `1.8446744073709552e+19` in both builds, and a CBOR bignum there was refused. The spike's tests written then failed: two of the three new tests of `tests/private_numbers.rs`, the three new tests of `tests/neutral_values.rs`, and the new test of `tests/record_rules.rs`; the third of `tests/private_numbers.rs` pins the double of an integer beyond 64 bits, which already held. The maintainer chose the answers to two findings, one of them here (section 12). The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The contracts changed as follows:

| Finding | Change | Where |
|---|---|---|
| With `arbitrary_precision`, a held disposition of `1.25` read as an empty disposition with the version last and was refused with the version first (priority 1) | No object of a known type has a member named `$serde_json::private::Number`; one that has it is malformed input in every build and either order (the maintainer's choice) | 12; guide 2, 10, 11 |
| A tag around a confidence read with the version first and in a standalone `Candidate`, since ciborium drops a tag on a typed request | The reader asks the format for every value with `deserialize_any` and reads it as the type asked for, so a tag fails wherever it stands, around a value of a known type too | 12; guide 2, 10 |
| A tagged value, 2^64 and, with the feature, `1e400` before a nested record's version gave the version error, depending on the order of the parent's members or in both | Before a nested version, each value that JSON does not carry is malformed input, as the table of guide section 2 states, and section 4.5 of the guide says so | 12; guide 2, 4.5, 10 |
| A `LimitRecord` with an omitted reason and no first reason read alone and in an error record | The record checks that rule itself, wherever it is read | 5.3; guide 7.2, 10 |
| The guides used `0.1.0` as the baseline of the required members, and the reader advice left out the migration of a lower major | The first version of each schema major, as plan section 8.8 and `stability.md` section 5.3 say, and the advice names the migration | 14; guide 5.2, 9 |
| The rule of 64-bit integers did not say when a JSON integer is refused and when it loses precision | A CBOR bignum fails everywhere; a JSON integer beyond 64 bits is the nearest double where no type is known and fails where a type requires an integer | 12; guide 2, 10 |
| The trait rule gave `where Self: Sized` to a method generic only over lifetimes, which a trait object can call | Only type parameters, `Self` outside the receiver and an opaque return type call for the bound | 14; `stability.md` 2.2 |

**Found while revising the seventeenth review:**

- **An enum written as an object with a second member** was refused with the version first, where serde_json checks the object's end, and read as its first member with the version last, where the held reader did not. A copy of the staged revision 52 in a scratch crate showed it, with `{"Unrecognized": "x", "extra": 1}` as a header state. The reader now reads such an object as exactly one member and refuses a second, in either order; `tests/version_first.rs` checks it.
- **A tag around a whole record or an enum** read with the version first for the same reason as around a number; it fails now as well.
- **The trait rule** also needed the opaque return types that the Reference lists, an `async fn` and a return of `impl Trait`.
- **2^64 or a tag in an entry of a newer outcome** is now refused with the form's own message, before Serde's buffer of the kept members sees it, which the sixteenth review left to task 11.
- **The sixteenth review's walker** of a member that no type reads is gone: Serde's `IgnoredAny` walks such a member under the strict reader's rules, which now refuse the values that it took. The held reader's own handling of options, newtypes and enums is gone too, since the strict reader no longer asks for them.
- **A fixture of the stub,** in `tests/report.rs`, counted reasons omitted without a first reason, which the record now refuses; it gains one.

**Choices made without asking in the seventeenth review,** each open at the gate named:

- Every value read with `deserialize_any` and the type's request told to the visitor, rather than a check in each typed request (G2.3, task 11).
- An enum written as an object read as exactly one member (G2.3).
- The private map of a number that is not finite refused in every map of no known type that is read strictly, before a nested version included (G2.3).
- The opaque return types named in the trait rule (G2.3).

**The eighteenth review.** On 2026-11-24 the maintainer's review of revision 53, as staged, found six defects of the spike's reader, all filed against `json-output.md`, and nine findings on the contracts: five on `json-output.md`, two on this specification, one on `stability.md`, whose section 9 lists it, and one on `cli.md`, whose section 13 lists it; three of priority 1, nine of priority 2 and three of priority 3. The review noted that both spike suites passed. Each finding was checked against the sources below, and each one holds:

- the plan, `json-output.md`, `stability.md` and the API spike;
- serde issue [#2186](https://github.com/serde-rs/serde/issues/2186), "Avoid lossy buffering in `#[serde(flatten)]`": a type with a flattened field holds every map entry that it does not know in memory and reads the flattened value from them at the end, and the issue proposes a map that hands the remaining members on instead;
- the Rust Reference on dyn compatibility, whose dispatchable functions have no type parameters, "although lifetime parameters are allowed" ([traits](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)), and on generics, by which items "may be parameterized by types, constants, and lifetimes" ([generics](https://doc.rust-lang.org/reference/items/generics.html)); rustc 1.100.0 refuses `&dyn Source` once `Source` has a provided `fn preview<const COUNT: usize>(&self)`, with E0038, "method `preview` has generic type parameters", and accepts a method generic only over a lifetime.

A scratch crate outside the repository, with the stub, ciborium 0.2.2, serde_json 1.0.154 with and without `arbitrary_precision` and `float_roundtrip`, and an allocator that counts the peak of memory in use, reproduced every defect in all three builds: an `ok` document read with one reference omitted beside an empty record, and `is_complete()` was true; `{"kind": "integer", "integer": {"$serde_json::private::Number": "60"}}` read alone and in a report's tag and came back as `"integer": 60`, and the same map read as a chapter's `parent` and a binary value's `size`; a tag value read alone and one in a report's tag took the private name beside `kind` and dropped it; tag 42 around a whole `Detection` read with its version first and last, and around a standalone `EntryOutcome` of `ok`; the private name before a nested detection's version of 2.0 in a document of 1.0 gave its own error in both orders; `27666741684376230221` came back as `2.7666741684376228e+19` in the default build and as `2.766674168437623e+19` with either feature; and an ignored member `{"$serde_json::private::Number": [...]}` of 200,000 numbers after the version held about 12 MB in a generator and a report, where the same member of another name held under 2 KB. It also confirmed the contract findings that it could run: serde_json's limit of 128 levels refused a document of 1.1 whose entry of a newer outcome held 130 nested arrays, and a document of 1.1 whose `generator` held another member read with its version and came back without it. The spike's tests written then failed: the new tests of `tests/record_rules.rs` and `tests/neutral_values.rs` and the three new tests of `tests/private_numbers.rs`. The maintainer chose the answer to one question, which a finding raised (section 12). The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The contracts changed as follows:

| Finding | Change | Where |
|---|---|---|
| An `ok` document read with one reference omitted beside complete statuses and an empty record (priority 1) | A record that counts an omitted reference has `RetainedData` exhausted and the first reason of a part that finds references, which it checks wherever it is read | 5.3, 6.12; guide 7.2, 10 |
| The private map read as a tag's integer, a chapter's `parent` and a binary value's `size` in both builds, and a tag value read alone dropped the private name beside its kind (priority 1) | A value kept before its type is known stays as written and is read into its type strictly; every type read alone is read strictly | 12; guide 2, 6.2, 10 |
| Tag 42 around a whole detection read in either order, and around a standalone entry outcome | The outermost value is asked for with `deserialize_any` too, and a root record in a tag fails at once | 12; guide 2, 10 |
| The private name before a nested version gave its own error, where the table puts the version error first | The name is refused once the record's type is known, after the nested version error, as the table orders it | 12; guide 2, 4.5 |
| A JSON integer beyond 64 bits came back as the nearest double only with `arbitrary_precision` or `float_roundtrip` | The rule says so, as it does for decimals | 12; guide 2, 10 |
| An ignored member of the private name after the version was held whole | Its value streams to its type, while the reader notes whether it spells a number that is not finite | 12; guide 2 |
| The malformed input refused an enum written as an object of more than one member, which the guide's own records of a `kind` are (priority 1) | That rule is the stub's, for Serde's externally tagged form, and leaves section 10 of the guide; the public form's enums follow guide section 6.2 | guide 2, 10, 11 |
| Four provenance members were given the type of their value | The notation and the four rows give the provenance beside the value, as a string | guide 7.1, 7.3, 7.4 |
| Section 14 rejected another major unconditionally, and section 12 let a failure of the format's reader come first wherever it stands | A newer reader applies a documented migration of a lower major; the reader's failure comes first only before the version | 12, 14 |
| The compatibility rule named only the records of the first version of a major | It names a record of any earlier minor of the same major, such as the payload of a kind new in 1.1 | 14; guide 9 |
| The trait rule left out const parameters, which make a trait not dyn compatible | Type and const parameters call for `where Self: Sized`; lifetimes do not | 14; `stability.md` 2.2 |
| The flat trees were said to fix the depth of a whole document | The bound covers what the schema defines; an unknown value kept unread has the depth that its writer gave it | baseline, 12; guide 5.9 |
| An unknown string of an enum was said to pass a whole document through an older reader intact | Only the value, the kinds and the payloads that a catch-all keeps pass through | guide 6.1 |

**Found while revising the eighteenth review:**

- **Serde's `flatten` held every unknown member** of an entry, a detection and an error record until the record's end, whatever its outcome, as serde issue #2186 describes: the scratch crate measured about 21 MB for an ignored array of 200,000 numbers in a detection of a known outcome, with either name. Asked, the maintainer chose to hold such a member only until the outcome is known (above); the stub reads the three records through a map of its own that sees which members the derive passes by (`src/kept/outcome.rs`), the scratch crate measured under 0.5 KB, and `tests/payloads.rs` checks what is kept and what is passed by.
- **The private name beside a kind in a report's tag** was dropped as in a standalone tag value, since the tag's node was kept and its members read without the strict reader.
- **The seventeenth review's note** that a tag around a whole record or an enum now fails held only for a value below the outermost one.
- **Serde's own value deserializers,** such as `MapDeserializer` and `StringDeserializer`, answer the newtype request for the scope with the value itself. Once every enum asks for its scope, a tag value read from `MapDeserializer` failed, so the request now takes a map, a string or a number given in answer as the value read alone.
- **The stub lacked `Limit::RetainedData`,** which the rule of an omitted reference names; it gains the limit, with its default of 16 MiB, between the working memory and the streams in the declared order.
- **`src/model/tags.rs` passed 500 lines** with the strict reading of its enums, so `TagKey` moved to `src/model/tag_key.rs`.
- **A fixture of the stub** in `tests/report.rs` counted an omitted reference without the retained data exhausted; it now names the limit and discovery's first reason.
- **The count of the seventeenth round,** 167 tests, was one short: revision 53 runs 168 tests and 8 doc tests with all features.

**Choices made without asking in the eighteenth review,** each open at the gate named:

- The private map's value streamed to its type, rather than the guarantee qualified (G2.3).
- A root record in a tag refused at once, before its version, as an array is (G2.3).
- Every type read alone through the strict reader, an enum included, with the request for the scope answered from a map, a string or a number given in its place (G2.3, task 11).
- A value kept before its type is known read into its type strictly once the type is known, so the private map fails there as in the input (G2.3).
- The reader changed rather than the table for the private name before a nested version (G2.3).
- A part of a newer version accepted as the part that found an omitted reference (G2.3).
- The stub's limit `RetainedData` (task 11).

**The nineteenth review.** On 2026-11-24 the maintainer's review of revision 54, as staged, found twelve issues: nine on the API and the JSON reader, filed against this specification, `json-output.md` and the spike, one on `cli.md`, whose section 13 lists it, and two on the stability rules, filed against this specification, `stability.md` and `json-output.md`, whose section 9 of `stability.md` lists them too. The review gave no priorities and noted that both spike suites passed. Each finding was checked against the sources below, and each one holds:

- the plan, `json-output.md`, `stability.md`, `cli.md` and the API spike;
- serde_derive 1.0.229, whose `remote` derive gives the type that it reads inherent functions `serialize` and `deserialize` of the item's own visibility, and serde 1.0.229, whose value deserializers, such as `SeqDeserializer`, `MapDeserializer` and `EnumAccessDeserializer`, hand a newtype request on to `deserialize_any`;
- the Rust Reference on dyn compatibility, whose dispatchable functions have no type parameters, "although lifetime parameters are allowed", and "do not use `Self` except in the type of the receiver" ([traits](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)); rustc 1.100.0 dispatches `fn item(&self) -> Option<Self::Item>` and a provided method bounded on `Self::Item` through `&dyn Items<Item = u8>`, refuses `&mut dyn Source` with E0038 once `Source` has a provided `fn copy_from<'other>(&mut self, other: &'other Self)` or a provided method returning `Option<Box<Self>>`, accepts the first with `where Self: Sized`, and dispatches a provided method generic only over a lifetime that does not use `Self`.

A scratch crate outside the repository, with the stub, serde 1.0.229 and serde_json 1.0.154 with and without `arbitrary_precision` and `float_roundtrip`, reproduced every reader finding in all three builds: `Generator::deserialize` read `["catalog", "1"]`, which `<Generator as Deserialize>::deserialize` refused; through `SeqDeserializer`, `[{"titles": []}]` failed as a chapter and `["unused", {"name": "catalog", "version": "1"}]` read as a generator; a limit record of `exhausted` and `first_stopped` alone read and came back with `"first_reasons": []` and both counts at `"0"`; a completeness that omitted one reference, with the retained data exhausted, no reason omitted and a truncation as discovery's only reason, read; a frame rate without its provenance and a provenance without its frame rate read and came back as written; `{"kind": "integer", "integer": "oops", "extension": null}` failed on the null, and without the null the integer's error had no line and column; `1.25` read as a `Document` or a `MediaReport` failed as no object without `arbitrary_precision` and as a root record without `schema_version` with it; the rational `1/2` read from a standard map with `u64` parts and failed with `u128` and `i128` parts; and an entry of a newer outcome kept `{"$serde_json::private::Number": "x", "café": 1}` and wrote it back. An input that cannot be opened gave an entry of `error`, `index`, `input` and `outcome`, with no `detection`. The spike's tests written then failed on a copy of revision 54: the five tests of `tests/entry_points.rs`, the enum's among them, which read `Incomplete` there through the derive's inherent `DetectionStatus::deserialize`; the new tests of `tests/record_rules.rs` and `tests/own_checks.rs`; the test of `tests/data_enums.rs` that reads a kind's members as they come; and the doc test of `document::contents`, which compiled there. The maintainer chose the answer to one question, which a finding raised (section 12). The amendments change the approved specification, so the joint review of G2.3 confirms them (plan section 1.2). The contracts changed as follows:

| Finding | Change | Where |
|---|---|---|
| `Generator::deserialize`, the derive's public inherent function, read the positional array that the trait refuses | Every type of the form derives `Deserialize` on a private mirror inside a block, so no inherent function stands beside the traits | 3.3; spike |
| A sequence of Serde's `SeqDeserializer` passed for the strict reader's answer to the request for the scope, so a valid chapter array failed and a forged one read as a generator | The strict answer is an enum whose identifier is a private static, recognized by its address; a sequence given in answer is a value read alone | 3.3, 12 |
| A limit record without `first_reasons` and its counts read, and came back with defaults | Every member of the record is required on input | 12; guide 5.2, 7.2 |
| A reference omitted without the part's `LimitExhausted` reason naming `RetainedData`, kept or counted | The completeness checks that the reason is kept, is the part's first, or is counted beyond the first reasons that the kept ones lack | 5.3, 6.12; guide 7.2, 10 |
| A value and its provenance read apart, and came back so | Reading refuses one without the other | 6.1, 12; guide 7.1, 10 |
| A known tag kind kept its whole map before reading it: a later null came before the integer's error, which had no place in the input | The members before the kind are kept; once it is known, a known kind reads its members as they come | 12; guide 2, 6.2 |
| `1.25` at the root failed as no object without `arbitrary_precision` and as a root record without its version with it | As the maintainer chose, the map of a number at the root is that number, so the root is no object in every build | 12; guide 2, 11 |
| An integer within 64 bits given as 128 bits failed as one beyond them | It reads as the integer it is; only one beyond 64 bits fails | 12; guide 2 |
| The rules said that no version writes the private name and every name is ASCII, while a catch-all keeps and writes back both in a payload | The rules hold for the names that the schema defines; a payload that a catch-all keeps is written back with its names as read | 12; guide 2, 5.1 |
| The trait rule asked a bound of `fn item(&self) -> Option<Self::Item>`, which is dispatchable, and none of `fn copy_from<'other>(&mut self, other: &'other Self)`, which is not | One test: a method without type or const parameters, with a dispatchable receiver, no other use of `Self` and no opaque return type stays dispatchable; every other carries the bound | 14; `stability.md` 2.2 |
| The minor-version rules let an older reader drop a member of a new outcome or kind, which its catch-all must keep | An optional member of a known record may be dropped; a member of a new outcome or kind is kept and written back | 14; guide 9; `stability.md` 5.3 |

**Found while revising the nineteenth review:**

- **The stub's report and stream wrote `bit_rate` without `bit_rate_provenance`,** which the guide pairs; both gain the member, and the check covers it.
- **Three more members of version 1.0 defaulted on input:** a tag set's `superseded`, the H.264 details' `picture_parameter_sets` and the ISO base media details' `tracks`, which the writer also left out when it was empty. All three are required and always written.
- **A type read alone with `arbitrary_precision`,** such as `1.25` read as a `Generator`, a `TagValue` or an `EntryOutcome`, fails as an object of the private name or as a map, where a build without the feature fails it as a floating-point number. Both are malformed input, and the order of the failures turns on it only at the root, so these keep the rule of a known type.
- **The fixtures of the spike's tests** lacked members that are now required: 49 records in 17 files without their first reasons or counts, four tag sets without `superseded`, two sets of ISO base media details without `tracks`, and one report with a bit rate but no provenance.
- **The name that `serde(remote)` takes is a string literal,** which R33 allows only where Rust accepts nothing else, and which the structure check found as a macro argument; the call sites now write it in the attribute `#[form(remote = "Name")]`, which the macro consumes, where the check allows it as in any attribute.
- **The macro defines the types,** so it stands in `src/form.rs`, built in every build, rather than in the strict reader, which only a build with `serde` has. A doc test in a type's own docs ran twice, since the macro copies them to the mirror, so the compile-fail test of `Generator` stands in its module's docs.
- **The scratch crate of the eighteenth review** fed records without their counts; with them added, its cases behave as after that review in all three builds, and the ignored member of 200,000 numbers peaks under 2 KB.

**Choices made without asking in the nineteenth review,** each open at the gate named:

- The private mirror derived through `serde(remote)` inside a block, with the name in a consumed attribute, rather than a reader written by hand (task 11).
- The strict answer as an enum whose identifier is compared by address, rather than a reserved name that input could spell (G2.3, task 11).
- An enum given in answer to the request for the scope refused as a value that JSON does not carry, rather than read alone (G2.3).
- A kind's member before `kind` still held, its error placed where the kind is read (G2.3).
- The number at the root only, alone and nested; a type read alone below no root keeps the rule of a known type (G2.3).
- An integer within 64 bits taken as unsigned when it is not negative and as signed otherwise, as JSON's reader gives it (task 11).
- `bit_rate_provenance` added to the stub's report and stream (task 11).
- The siblings' lists and flag made required, and `tracks` always written (G2.3).
- The names of a kept payload written back as read, with the rule stated, rather than refused (G2.3).

**The guidelines checklist.** On 2026-11-25, plan Phase 2, task 6 checked this specification at revision 55 against the 54 items of the Rust API Guidelines checklist, as [`api-guidelines-checklist.md`](api-guidelines-checklist.md) records item by item: 26 met, 15 amended, 3 deviations and 10 not applicable. The maintainer chose one name, kept the license of R13, and chose to amend this specification where it fell short, with each change listed here and confirmed at G2.3:

| Item | Finding | Change | Where |
|---|---|---|---|
| C-WORD-ORDER | `UnderivableOutcome` broke the verb-object-error order of the standard library's error types | Renamed `DeriveOutcomeError`, as the maintainer chose | 3.2, 3.3, 12 |
| C-COMMON-TRAITS | `Copy`, `Ord`, `PartialOrd` and `Default` were not fixed, while accessors returned `Seconds`, `Size` and `Confidence` by value and `Rational` and `Seconds` were ordered | `Copy` for ten value types, `Ord` and `PartialOrd` for six, `Default` with `new()` for `Prober` and `Limits`, each with the reasons for the types left out; `Clone`, `PartialEq`, `Eq` and `Hash` named for `Limits`, `Detection`, `ErrorRecord`, `DeriveOutcomeError` and the document types | 3.3 |
| C-COMMON-TRAITS | `MatroskaDetails::stored_duration()` returned a `FloatingPointValue` by value, which holds an enum with a catch-all and so is not `Copy` | It returns `Option<&FloatingPointValue>` | 11.4 |
| C-GOOD-ERR | `DeriveOutcomeError` was not said to be `Send`, `Sync` and `'static`, and no rule gave the style of an error's text | Both stated: lowercase unless a proper name begins it, no punctuation at the end, as `cli.md` already writes | 3.3 |
| C-RW-VALUE | Only `probe_reader` said that it takes `&mut reader` | Every entry point that takes a reader or a source says so, blocking and async | 4.1 |
| C-QUESTION-MARK | Scenario 15.6, which becomes a shipped example, called `expect`, which the workspace lints deny in examples | The refusal is passed on with `?` once the document is closed | 3.4, 15.6 |
| C-FAILURE, C-LINK | Only Tokio's panic was stated (9.2), and no rule asked for an "Errors" section or for links | The rules of the rustdoc, which also restate how plan section 10 and section 3.2 meet C-CRATE-DOC, C-EXAMPLE and C-HIDDEN | 3.4 |
| C-CTOR | `Limits` had `default()` without `new()` | `Limits::new()`, the same value | 3.3, 4.5 |
| C-INTERMEDIATE | `DeriveOutcomeError` kept the input and the record it was given and gave neither back | `input()`, `report()`, `detection()`, `into_report()` and `into_detection()` | 12 |
| C-CUSTOM-TYPE | `Resolution::found(source, identity: Option<SourceIdentityToken>)` took an `Option` | `found(source)` and `found_with_identity(source, identity)` | 13 |
| C-SEALED | A sealed trait was not said to state that it is sealed | Its rustdoc says so | 14 |
| C-STRUCT-BOUNDS, C-DEREF, C-OVERLOAD | Met by the stub and never stated | Stated | 3.3 |
| Macros | The crate was never said to export no macro | Stated, so the five items on macros do not apply | 3.2 |
| C-CASE, with R32 | `Chromaticity::x()` and `y()` are names of a single letter, which R32 forbids, though RFC 430 allows them | `x_coordinate()` and `y_coordinate()`, with their provenance, and the members of `json-output.md` section 7.4 after them | 6.5; guide 7.4 |

**Deviations,** each with its decision: C-METADATA leaves out the `authors` field, which Cargo's manifest reference marks deprecated (plan Appendix C.2.1); C-STABLE names futures-io 0.3 in `asynchronous::futures`, which G16.1 decides for 1.0 and plan Phase 16 now names; C-PERMISSIVE recommends `MIT OR Apache-2.0`, while R13 fixes Apache-2.0, which the maintainer kept.

**Beyond this specification,** the same check marked a breaking change in `CHANGELOG.md` with **Breaking** (C-RELNOTES), which `stability.md` section 1 and plan section 10 state, for G2.4.

**The stub.** The spike follows what its stub holds: `DeriveOutcomeError` with its five accessors, tested in `tests/catch_alls.rs` and `tests/forwarding.rs` and shown `Send`, `Sync` and `'static` there; `Limits::new()`, tested in `tests/bounds.rs`; and the example of section 15.6, which its program type-checks, word for word.

**Choices made without asking in the checklist,** each open at the gate named:

- The ten `Copy` types, the six ordered ones and their orders, and `Default` for `Prober` and `Limits` only, with no `Default` for the option enums, whose defaults belong to their options (G2.3).
- The accessors of `DeriveOutcomeError`, after `Error::partial_report()` and `into_partial_report()` (G2.3).
- `x_coordinate()` and `y_coordinate()` as the spelled-out names, rather than `chromaticity_x()` or another form (G2.3).
- `found_with_identity` as the second constructor's name (G2.3, and Phase 14, where lookup ships).
- The scenario of section 15.6 ending the scan on a refusal and returning its error after the document, rather than collecting the entries first, which would hold every report at once (G2.3).
- The style of an error's text, the rules of the rustdoc of section 3.4, and Rust's `missing_debug_implementations` lint, which rustc allows by default, denied for the library in task 11 (G2.3, task 11).

**The skeleton's first slice.** On 2026-11-25, plan Phase 2, task 11 began the skeleton in the library, in three slices as the maintainer chose. The first, the data model, holds every type of sections 5, 6, 8, 10.1, 10.2 and 11.1 to 11.3 with its accessors, `Display` and rustdoc, without the serialized form, the entry points, the options or the async surface, which the second and third slices add. It ports the stub of `spikes/api-scenarios/` where the stub matches this specification and writes the rest from it. Its tests build model values through constructors that only test builds have, as the maintainer chose; the library's own way of building a report comes with Phase 3, task 13. Writing it changed no signature of this specification.

**The review of the first slice.** On 2026-11-25 the maintainer's review of the first slice found twelve issues. Ten were places where the skeleton fell short of this specification, `cli.md` or the plan, and were fixed to them; two needed a decision, which the maintainer made:

- **Decided: whether a stream has sample descriptions.** The skeleton could not tell a format without sample descriptions from a count that was not read, since `sample_description_count()` is absent for both, and it derived the state from `is_fully_examined()`, so a Matroska track cut short gave `Unknown` where section 6.3 asks for `None`. The maintainer chose to add `Protection::has_sample_descriptions()`, a flag that the format decides, to section 6.3 and to `json-output.md` section 7.3, rather than amend section 6.3 to the derivation.
- **Decided: a path where the platform has no exact form.** The skeleton kept the standard library's own bytes of a path as `unix_bytes` on every platform but Unix and Windows. The standard library leaves that form unspecified and unfit to keep, and it named WASI's bytes wrongly, since WASI has its own specified conversion. Unix and WASI now write their bytes and rebuild from them, and Windows its units. On any other target the maintainer chose a lossy path without a raw form, so `<name>_lossy` may stand alone (sections 6.15 and 12; `json-output.md` section 5.8; plan section 8.8). The alternatives were a library that refuses to build on such a target, which would lose WebAssembly without WASI, and the bytes as they were.
- **Fixed to this specification:** `cc_media_probe::error::Reason`, which section 3.2 lists, re-exports the one of `completeness`. `FormatDetails` and `CodecDetails` have `as_str()` (section 1, rule 7; section 11.1). `SupportLevel` has its catch-all and `as_str()`, as a model type with its own serialized form (sections 1, 3.3 and 6.4). `stream_tags(index)` gives no tags for an index without a stream, where a wildcard had matched (section 6.9). `UtcTime::to_system_time()` is absent where the platform's `SystemTime` cannot hold the instant exactly, where on Windows it had given a neighboring instant (section 6.1). A source that could not be opened has the message of `cli.md` section 8.6, `the source could not be opened`, where it had `the source failed` (section 10.1). `ErrorRecord::cause_messages()` ends where a cause repeats, where a cyclic chain had looped (section 10.2). `From<Error>` moves the partial report, where it had copied it (section 10.1). Hashing a tree of chapters or tags writes its node count first, so that one tree's data is never the start of another's, as the standard library's guidance on prefix collisions asks (section 3.3). The plan's gate diagram keeps a spike until its replacement exists, as plan section 1.2 says.

**The second review of the first slice.** On the same day the maintainer's second review of the slice found twelve issues, all of which hold. The library built on the host, and on the targets of WASI and Windows, but two targets beyond the three hosts of plan section 9.8, which this specification does not preclude, failed: WebAssembly without WASI denied the unused hexadecimal helpers, and UEFI's `raw_os_error()` gives a `usize`, which `operating_system_error_code() -> Option<i32>` could not take. Four issues needed a decision, which the maintainer made:

- **Decided: the operating system's code is text.** On UEFI the code is a `usize` status, whose error statuses have the high bit set, so a cast to `i32` would lose them. The maintainer chose `operating_system_error_code() -> Option<&str>`, the code in canonical decimal, and a string in `json-output.md` section 4.4 (section 10.2). The alternatives were an `i32` that is absent where the code does not fit, an `i64`, which fits no UEFI error status either, and a typed code of each platform.
- **Decided: the cause chain is bounded.** `std::ptr::eq` on two `&dyn Error` compares their addresses and vtables, and Rust may give one type several vtables and several types one, so the rule of section 10.2 could repeat a message, cut a valid chain or, for a cycle whose vtables differ, never end, and its scan of every earlier cause was quadratic. The maintainer chose to follow at most 32 causes and to leave out a cause whose address and message equal those of a cause already listed (section 10.2). The alternatives were the bound alone, which repeats a cycle's messages up to it, and the bound with a stop at the first repeat, which cuts off the causes below a wrapper at its cause's address with its message.
- **Decided: Hermit, SOLID and Xous keep a path's bytes.** Their `std::os` modules give a path's bytes through `OsStrExt` and `OsStringExt`, stable since Rust 1.0, as Unix's do, while the skeleton gave them no raw form. The maintainer chose to cover them and to check them once with nightly's `-Z build-std`, rather than cover them unchecked or keep a policy of Unix, WASI and Windows alone (section 6.15). Hermit and Xous compile; the standard library itself does not compile for SOLID on that nightly, where it names a constant that SOLID's bindings lack, and its 1.100.0 source has the same line, so the branch of SOLID rests on the standard library's source alone.
- **Decided: a timecode counts at least one frame a second.** `Timecode::label()` counted a nominal rate of 0 as 1, so frame 1 was labeled `00:00:01:00` while `nominal_frames_per_second()` gave 0. The maintainer kept the `u64` of section 6.3 with a bound of 1, which the constructors and the reader enforce, rather than a `NonZeroU64`, which would change an approved signature.
- **Fixed to this specification:** the hexadecimal helpers are compiled only where a path has an exact form, and the fallback that rebuilds no native path has no unused `self`, so WebAssembly without WASI builds under the workspace's lints. The report's fixture, of Matroska, held the protection of an ISO track with two sample descriptions; its streams now hold a Matroska track's, and reading a report checks the flag against its format (section 6.3). The spike's reader refused a lossy path's flag alone, which section 12 and `json-output.md` section 5.8 read on every platform; it reads it now, and the spike's tests say so. A fixture of the primary input's failure carried an attempted identity, which belongs to a requested companion (`json-output.md` section 4.4); a companion's failure now carries one. The foreign path of a test held raw data that decoded to neither its display string nor any path. `cli.md` sections 7 and 10 still required a raw form beside every lossy input and called the JSON contract a draft, and `json-output.md` sections 6.1 and 7.14 lacked the standalone values of `SupportLevel` and `SampleDescriptionState` and the flag alone of a source entry.

**The third review of the first slice.** On the same day the maintainer's third review of the slice found ten issues, all of which hold. One needed a decision, which the maintainer made:

- **Decided: the indexes of sample descriptions are bounded.** No rule refused an index of 0, a repeated or descending one, or one beyond the declared count, so a count of one beside an entry at index two made `sample_description_state()` give the entry's state where section 6.3 promised `None`. The entries of `sample_descriptions()` now rise strictly from 1 and lie within the count when it is present, and the maintainer chose to bound a declaration's `sample_description_index()` the same way, without comparing an entry's state with the declarations, which the retained-data limit can leave apart (section 6.3; `json-output.md` sections 7.3 and 10). The alternatives were the entries alone, and both with a check that a `Declared` entry has a declaration naming its index and a `Clear` one none, which would need a rule for a declaration that the limit dropped.
- **Fixed to this specification:** the spike's reader left an operating system's code unchecked in a record of a newer kind, which may hold it with the same meaning, and a lossy path's U+FFFD unchecked beside a raw form of a newer encoding; both are checked now (sections 6.15, 10.2 and 12). `std::iter::successors` asks an item for its successor before it yields the item, so the cause chain asked the 32nd cause for a 33rd; the chain now stops at the bound (section 10.2). `sample_description_state()` scanned the list from its start for each index; it searches the sorted list now. `PortablePath::raw()` promised a raw form on Unix, WASI and Windows for every lossy path, which a path that a platform without an exact form wrote never has; its rustdoc now ties the raw form to the writer (section 6.15). `SampleDescriptionState` in `json-output.md` sections 6.1 and 7.3 now separates the literal `unknown`, which reading refuses in the list, from a state that a newer version wrote, which it keeps. Three fixtures were out of step with sections 5.1 and 6.3: the failure of a single file carried a logical offset and a partial report that nothing had cut short, so its tags are now cut short with the reason `SourceFailed` naming the source, as both conversions of section 10.1 keep; one detection error held a limit's reason, a candidate with its own cause, a hint and a family at once, and is now four errors, one for each ending of section 5.1 that carries them; and the audio and subtitle streams of the report's fixture took the video track's codec and identifiers, and are now an Opus and a WebVTT track of their own, while an embedded stream, which section 6.3 and F14 give only the audio of a type-1 DV stream in AVI, keeps a test of its own.

**Choices made without asking in the first slice,** each open at the gate named:

- The enums whose values come with the phases that fill them, as `json-output.md` section 6.1 has it, hold only their catch-all now: `Speaker`, `StereoLayout`, `AmbisonicChannelOrdering` and `AmbisonicNormalization`; `SourceRole` holds `Primary`, and the companion roles come with lookup (G2.5, and each phase that fills them).
- `NativeScope` is a non-exhaustive struct without members, whose accessors Phase 6 adds (G2.5, G6.2).
- `Confidence` has `value()` and `Display`; its named levels come with the detection inventory (G3.5).
- `SampleDescriptionState::Unknown`, which `sample_description_state()` returns and no list holds, has the name `unknown` (G2.5).
- `Format::support()` gives `Probed` for every format of `0.1.0` and for `IsoBaseMedia`, and `DetectOnly` for `Riff`, whose walker depends on the type; `Format::family()` puts `QuickTime` in the ISO base media family and gives no family for `WebM` (G3.5).
- The library's names of the formats and codecs, such as "ISO base media", "E-AC-3", "MPEG Audio" and "MLP" for Meridian Lossless Packing, and the stream kind that each codec implies (G3.5, and the codec registry of Phase 4).
- The texts for people, none of which is stable: the limits' names, such as "per-stream header limit"; the reason kinds' texts; `Completeness` as "incomplete: discovery stopped by the stream limit", and with a reason that names no limit, its kind's text after "stopped by"; `HeaderStatus` as the state with its identification or cause in parentheses; the error messages, such as "the source failed at byte 1048576" and "the source could not be opened", which leave the cause to `source()` (C-GOOD-ERR); and `Guid` in the registry form with hyphens, its first three fields little-endian, in lowercase and without braces (G2.5).
- `Timecode::label()` skips the frame numbers of drop-frame counting at multiples of 30 frames per second only, and `TimecodeLabel` gives the hours and the frames as `u64` and the minutes and the seconds as `u8` (G2.5, and Phase 6 for `tmcd`).
- `ErrorRecord::source_failure_kind()` names an I/O error kind from a table of the standard library's stable kinds, spelled as the library spells them, such as `addr_in_use` and `unexpected_eof`, and `other` for a kind that the table lacks, so that a renamed variant keeps its name (G2.5).
- `MediaReport::tags_with_key()` keeps its own copy of the key, so its iterator borrows only the report (G2.5).
- After the second review: the operating system's code in decimal, the form of the standard library's own text `(os error 2)`, rather than hexadecimal, which UEFI's statuses are often written in, and read within 64 bits, signed or unsigned, the widest code of any platform (G2.5).
- After the second review: inside a report, `has_sample_descriptions` true exactly for the ISO base media family, `QuickTime` and `IsoBaseMedia` included, and false for `Matroska`, `WebM` and `Avi`, whose formats have no sample descriptions (G2.5, and G3.5 with the inventory).
- After the second review: an entry of `sample_descriptions` whose state is `Unknown` refused on reading, since the list never holds one (G2.5).
- After the review: the live error keeps, without an accessor, whether a source failed while it was being opened, and its record keeps it only in the message, so neither `Error` nor `ErrorRecord` nor the JSON form gains a member (G2.5).

**The approval of revision 57.** On 2026-11-26 the maintainer's review of revision 57 at `1942cf4` approved the first slice and let the second proceed, and held G2.5 open for the rest of plan Phase 2, tasks 11 to 13. It asked for one clarification of section 6.3: `Declared` said that the declarations name the description, while the retention rule lets its state survive after the retained-data limit drops the declaration. Section 6.3, `json-output.md` section 7.3 and the rustdoc of `SampleDescriptionState::Declared` and `Protection::declarations()` now say that a caller can receive `Declared` with no declaration that names the index, and that `is_fully_examined()` is then false. A unit test covers the lookup, and the round trip joins the serialization tests of plan Phase 2, task 13.

**The skeleton's second slice.** On 2026-11-26, plan Phase 2, task 11 added the entry points, the options and the sources: the ten functions of section 4.1, `Prober` with its options and blocking methods (sections 4.2 and 4.3), `Limits` with the proposed defaults (section 4.5), `PositionalSource` (section 4.4), and the async surface of section 9, with the features `tokio` and `futures-io` and the dependencies that the dossier approved for them. Three choices were the maintainer's:

- **Decided: what the entry points do before the detection inventory.** The detection inventory comes with plan Phase 3 (G3.5), so the bytes of every input match nothing. Detection gives the outcome `Unknown`, or `HintOnly` for a format hint (section 4.3), and a probe gives the error `UnknownFormat` with that hint, as section 5.1 maps both outcomes. Only the two file functions, the blocking one and Tokio's, touch the input: they open the file, so one that cannot be opened is the error of kind `SourceFailed`, "the source could not be opened". Nothing is read, so the usage is zero. The alternatives were the plan's wording, `UnsupportedFormat` without the format that section 5.1 gives it (R20), and a prefix read from every source, as the spike's stub reads, whose bytes no budget would count before Phase 3.
- **Decided: the legacy text encoding option waits for G3.4.** Its setter and getter come with plan Phase 3, task 12 (section 4.3). The alternative was a provisional default, `Windows1252`, for G3.4 to confirm.
- **Decided: the I/O spike of plan Phase 3 stays until the I/O layer.** It is deleted in the commit that completes Phase 3, task 6 with the toy format's source-parity tests, so that the toy walker and the adapters, which together replace what it shows, are checked against it (plan section 1.2). The alternatives were the commit of the toy walker, task 5, and the measurement of task 7.

**Online check, on 2026-11-26.** The documentation of `tokio::fs::File::open` for Tokio 1.54.1 says that it returns an error when called outside a runtime, while `spikes/tokio-file-access/` shows its first poll panicking there, which section 9.2 states. The spike's test passes again with that version, so the path functions keep their "Panics" section, and a test of the library pins the panic: a Tokio that returned an error instead would fail it. futures-io 0.3.34 gives `AsyncSeek` the implementations for `&mut T`, `Box<T>` and `Pin<P>` that section 9.3 copies for `AsyncPositionalSource`.

**Choices made without asking in the second slice,** each open at the gate named:

- `SectionRequest` and `AttachmentHandling` are non-exhaustive enums without a catch-all and without `as_str()`, since no record serializes an option and rule 7 asks `as_str()` only of an enum with a catch-all. Like every enum they are not `Copy` (section 3.3), and `model` holds them, as the example of section 4.2 imports them (G2.5).
- Each handle lives in the module of its functions: `asynchronous::AsynchronousProber`, `asynchronous::tokio::TokioProber` and `asynchronous::futures::FuturesProber`. Each is `Clone` and `Debug`, not `Copy`, which section 3.3 gives only to value types, and its methods take `&self`, so a future borrows its handle: a caller who keeps a future binds the handle first, as in `let handle = prober.tokio();` (G2.5).
- The handles' methods read nothing in this build, and Clippy denies both an `async fn` without an await and a function that returns an `async` block where an `async fn` would do. So each stays an `async fn`, as section 9.1 says, and awaits `std::future::ready` of its outcome until plan Phase 3 reads. The future still holds its input until it is polled, so it is `Send` exactly when the input is (G3.1).
- The four reader methods that the Tokio and futures-io handles share, and the implementations of `AsyncPositionalSource` for `&mut Source` and `Box<Source>`, are each written once, by a private macro (R36). The macro of the reader methods takes the `AsyncRead` and `AsyncSeek` that its caller's module imports (G2.5).

**Decided: the `tokio` feature on WebAssembly and UEFI.** Tokio 1.54.1 refuses its `fs` feature on every WebAssembly target but `wasm32-unknown-emscripten`, which it supports, and its file type does not compile for UEFI. So the library with `tokio` builds for neither UEFI nor `wasm32-unknown-unknown` and the WASI targets, while the review of the second slice built it for Emscripten. Without the feature, and with `futures-io`, it builds for `wasm32-wasip1`, `wasm32-unknown-unknown` and UEFI. Plan section 2 supports none of these targets, and at the review of the second slice, on 2026-11-26, the maintainer chose not to support WebAssembly at all and closed the question for both: no dependency on `fs` is made target-specific, and the feature stays as the dossier approved it. The alternative was a dependency on `fs` for every target but those, which would have given them Tokio's readers without the two path functions.

**The review of the second slice.** On 2026-11-26 the maintainer's review of the second slice found ten issues. Nine hold and were fixed, one with a check of the maintainer's choosing; the maintainer declined the tenth:

- **The crate's front page** linked both feature modules, so rustdoc failed without both features. Each feature now links its module only when the build has it, and CI documents every feature combination with `cargo-hack`, as the maintainer chose (plan section 9.8).
- **The waking of an async source** was not stated, so a custom source could return `Pending` without arranging a wake and leave the probe waiting forever. Section 9.3 and the rustdoc of both methods now state the rule of waking: the latest call's waker is woken once the request can make progress, and polling an inner future with the given `context` meets it.
- **`Prober`** had lost the `#[non_exhaustive]` that plan section 8.10 and the stability guide promise every options type, as section 14 does, and which the spike had. It has it again.
- **`Unknown`** was defined by a dropped declaration, and missed a clear description whose state entry was dropped. Section 6.3 and the rustdoc define it by the missing state entry of an index in range.
- **The Tokio note** above said that Tokio refuses `fs` on all of WebAssembly. Tokio 1.54.1 supports it on Emscripten, and the note now names only the targets that it refuses.
- **The file-name hint** was documented as active, while detection ignores it until the inventory of plan gate G3.5. The setter and the file functions now say that it takes effect from G3.5 on, and that only the format hint gives `HintOnly` before then.
- **The example of `probe_reader`** turned a file that cannot be read into empty input, losing its error. It now passes the opened file, and its error, to `probe_reader`.
- **The tests that open files** assumed that fixed names in the temporary directory were absent. Each now works in a directory that it creates exclusively and removes afterwards.
- **The I/O spike** of plan Phase 3 was to be deleted with task 6, before the header assembler of task 16 and the companion lookup of Phase 14 exist. Plan revision 59 moves every case of the spike that the permanent tests of tasks 5 and 6 do not take over into the test kit with its expected results before the deletion, as the maintainer chose: the header-assembly cases for task 16, and the two-file toy input for Phase 14.
- **Declined: the Tokio development dependency** enables `fs`, so the library's tests without features do not build for `wasm32-wasip1`. WebAssembly is not supported (above), so the dependency stays as the dossier approved it.

**The second review of the second slice.** Later on 2026-11-26 the maintainer's second review of the slice found seven issues, all of which hold and were fixed, one with the maintainer's choice:

- **The rule of waking** of section 9.3 said that the probe is polled again only once the source wakes it. Executors may poll it before then, as on the spurious wakeup that Tokio allows itself, so section 9.3 and the rustdoc now say that a source called again with its outstanding request arranges the wake again, for the latest waker, and returns `Pending` once more.
- **Cancellation.** The rustdoc of the `asynchronous` module said only that dropping a future stops the probe. It now states the two qualifications of section 9.1 in a section of its own: an open or read already handed to Tokio's blocking pool runs to its end, and a caller's own source decides the same for its own work. Every async entry point links that section.
- **The image header** under `MetadataOnly` was described as read only for a picture that declares neither its pixel size nor its media type. Field guide section 3.9 gives each field its own fallback, so section 4.3 and the rustdoc now say that either missing field leads to the bounded read of the header.
- **`Interrupted` from a length query** had two documented outcomes: `probe_source` said that it is never a source failure, while both length methods said that any error ends the probe. As the maintainer chose, it is retried, from `length()` and `poll_length` as from a read, so one rule holds for every call to a source (section 4.4). The standard library retries it in `read_exact`, `read_to_end`, `write_all` and `io::copy`, and futures-io asks an async reader to retry it internally. The alternative was to end the probe on it.
- **Keeping a reader or a source.** The rustdoc of the `detect_*` functions and methods, of the two functions of `asynchronous` and of several handle methods left out the `&mut` form that section 4.1 requires on each entry point. Each now says it, with the unspecified position of a seekable reader afterwards and the exact position of a forward-only one.
- **The example of `probe_bytes`** ran and asserted the skeleton's `UnknownFormat`, which section 3.4 and plan section 9.7 forbid until the format phases. It is now compile-only and shows the bytes of a file being probed. The unit tests keep the assertion.
- **A blank line at the end of this document**, which `git diff --check` refused, is gone.

**The third review of the second slice.** Later on 2026-11-26 the maintainer's third review of the slice found two issues in the rustdoc, both of which hold and were fixed:

- **Cancellation with a caller's Tokio file.** The rule of cancellation said that the result of an operation on the blocking pool is discarded and that the file closes, which holds only for a file that the dropped future owns. A `tokio::fs::File` passed as `&mut file` stays open and keeps the result of a read in flight for its next read, as the review checked with Tokio 1.54.1. Section 9.1 and the rustdoc of the `asynchronous` module now tell the two apart by who owns the file, and tell the caller to seek before reading the file again.
- **The file-name hint of `TokioProber::detect_file`**, to which the free `detect_file` refers, was not stated there. It now says, as the blocking `detect_file` does, that the path's final component is the hint unless the builder sets one, and that detection consults it from plan gate G3.5 on.

**The third slice of the skeleton, first part.** On 2026-11-26 the third slice of Phase 2, task 11, began with the strict reader and the form of every model type. The maintainer made four choices before it, which the development log records: the slice comes in two reviewed parts, its tests take over every case of the spike's tests, they build records from JSON documents and through the test-only constructors, and the rules of formats other than JSON are shown with a self-describing reader of the tests' own. The part adds no rule to section 12. These choices were made without asking, each open at G2.5:

- **Every typed number within 2^53 − 1, checked once.** Every number that the form defines is a quantity, an index, a part of a rational or a tag's integer, so it lies within 2^53 − 1 in magnitude, and every larger value is a string. The strict reader therefore refuses a larger integer wherever a type is known, in place of a check on each member, while a value that a catch-all keeps stays as written. A report's `size`, a target level and a size's dimensions are refused so, as section 12 requires.
- **A record macro with a private mirror.** `form_record!` defines a record and derives its `Serialize`; its `Deserialize` reads through the strict reader from a private mirror of the same definition, which derives `Deserialize` and becomes the record through `From`. So no lint is suppressed, no inherent `deserialize` stands beside the trait, and one definition gives both traits. A record that pairs a value with its provenance names the pairs to the macro, which refuses one without the other; a record with a rule of its own names a check.
- **Hand-written forms where the members are not the fields.** The twins of `Usage`, `Diagnostic`, `SourceOffset`, `BinaryValue` and `SourceEntry` read through private forms of both members of each twin; the three root records read their body through `Rooted`, the detection and the error record through the members that their outcome keeps; a chapter, a tag and the trees of an edition and a tag set through the flat array; and a `PortablePath` through the three members of its holder.
- **The pairs of the fixed-size record as records.** `LimitRecord` holds its first-stopped pairs as a private record of `limit` and `part`, the form of section 12, in place of a tuple, so the record is one definition with its checks.
- **A typed detail of the skeleton reads only its catch-all.** `FormatDetails` and `CodecDetails` read every kind into `Unrecognized`, keeping its members, and write them back. The match that writes them names the catch-all alone, so the phase that adds the first kind of a detail cannot build until it writes that kind's form too.
- **`UnrecognizedDetails` wraps `UnrecognizedKind`.** Both keep a kind's name and its members, so the catch-all of a typed detail holds the catch-all of a kind, bound to its own enum by the type parameter, in place of a copy of its fields; its `Debug` text now shows the wrapped kind.
- **A UTC time beyond 0000 to 9999 is not written.** Writing one fails with the form's message, since section 5.6 of `json-output.md` gives a four-digit year; no probe builds one.
- **A floating-point value of a newer width** reads and writes its bits in 16 digits, as a double does. Since the review below, `json-output.md` section 5.6 states the rule in its table.

**The review of the third slice's first part.** Later on 2026-11-26 the maintainer's review of the part found seventeen issues: two of the wire form of priority 1, two of priority 2 and one of priority 3; ten in the checks of the model, of priority 2; and a test that fails with serde_json's `arbitrary_precision`, a quadratic check and a copied payload. Each holds, and twenty tests written first failed on the case that the review gave. The maintainer made four choices:

| Topic | Decision | Alternative |
|---|---|---|
| The owner of an external reference | The flat record of `json-output.md` section 7.11, the members of the entity location with `sample_description_index` beside them (section 6.12) | The nested record that the writer gave, with the guide amended |
| The denominator of an exact value | A table of the field guide's fields that can hold one, rational or integer, in `json-output.md` section 8; a field that it does not list reads in either form | The rule left to the writer, with the reader taking either form |
| What a report names | Every reference resolves: the source table names each source once and holds the primary input, and every stream index, source identifier and resolved location names a member of the report (section 6.2) | Only the primary input and `embedded_in()`, as the review named them |
| The reasons of two header states | `CompressionUnavailable` holds none or `FeatureDisabled` naming `Zlib`, and `NotAttempted` none or `SourceFailed`, beside the table of section 5.4 | Both unchecked, or each with a reason required |

The fixes:

- **A stored 64-bit integer** was a number, and its decimal string, which `json-output.md` section 5.5 requires, failed to read; at `u64::MAX` neither read. `StoredValue` now writes its value in the form of its type, through a sealed trait of the details, so `u64` and `i64` are decimal strings (section 11.2).
- **An exact value's parts** were held to 128 bits, and nothing checked the denominator against the field. They are now canonical decimal strings of any length, and the field decides the denominator by the guide's table (section 11.3).
- **The owner of an external reference** had two shapes; both sides now use the guide's flat record, which allows a sample description's index only for a stream, from 1 (section 6.12).
- **A character as a member's name** read before the version and failed after it. It is now the string of its one character in both orders, as a character value already was (section 12).
- **The bits of a newer floating-point width** are 16 digits, zero-extended, which `json-output.md` section 5.6 now states in its normative table.
- **A report's references** resolve, as the maintainer chose: a report without sources and one with `embedded_in()` of 9 beside one stream had read (section 6.2).
- **A source entry** agrees with itself: the identifier 0 exactly for the primary input, and the reason of its outcome (section 6.15).
- **A protection** refuses an entry of index 0 or of the state `Unknown` read alone, as it did inside its protection, and a protection examined in full without a declaration (section 6.3).
- **A header status** holds the identification and the reason that its state allows (section 5.4).
- **An error record** holds the format, the hint and the candidates that its known kind allows, and at most 32 causes (section 10.2).
- **Codec candidates** rise from 1 and decide the codec (section 6.4).
- **A tag target** agrees with its kind, its identifier and its location, and a tag set's scope with its targets (section 6.9).
- **An entity location** of a chapter has a path, and no other location of this version has one; an entry of the typed details has its `stream()` exactly when its owner is a stream, and then the owner's index (section 11.3).
- **An attachment's data** are as many bytes as its size, and a linked picture has neither (section 6.10).
- **A raw path read alone** refuses valid Unicode of a known encoding, which needs its data alone; its holder still compares the decoding with the display string (section 6.15).
- **The version-first test** expected serde_json's own error for `1e400` in every build, while `arbitrary_precision` represents the number and the reader then gives the version error. The test now expects the error of the parser that the build has.
- **The checks of names given once** compared every member with every earlier one. A set now checks them in linear time, for a map that a record keeps and for the candidates, limits and parts that each name a value once.
- **A binary tag value** copied its payload before writing it in hexadecimal. Its writer now borrows the bytes.

These choices were made without asking, each open at G2.5:

- **A character is text**, as a name and as a value, rather than refused as a name in both orders.
- **The field table** lists the rational and integer fields of the field guide's section 3; a size in pixels, which has two parts, and a subtitle's time range are not listed, so either form reads.
- **Values of a newer version read wherever a known one would:** a reason of a newer kind beside a source entry's known outcome or a header state, a feature of a newer version beside `CompressionUnavailable`, and an entity kind of a newer version as an owner or a location.
- **More of what the ending of section 5.1 fixes:** a hint only beside `UnknownFormat`, no `Outranked` candidate beside `UnknownFormat` or `FormatNotDetermined`, and an error's source in its own source table.
- **Observations** hold a source table by the report's rule and no stream, since none is known before an inventory.
- **More of what section 6.4 fixes:** without a codec, no profile, level, tier or codec string, and no codec beside no candidates while `has_every_candidate()` is false.
- **More of what sections 6.9 and 6.12 fix:** an identifier of `MatroskaUniqueIdentifier` always present beside its namespace, a resolved target of each list of its list's kind, no edition or program as a reference's owner, no entry that is an alias of itself, and no stream embedded in itself.
- **The owners of the typed details' entries** are checked against the report through the three lists of section 11.3. No detail type of this version fills them: the catch-all returns the three lists empty and keeps its payload unread, so the check applies from the first detail type that a format phase adds. The second review of this part found that this item had said that the catch-all fills them.

**The second review of the third slice's first part.** Later on 2026-11-26 the maintainer's review of the revised part found fifteen issues: one of priority 1, that a report read as complete while its own records stated a shortfall; thirteen of priority 2, five in the references and agreements of a report, two in error records, five in the wire form and the public API, and a check of the completeness that stayed quadratic; and one of priority 3, in the history above. Each holds. Twenty new tests and five changed ones cover them. Run against the staged part, nineteen of the new tests and the five changed ones failed at the case that the review gave, and the twentieth, of `StoredValue<String>`, did not build there. The maintainer made four choices:

| Topic | Decision | Alternative |
|---|---|---|
| The records that state a shortfall | Every record that this specification ties to a status: a tag set of an incomplete scope, a companion's entry, and an expected companion; a protection not examined in full is none, since an encoding that this version cannot undo leaves it so by design (section 5.3) | Only the review's two cases, the scope and an entry that was not opened |
| The parts of an exact value | A rational reduced, each part of at most 10000 digits, which holds the exact rational of every binary floating-point value up to the 80-bit extended format, whose least positive value 2^-16445 has a denominator of 4951 digits, and bounds the time of the check (section 11.3) | Any length, at a time quadratic in the length; or 1000 digits, enough for a double only |
| An enum before the version | Held whatever its shape, as a value that JSON does not carry, so the version error still comes first (section 12) | The guarantee narrowed to readers that give an enum as a newtype, as ciborium gives a tag |
| `TimecodeLabel` | A seventh type without a form of its own: `Timecode::label()` computes it, and no record holds it (section 3.3) | A form of five members, whose frames no check could bound without the rate |

The fixes:

- **A report's records and its completeness** (priority 1). A tag set of the scope `Incomplete` read beside complete tags, and a companion refused by a limit beside companions "not applicable" and no exhausted limit, so `is_complete()` was true. Reading now holds those records against the statuses (section 5.3).
- **A resolved target** of `MatroskaUniqueIdentifier` with the UID 42 read as the stream whose UID is 17. It now names the entity whose unique identifier it holds (sections 6.2 and 6.9).
- **A reference owned by a sample description** read in a Matroska report, which has none, and beyond the count that an ISO protection declares. The index now needs a format with sample descriptions and lies within that count (section 6.12).
- **Aliases and carriers** formed cycles: two sources each the alias of the other, and two streams each embedded in the other. An alias now names an earlier source that is no alias, and every chain of carriers ends (sections 6.2 and 6.15).
- **A protection** with a declaration of the scope `CodecPrivateData` read beside a clear configuration. Such a declaration now needs `Some(false)` (section 6.3).
- **A codec's raw identifiers** were empty beside a candidate with the code of `avc1`. Beside candidates they are now every candidate's, in candidate order (section 6.4).
- **An error's endings**: `UnknownFormat` and `FormatNotDetermined` took a validated candidate, a validated `CandidateCheck` a cause, `FeatureDisabled` no reason, and `SourceFailed` no source. Each now holds what its ending of section 5.1 fixes (section 10.2).
- **What an error record names**: a first reason of the source 9 and the stream 9 read beside observations of the primary input alone, and a source failure of an AVI file beside a Matroska partial report. The first reasons now name no stream and only sources of the table, and a partial report is of the error's format (section 10.2).
- **An enum that is no newtype**, a unit variant of Serde's `EnumAccessDeserializer`, failed before the version with a type error, and gave the version error after it. It is now held in either order (section 12).
- **A stored default of text or floating point** had no Serde traits, although the field guide names a Matroska `Language` and `SamplingFrequency` with defaults. `StoredValue<String>` and `StoredValue<FloatingPointValue>` now have the forms of their types (section 11.2).
- **An exact value** of 18014398509481986/2 read for 9007199254740993 seconds, and the table of fields missed a bit depth and a yaw. A rational is now reduced, its parts of at most 10000 digits, and the table lists every rational and integer quantity of the model that a probe can leave absent (section 11.3).
- **A target of a newer kind** took `01` in the Matroska namespace, and a tag set held its location to the list's kind. The namespace's spelling now holds beside any kind, and only a resolved target is held to the list (section 6.9).
- **`TimecodeLabel`** had neither Serde trait while section 3.3 called its list of exceptions exhaustive. It is now the seventh exception.
- **The checks of the completeness** looked each first reason up in the kept reasons, and each kept reason in the first reasons, and the record each stopped part and limit in a list. Each now looks a part or a limit up in a set, so the checks are linear whatever parts and limits of a newer version a record names.
- **The history above** said that the catch-all fills the three lists of the typed details; it returns them empty and keeps its payload unread. The item is corrected, and so is the development log.

These choices were made without asking, each open at G2.5:

- **A record without a table** names only the primary input, since a probe that requests a companion holds a partial report or observations; the error of a companion's failure that the tests build holds observations now.
- **More of what section 5.1 fixes:** an undetermined format has a `reason()` or a candidate that could not be checked, the two rows of its ending; a probe stopped before its inventory has its reason; and a candidate's cause is one of the three that section 5.1 names, or a kind of a newer version, whose limit the record holds as exhausted.
- **A declaration of the scope `Unread`** leaves the configuration not clear, beside the review's case of `CodecPrivateData`.
- **Without candidates and without a codec**, no raw identifier, since section 6.4 and the field guide leave the list empty there.
- **A resolved Matroska target** names only an entity that has its unique identifier, rather than being checked only where the entity has one, since a UID that the entity lacks could not have resolved to it.
- **A companion's entry** rules out "not enabled" too, and an entry not opened rules out "complete"; a failed entry, which a partial report can hold, is not tied to a status.
- **The 10000 digits** bound the numerator and the denominator, which the reduction reads, and not the inputs, which no check reads beyond their spelling.
- **The field table** names the model's optional rational and integer quantities by their accessors, `maximum_content` and `maximum_frame_average` among them; a size, which has two parts, stays out, so either form reads for it.

**The third review of the third slice's first part.** Later on 2026-11-26 the maintainer's review of the revised part found sixteen issues: fourteen of priority 2, six in the completeness and the references of a report and eight in the wire reader and error records, the exact values among them; and two of priority 3, in `json-output.md` and the guidelines checklist. Each holds. Seventeen new tests and two changed ones cover them. Run against the staged part, all nineteen failed at the case that the review gave. Other tests changed only their fixtures, which the new rules refuse. The maintainer made four choices:

| Topic | Decision | Alternative |
|---|---|---|
| The expected companions that rule out complete companions | Each one that no entry requested, since no entry's requested name is its location: lookup was off, no name could be built, or a limit refused it before its request; a nameless one matches no entry (section 5.3) | Only a nameless one, the review's case; or every one, which would fix that a found companion is never listed as one |
| The usage against the counts of its record | The bytes read: the entries of a source table read at most the usage's bytes read, in a report and in an error's observations, and an error's bytes read are at least its partial report's (sections 6.15 and 10.2) | The request counters too; or the whole usage of an error equal to its partial report's |
| The sections that hold nothing | A section "not requested" holds nothing, each held to its own list; "not applicable" is left to the format phases (section 4.3) | "Not applicable" too |
| The first reason of detection in an error | The first cause of the candidates in their rank for every known kind, the reason of too few bytes, and none beside candidates without a cause (section 5.3) | An undetermined format only |

The fixes:

- **An expected companion without a request** (the review's first finding). A nameless one read beside the primary input alone and complete companions, so `is_complete()` was true. Each expected companion that no entry requested now rules out `Complete` (section 5.3).
- **A newer status beside a known shortfall.** A tag set of an incomplete scope read beside tags of a newer status and no first reason, and a companion not opened beside companions of a newer status. Each record's shortfall now needs its part's first reason (section 5.3).
- **Skipped sections** held a whole-file tag set, an edition and an attachment. A section "not requested" now holds nothing (section 4.3).
- **A companion's entry and its reason.** An entry not found read beside the reason `CompanionDeclined` of the same source, kept and first, with no reason omitted. A reason that names a request is now its entry's, and each entry's reason is kept or counted (section 6.15).
- **An alias** of a source that was not found read. An alias is now an opened entry of a source that was opened or failed later (section 6.15).
- **An owner of a newer kind** with a sample description read alone, and failed in a Matroska report, where the check took it for a stream. Only a stream owner is now held to the stream (section 6.12).
- **A tag's content that fails to read** gave the version error with ciborium, where the same text outside a tag gave the reader's error. The content's own failure now stands (section 12).
- **An undetermined format** read with a companion's decline as its reason, and with a reason beside candidates that could not be checked, while a record of version 1.1 whose one candidate was of a newer state failed. Its two rows are now told apart, and a newer state counts as one that could not be checked (section 10.2).
- **The rank and order of an error's candidates**: rejected candidates of the confidences 10 and then 90 read, and an outranked candidate ahead of the validated one. Both are now refused, as a `Detection` refuses the first (section 5.1).
- **The first reason of detection** of an undetermined format whose candidate was cut short by the input's end was empty. It is now the first cause in the rank (section 5.3).
- **A partial report beside no format** read for a source failure. A known kind now names the format beside a partial report (section 10.2).
- **A failed source** named a request that a resolver declined. Its entry now has the outcome `Failed` (section 10.2).
- **The bytes read**: an error of 0 beside a partial report of 64, and a report of 64 beside a primary input of 150. Both are now refused (sections 6.15 and 10.2).
- **An exact value** of a duration of 0/1, a frame count of 1 and one of −9007199254740993 read. A listed field's value now lies beyond the range of its normalized field, and an integer field is never negative (section 11.3).
- **The table of `json-output.md` section 8** gave the numerator any length, against the bound of 10000 digits below it. It now states the bound.
- **The guidelines checklist** still named six exceptions to C-SERDE after section 3.3 had listed `TimecodeLabel` as the seventh. Its row now names seven.

Writing the fixes found three samples of the tests that held what the review describes: the sample report listed an attachment beside attachments "not requested"; the error of a failure of the primary input held a partial report whose primary entry was opened, and no format beside a Matroska partial report; and the error of a candidate that could not be checked had no first reason of detection. Each is corrected.

These choices were made without asking, each open at G2.5:

- **An alias's outcomes:** the alias `Opened`, and the source it names `Opened` or `Failed`, since a source can fail after a later request led to it again; an outcome of a newer version is not checked.
- **Too few bytes have no candidate,** as a detection of insufficient data has none, and their reason is the input's end, a limit or a kind of a newer version, as a detection's; the two share one test.
- **An expected companion matches an entry** by its location, the name that a request carries, and the entry's requested name; its identifier, of another type than the attempted one, is not compared.
- **A partial report beside no format** is refused for a known kind only; a kind of a newer version may omit the format.
- **A failed source's entry** is checked for `SourceFailed` only, the one known kind that names the source that failed.
- **The reasons that name a request** are those of the three kinds of an entry's reason with a source; a reason of another kind that names a companion, such as a limit that cut its reading short, is not tied to the entry. An error without a partial report has no kept reasons, so only its first reasons are held to its observed entries.
- **An integer field of the exact values is never negative,** since every one is a count or a size of the model, of the type `u64`; a rational field, of the signed `Rational` or `Seconds`, takes either sign.
- **A content that a reader handed over** fails with its own error; a refusal before the hand-over is the shape's, held as before. A reader that hands over the content of a unit variant and then fails would now give that error first; no reader that the tests know does so.

**The fourth review of the third slice's first part.** Later on 2026-11-26 the maintainer's review of the revised part found twenty issues: seventeen of priority 2, nine in the completeness and the media records, six in the error records and the source tables and two in the wire reader; and three of priority 3, in a decision of this section, the changelog and two module comments. Each holds. Twenty-six new tests and one changed one cover them. Run against the staged part, all twenty-seven failed, at the case that the review gave or, where it gave none, at the rule under test. Other tests changed only their fixtures, which the new rules refuse. The maintainer made four choices:

| Topic | Decision | Alternative |
|---|---|---|
| A read that fails before an enum's content is handed over | The reader's failure, which comes first, a reader's refusal of the newtype shape included, since Serde cannot tell the two apart: a unit variant before a version of 2.0 fails with the reader's refusal (section 12) | Hold every failure before the hand-over, as the third review's rule did, and state that the guarantee does not reach it |
| The limits that stopped detection | A limit that a cause of detection names stopped detection first, in a report and in an error, and an unknown, undetermined or unsupported format names no part beyond detection in its record (section 5.3) | The limits that detection's causes name only |
| The reason of a header state | Its limit is exhausted, and it is kept with its stream, the first reason of the headers, or counted among the omitted reasons (sections 5.3 and 5.4) | Its limit only |
| The reason of an omitted declaration | Kept, first or counted, as an omitted reference's is, one omitted reason of discovery naming `RetainedData` standing for both (section 5.3) | The record's first reason of discovery and the limit only |

The fixes:

- **An omitted declaration** read beside complete discovery and no exhausted limit, so `is_complete()` was true. It now needs the first reason of discovery and `Streams` or `RetainedData` exhausted, an omitted diagnostic `Diagnostics` or `RetainedData`, and an omitted reason `RetainedData` (section 5.3).
- **A missing description** of an MP4 stream read beside a parsed header. A codec without every candidate now has a state that is not final (sections 5.4 and 6.4).
- **A protection scope that was not read** read beside complete discovery. It now leaves discovery incomplete (section 5.3).
- **A protection that contradicts itself:** a scope that was not read beside a protection examined in full, description 1 kept as clear beside its declaration, and a protected header beside no protection. Each is now refused (sections 5.4 and 6.3).
- **A header stopped by the read limit** read beside no exhausted limit and only the input's end among the reasons of the headers. A header state's reason now finds its counter and is kept, first or counted (section 5.4).
- **A codec candidate of description 2** read in a Matroska stream and in an MP4 stream that declares one description. A candidate now names a description that its stream can have (section 6.4).
- **An edition** stated as unordered read with playback values, and one said to link no segment beside a chapter that links one. Both are now refused (section 6.8).
- **A layout of one position** read for two channels, and an unassigned position at the front left. Both are now refused (section 6.6).
- **A common precision of 8** read beside a luma of 10 bits. Every component now shares it (section 6.5).
- **An unsupported Matroska file** read with MP4 as its one validated candidate. The error's format is now the winner's (section 5.1).
- **A newer state, an outranked candidate and a validated one**, and a newer state, a rejected candidate and an outranked one, read. Both are now refused (section 5.1).
- **The read limit of an undetermined format** read as having stopped discovery first. A limit of detection now stopped detection first, and a probe that ended at detection names no other part (section 5.3).
- **`CompanionNotFound` without a source** read in a report, and against the tags in an error. A companion's reason now stands against the companions, and one of a request not found or declined names its source (section 6.15).
- **A companion observed not found** read beside no first reason. It now needs the first reason of the companions (section 5.3).
- **An entry alone** that was not found and named source 7 as the source it is an alias of read. An entry now checks its alias alone (section 6.15).
- **A missing colon** in `{"name"}`, given as an enum, read as the version error. The reader's failure now comes first (section 12).
- **A tree's node** kept every member until its end, so an invalid `titles` failed on a later null, or at the closing brace. A node now reads its members as they come (section 12).
- **The decision on the first reason of detection** above held every known kind to no first reason beside candidates without a cause, while reading held only an undetermined format to it, so an unknown format whose candidates were all rejected read with one. Reading now holds every known kind to it but a source failure, whose source can fail while detection reads (section 5.3).
- **The changelog** gave every model type the two traits of Serde. It now names the seven exceptions of section 3.3.
- **Two module comments** named a helper at `crate::neutral::read_kept`, which lives in the form's `kept` module. Both now name it there.

Writing the fixes found that many fixtures of the staged tests counted an omitted reason beside no exhausted retained data, and one record held a count of 9007199254740993 omitted declarations beside no limit, which the new rules refuse; each fixture now exhausts the limit that explains its count. An order test named a format other than its validated candidate's; it now names the winner's.

These choices were made without asking, each open at G2.5:

- **A codec without every candidate** has a state that is not final, whichever: a state of a newer version counts as not final, as it does for the headers status (section 5.4), and the two states of a byte shortage are not required, since the probe may have stopped for another reason.
- **A protected header** needs a protection, and nothing more of it: a protection that was not examined in full may hold no declaration.
- **A stream of a format without sample descriptions** has every candidate, since the field guide says that such a stream has none to miss.
- **An edition stated as unordered** has no playback duration, declared or derived, and no playback position at any depth; an edition whose order is unknown is not checked. A yes for linked chapters beside no link reads, since the chapter that links may not have been kept.
- **An unassigned position** names no speaker and no coordinates, and may hold an ambisonic component. The count of a layout's positions is checked only where the channel count is stated.
- **The winner's format** is compared only where both formats are of this version, and exactly: a validated family and a format of that family differ.
- **The companion kinds** tied to `Part::Companions` are all five, the two of a request not found or declined needing a source in every part; a part of a newer version may hold them.
- **A source failure** beside candidates without a cause is not held to the first reason of detection, which can be its own failure; every other known kind is.
- **The rules of the omitted counts** hold in every record, an error's without a partial report included, since every limit and count of the record holds there as in a report (section 5.3).
- **A header state of a newer version** is not checked against the record, since only its version knows what its reason records.

Found while revising, and answered at the fifth review below: the record wrote a part in `first_stopped` for every exhausted limit, each with its first reason (`json-output.md` section 7.2), so a limit that stopped no part, as the diagnostics limit can be beside a report whose parts are all complete, could not be written as such; a probe would have had to name a part. The rules of the omitted counts made this visible, since an omitted diagnostic needs `Diagnostics` or `RetainedData` exhausted. That revision left the form as it was.

**The fifth review of the third slice's first part.** Later on 2026-11-26 the maintainer approved the plan at revision 61 and found one issue of the protocol, which held the part's sign-off: every exhausted limit had to name the part that it stopped first, so a report whose parts all completed, with the diagnostics limit exhausted and one diagnostic omitted, was refused, though a probe can drop an informational diagnostic while every requested part completes. It holds; it is the open item above. Six new tests and four changed ones cover it. Run against the committed part, seven of them failed, at the review's case or at the rule under test; the other three guard rules that the committed part held through its stricter form. The maintainer made three choices:

| Topic | Decision | Alternative |
|---|---|---|
| The limits that name a part | A limit that a reason of the kind `LimitExhausted` or `CompanionLimited` names, wherever the reason stands: among the record's first reasons, in `reasons()`, as a header state's or a source entry's reason, and as an error's `reason()` or a candidate's cause; any other exhausted limit may name none (section 5.3) | Only the limits of the record's first reasons, or any of the exhausted limits with no rule beyond those of a stopped part and of detection |
| The limit behind an omitted count | An omitted reference needs a part for `RetainedData`, and an omitted declaration one for `Streams` or `RetainedData`, which the record checks itself; an omitted reason or diagnostic needs none (section 5.3) | Only through a reason of that limit that is kept or first, since a counted one is never seen |
| The outcome under `--strict` | The library's tests read such a report and write it back as complete, beside one whose limit stopped a part, read back as incomplete; the tests of the document (plan section 8.8, task 13) and of the tool (plan section 9.2) repeat the case as an entry `ok`, with an exit status of 0 under `--strict`, where they are written | Write enough of the document's entry now to test its outcome |

The fix:

- **A limit that stopped no part** had to name one, so the review's report was refused. `first_stopped` now names some of the exhausted limits, each once, in their order, and `first_stopped()` gives `None` for the others, as it always could. The review's report reads back complete, so `is_complete()` is true and its entry is `ok`, which `--strict` accepts (`cli.md` section 6.3), while a report whose read limit stopped discovery reads back incomplete beside the same exhausted diagnostics limit (section 5.3).

These choices were made without asking, each open at G2.5:

- **The order** of the records in `first_stopped` is that of `exhausted`, so the records of the limits that stopped a part keep the declared order.
- **An omitted declaration** beside both `Streams` and `RetainedData` exhausted needs the part of either, since either can have stopped discovery.

**The sixth review of the third slice's first part.** Later on 2026-11-26 the maintainer's review of the revised part found six issues: two of priority 2 in the record, one of priority 2 in the contracts, and three of priority 3 in the plan, the JSON contract and the log. The review's original case, a complete report with one diagnostic omitted, round-trips as complete. Each finding holds. Five new tests and one changed one cover them. Run against the staged part, all five new ones failed, at the review's case or at the rule under test; the changed one passes there too, since it now leaves the diagnostics limit without a part, which both versions allow. The maintainer made three choices:

| Topic | Decision | Alternative |
|---|---|---|
| A counter of an activity that never ran | `CompanionRequests` and `SourcesOpened` are not exhausted beside `companions()` of `NotApplicable` or `NotEnabled`, in an error that ended at detection, or in an error with neither a partial report nor observations; nor are `HeaderBytesPerStream`, `RetainedPayloads` and `Streams` in an error that ended at detection (sections 5.3 and 10.2) | The companion counters only, or also the counters of a section not requested, which cover art held in tags makes uncertain |
| The diagnostics limit as a cause | No reason of `LimitExhausted` or `CompanionLimited` names `Diagnostics`, wherever it stands, alone too, a detection's `insufficient_reason()` included, and the record pairs it with no part (sections 5.3 and 5.5) | Refuse it only where it would name a stopped part |
| `Diagnostics` exhausted | Only beside `omitted_diagnostics()` above 0, since the limit is exhausted only by a diagnostic that it kept from being stored (section 5.3) | Allowed beside no omitted diagnostic |

The fixes:

- **A counter of an activity that never ran:** an unknown format read beside `CompanionRequests` exhausted and no stopped part, and a report whose companions were not applicable beside the same counter read as complete. Both are now refused (sections 5.3 and 10.2).
- **The diagnostics limit as a cause:** a report whose only reason of discovery was `LimitExhausted` naming `Diagnostics` read, as incomplete. Such a reason is now refused wherever it stands (section 5.5).
- **A header state of a newer version:** the contracts held every header state's limit reason to the record, while reading checks only a state of this version, as section 16 already said of the fourth review. Section 5.3 and `json-output.md` sections 7.2 and 7.3 now say that a state of a newer version is held to no rule of the record.
- **The plan's list of malformed records** still refused first-stopped records that do not name the exhausted limits, beside the rule that replaced it. Plan section 8.8 now lists the specific failures: a record out of the order of `exhausted`, of a limit that it does not hold, or missing for a limit that a reason names.
- **An omitted reason beside a complete report:** `json-output.md` section 11 said that a complete report can hold a limit that only kept a reason from being stored, while a reason is omitted only beside the first reason of a part that fell short. It now says that only a diagnostic omitted alone leaves the report complete, as section 5.3 does.
- **One decision with two statuses:** the rule of `CompanionLimited` stood among the maintainer's decisions of the fifth review and among its choices made without asking. The maintainer chose it, so it is no longer listed among the choices, here, in `json-output.md` section 11 or in the log.

These choices were made without asking, each open at G2.5:

- **The counters of detection:** an error that ended at detection may exhaust `BytesRead`, `WorkingMemory`, `WorkUnits`, `NestingDepth`, `RetainedData` and `Diagnostics`, which detection's checks can charge, and `DecompressedOutput`, which this version ties to no one activity.
- **Observations without a partial report** allow a companion counter whatever their entries, since a request that a limit refused before it was made has no entry.
- **Companions that ran,** `Complete` or `CutShort`, are not checked further beside an exhausted companion counter.

**The seventh review of the third slice's first part.** Later on 2026-11-26 the maintainer's review of the revised part found six issues: five of priority 2 in the reader, each reproduced through the public serialization interface, and one of priority 3 in the acceptance criteria. Each finding holds. Ten new tests and one changed one cover them. Run against the staged part, all eleven failed, at the review's case or at the rule under test; the changed one reverses the assertion that the review cited. The maintainer made four choices:

| Topic | Decision | Alternative |
|---|---|---|
| What a limit can stop | A limit that only the prober or companion lookup charges stops only some parts: `Streams` discovery and what the later links of a chain hold, `HeaderBytesPerStream` every part but detection (section 4.5, widened at the reviews of plan revisions 269 and 278), `RetainedPayloads` the attachments, and `CompanionRequests` and `SourcesOpened` the companions. Reading checks it wherever a limit stands against a part, and checks no limit or part of a newer version (section 4.5) | The `first_stopped()` pairs only, or a part list for every limit, which the specifications do not fix yet |
| A probe that never ran its prober | An error that ended at detection, and a source failure without a format, a partial report or observations. A disabled feature and a probe stopped before its inventory ran it. Such a record exhausts no limit that only a later activity charges and names detection alone (section 10.2) | Any kind without a partial report or observations, or a source failure without either, whatever its format; or the counters only |
| The usage of an activity that never ran | `companion_requests()` and `sources_opened()` are 0 beside `companions()` of `NotApplicable` or `NotEnabled`, in an error whose probe never ran its prober, and in every detection, whose observations hold no companion either. `retained_payloads()` is 0 where the prober never ran (sections 5.3, 8 and 10.2) | The lookup counters only, or also `sources_opened()` at most `companion_requests()` in every usage |
| A companion refused by a limit | Before its request, without a source identifier: `CompanionRequests`, `SourcesOpened` or `RetainedData`. After it, with one, and in a source entry: `CompanionRequests`, `SourcesOpened`, `BytesRead` or `WorkingMemory` (sections 5.5 and 13) | Only before a request |

The fixes:

- **A detection's cause:** an insufficient `Detection` read with `LimitExhausted` naming `CompanionRequests`, which the error of the same detection refused. Both now refuse it, and a detection whose usage counts a companion or a payload is refused too (section 8).
- **A primary file that could not be opened** read beside `Streams` exhausted, since only the three endings at detection were held to the prober's counters. A source failure before detection found a format now exhausts none of them and names detection alone (section 10.2).
- **The usage of a lookup that never ran:** an unknown format read beside companion requests and sources opened counted in its usage, or an opened companion among its observations, and a report whose companions were not applicable read beside the same usage. All three are now refused (sections 5.3 and 10.2).
- **A limit and the part it stopped:** `CompanionRequests` paired with the tags read, and so did a report whose record said that `Streams` stopped detection. Section 4.5 now gives the parts of each limit that only one activity charges, and reading checks them wherever a limit stands against a part.
- **A companion refused before its request:** a `PartReason` of the companions whose `CompanionLimited` named `Streams` without a source identifier read. It is now refused, and a reason after the request is held to the limits of that point (sections 5.5 and 13).
- **A header state of a newer version in the acceptance criteria:** `json-output.md` section 10 and plan section 8.8 still refused every header state's limit reason without its first-stopped record. Both now say a header state known to the reader.

Found while revising:

- **The premise of the sixth review's rule.** "Neither a partial report nor observations" stood for a probe that never reached its prober. But a disabled feature and a probe stopped before its inventory reach it, and they omit observations when they observed nothing (`json-output.md` section 4.4), so requiring detection alone would have refused such a probe's first reason of discovery. The maintainer chose to tell the probes apart by kind. That narrows the sixth review's companion-counter rule for those two kinds, and for a source failure that names its format.
- **A sample usage of the unit tests** counted a source opened beside no companion request, which plan section 7.5 rules out, since it counts only companion sources. It now counts none, and the test of the accessors gives each counter a distinct value.
- **A displaced sentence in `json-output.md` section 7.2:** the sixth review's edits had left the rule of an omitted declaration's reason inside the bullet of the companion counters. It is back in the bullet of the omitted counts.

These choices were made without asking, each open at G2.5:

- **A detection of a newer outcome** is not checked for its cause or its usage, as its members are not.
- **A `CompanionLimited` against a part of a newer version** is still held to the limits before or after its request, which its kind and its source identifier tell.
- **An error's own `reason()`** stands against no part of its own. The limit that it names has its pair in the record, and the pair is checked (section 5.3).
- **Observations beside an error that ended at detection** still read when they hold the primary input alone.
- **A report's retained payloads** are not checked against its sections, as the sixth review left the counters of a section not requested.

**The second part of the third slice.** After the seventh review's revision was committed, the maintainer sent the standing brief again, so the next step was the second part of task 11: `Document`, `DocumentEntry`, `EntryOutcome`, `DeriveOutcomeError`, `Generator` and `UsageError` with their form and the writer of section 12, and the serialization tests that need a document, the spike's cases about documents among them. The maintainer made two choices:

| Topic | Decision | Alternative |
|---|---|---|
| When reading checks an entry | As soon as the entry has been read: its index against its position, its one record and the outcome that the record allows, so the read stops at the first broken entry and the error has the place where the read stopped, just after that entry. A usage error beside results is still checked once the document has been read (section 12; `json-output.md` sections 2 and 3) | Once the whole document has been read, as the spike did and `json-output.md` section 2 said, so every entry is decoded first and the error has no place |
| How the rest of Phase 2 is presented | This part alone, as the first part was; task 12 and the rest of task 13 follow it | This part with tasks 12 and 13 in one change |

These choices were made without asking, each open at G2.5:

- **The refusal's parts.** `DeriveOutcomeError` holds its input and either its report or its detection behind its one pointer, with no second pointer around the record.
- **The writer's signature.** `Document::serialize_results` names its two type parameters, `Entries` and `Output`, where this section writes `impl` arguments, since its return type names the serializer's associated types, `Output::Ok` and `Output::Error`.
- **The writer's last position.** The writer takes an entry before it knows that there is one, so it takes the entry at position 2^53 and refuses it before writing it; a scan that long cannot happen in practice.
- **The writer asked twice.** A serializer that asks for the results a second time gets an error, since the writer has given its entries away.
- **A document's member count.** The document gives the serializer the exact number of its members, three for results and four with a usage error, since a format that writes the length of a map up front, such as CBOR through ciborium, writes the one given.
- **A document read again.** A document read at a newer minor version and written again on its own keeps that version, as a bare root record does; `from_results` and the writer give every record this version.
- **An entry's outcome** is derived from the report's completeness alone. A known header state that is not final beside a headers status of a newer version is seen through the first reason of the headers, which reading requires beside it.

**The review of the third slice's second part.** On 2026-11-27 the maintainer's review of the part found six issues: one of priority 2, the memory that each entry reserved, and five of priority 3, in the place of an entry's error, the writer's iterator, the version given to a partial report, the tests of the member counts and the module documentation. Each holds and was fixed; no choice was needed. Seven new tests cover them, six serialization tests and a unit test, as the second review counted. Run against the staged part, three failed at the review's case: the entry's size, the addresses of an error record and its partial report, and the entries prepared for an output that failed before the results. The other four pass there, since they pin what the staged part already did: the place of an entry held before the version, which this section now states, and the member counts, which the staged part declared exactly. The fixes:

- **An entry's memory (priority 2).** `DocumentEntry` held its report, detection and error record in place, 2,096 bytes on a 64-bit target whatever it held, so a document of 100,000 detections needed about 200 MiB for its slots alone. Each record is now behind its own pointer, and an entry is 152 bytes, 24 of them the three pointers: an entry of a known outcome allocates its one record, and one of a newer outcome still holds any of them. A unit test keeps an entry smaller than the smallest record.
- **The place of an entry held before the version.** Section 12 promised the place just after a broken entry, but an entry that stands before the document's version is checked once the version has been read, so its error has the place there; the review saw line 6, column 22, at `schema_version`. Section 12 and `json-output.md` sections 2 and 3 now state it, and a test asserts the line and column with the version after the results, the version last, and the version first.
- **The writer's iterator.** `serialize_results` turned its entries into their iterator before it wrote the document's opening, so a source that prepares its first probe in `into_iter` did so for an output whose first write failed. It now does so once the results have opened, and a test checks it for outputs that fail at the first byte, at the second and at the results' opening bracket, and for one that writes that bracket.
- **A partial report's allocation.** A document gave an error record's partial report its version by building a new box, even for the version that it had. Every record now takes its version in place, and `from_results` sets it on the entries where they stand. A test checks that an error record and its partial report keep their addresses, read at 1.0 and at 1.1.
- **The member counts.** The writer's tests wrote JSON, which ignores a declared count. A serializer of the tests' own now notes each declared length and the count written: three members for results and four with a usage error from both writers, the results' length from `from_results` and none from the writer, and every nested map and sequence exact, an entry's kept members included. With the count of a document of results set to four, both writers' tests fail.
- **The module documentation** said that the command-line tool writes a document with `--json`, while `cc-media-probe --json --version` prints only its version line. The rustdoc of `document`, `Document`, `DocumentEntry` and the crate's front page, and `CHANGELOG.md`, now call the document the output that the command-line contract specifies, which the tool writes from its skeleton on (plan Phase 3, task 21).

These choices were made without asking, each open at G2.5:

- **Three pointers.** An entry holds each of its three records as an `Option<Box<_>>`, 24 bytes, rather than one enum of a single record or a boxed set for a newer outcome, 16 bytes. Its accessors and its constructors stay as they were, an entry of a newer outcome needs no case of its own, and the eight bytes are small beside the entry's 152.
- **The input in place.** An entry's `PortablePath`, 80 bytes, stays in place, since every entry has one and a pointer would cost an allocation for each entry.
- **The refusal's record.** `DeriveOutcomeError` still holds its record inside its one box, so `with_outcome` moves the record into a box of the entry's; a refusal is rare.

**The second review of the third slice's second part.** Later on 2026-11-27 the maintainer's review of the revised part found six issues: one of priority 2, a test that failed with serde_json's `preserve_order`, and five of priority 3, a copy of every entry's outcome, two examples that dropped successful probes, a module comment, the rationale of the last index, and the count of the first review's tests. Each holds and was fixed; no choice was needed. With `preserve_order`, 281 of the 283 serialization tests passed in the review; the other failure, in `private_numbers.rs`, which the review traced to the commit before this part, has the same cause and is fixed the same way. Run against the staged part with `preserve_order`, both tests fail as the review found, and both fixed tests pass against the staged library in either build, so the library read both cases right. The fixes:

- **A test that depended on the order of a map (priority 2).** `serde_json::Value` orders the members of a map by name by default and as inserted with `preserve_order`, so the fixture of the kept members, built with `json!`, put `attempts` first in one build and `skip_reason` first in the other. It is now JSON text with its members in a fixed order. A test of `private_numbers.rs` meant a number that is not finite to stand before the nested report's version, and it did so only because `"future"` sorts before `"schema_version"`; it now writes the member first and the version last.
- **A copy of every entry's outcome.** `is_newer` copied an entry's outcome into a `String` to build an `EntryOutcome` that it dropped at once, and a detection and an error record did the same with their outcome and their kind. Every enum of strings now finds a name of this version from borrowed text, which `from_text` uses too, and the three checks ask it. Counted with a global allocator in a scratch crate, reading a document takes two allocations fewer for each entry: 127 instead of 129 for an entry of an error record, and 83 instead of 85 for one of a detection. A unit test covers the lookup.
- **Examples that dropped successful probes.** The examples of `Document` and `Document::serialize_results` kept only the probes that failed, so a valid input would have vanished and moved the indexes of later entries. Both now keep one entry for each input, whichever way its probe ends, as section 15.6 does, and the streaming one ends the scan on an entry that cannot be built.
- **The reader's module comment** still promised the place just after a broken entry; it now names the place after the version for an entry held before it, as section 12 does.
- **The last index.** The writer's rustdoc said that no index beyond 2^53 − 1 is carried exactly, while a double holds 2^53 exactly. The limit is the form's: beyond it, JSON implementations need not agree on an integer's value, since a double cannot tell 2^53 + 1 from 2^53 (RFC 8259 section 6; RFC 7493 section 2.2). The rustdoc, the comment of the range error's message and section 12 now say so; section 12 had said that an index is therefore always an exact number.
- **The first review's count.** It added seven tests, six serialization tests and the unit test of the entry's size, not six, and four of them pass against the part it reviewed, not three; the history above and the development log now say so.

**The examples and the contract tests (tasks 12 and 13).** On 2026-11-27 the maintainer approved revision 66 and the completed skeleton, with G2.1 to G2.4 already passed, and held G2.5 open for tasks 12 and 13. Task 12 made the scenarios of section 15 the shipped examples, and task 13 completed the contract tests. The maintainer chose:

- **The typed details' example,** at the approval review. Twelve of the thirteen programs compiled against the library as written; `format_details` named `FormatDetails::Matroska` and `CodecDetails::H264`, which arrive in plan Phases 5 and 4. The shipped program shows what every kind shares, its stable name and its three lists, and section 15.10 keeps the approved sketch of the typed parts, which join the example in their phases.
- **A compile-fail test for every public type.** Each of the 70 public enums has a match that names every variant without a wildcard arm, and each of the 109 public structs a struct literal that takes every field from another value, each with a twin that compiles: the same match with a wildcard arm, or the type named alone. Stable Rust does not check a compile-fail test's error code, so the twin is what fails for a mistyped name (plan section 8.10).
- **The quick start's shape and test.** `print_report` renders the video size and the audio parameters of plan section 8.2 as well, so every value that the incomplete report lacks is shown absent, and writes to any `io::Write`, so the example's tests compare its text for both reports byte for byte (section 15.1).
- **The spike's typed cases,** which the catch-alls cannot test, are kept with their inputs and expected results in [`deferred-cases.md`](deferred-cases.md), which Phases 4 to 6 empty, and the spike was deleted. The review below added the cases of the source protocol, which Phase 3 empties.

The run of the guidelines checklist against the code ([`api-guidelines-checklist.md`](api-guidelines-checklist.md) section 15) found:

- **`Language` had no `Display`,** which section 3.3 lists. It displays its BCP 47 tag, or the code as written where it has none.
- **The front page had no links to the guides,** which section 3.4 requires. It now links the field guide, the JSON contract, the stability guide and the examples, and it shows the quick start of section 15.1.
- **`asynchronous::detect_source` named no example;** it now names `AsyncPositionalSource`'s, which detects a source both ways.
- **Section 3.3 did not say** that the options, `Limits`, `AttachmentHandling` and `SectionRequest`, and `DeriveOutcomeError` have no serialized form; it does now. A test asserts both traits on the 160 types that have one.

These choices were made without asking, each open at G2.5:

- **The display of a language** is its tag, else the code as written, as the type's own example wrote it by hand. `Display` is for people and outside the stability contract (section 3.3).
- **Where the compile-fail tests stand.** A private module, `downstream`, built only for the crate's own tests and for rustdoc's collection of doc tests, so the rendered documentation shows none of them. Each test stands on an item named after its type, so a failure names the type, and the crate's own tests match each enum's list exhaustively, so a list that misses a variant does not build.
- **The examples under the lint table.** The spike checked the scenarios with Clippy's default lints; the workspace's table also denies unchecked arithmetic and indexing in examples. Four programs changed without a new rule: a depth grows with `saturating_add`, an indent with `saturating_mul`, a range is read with `get`, and `map(..).unwrap_or_default()` became `map_or_default`.
- **The earlier compile-fail tests.** Of the four that the skeleton's slices wrote, those of the payloads of a string enum and of an enum that carries data already had a twin that compiles; the payload of a typed detail and `Generator`'s `deserialize` without the trait in scope each gained one.
- **The surface tests** are an integration test, `tests/surface/`, so they see the library as a dependent crate does: the traits of section 3.3 at compile time, and every entry point through `&mut` of its reader or source (C-RW-VALUE).
- **The examples' features in CI.** CI's `cargo-hack` runs built the library's targets only, so an example's required features were checked by `cargo hack clippy --all-targets` run by hand, as this change was. The review below had CI build every target.

**The review of tasks 12 and 13.** On 2026-11-27 the maintainer reviewed the staged examples and contract tests: three findings of priority 2 and eleven of priority 3, with `node scripts/check.ts` and `git diff --cached --check` passing. Each holds. The maintainer chose two of the fixes:

- **A field's privacy is checked by the structure check.** The struct-literal test proves that a struct has a private field, not that each one is: `Size` with only `width` public still refused the literal. The structure check of plan D23 now refuses a field of the library's source declared `pub` without a restriction, outside the embedded tests (section 14); made public, `Size::width` gives that finding. The alternatives were a compile-fail test for every field, several hundred doc-test builds, and narrowing the claim alone.
- **The package ships no integration tests,** as plan section 9.7 says: the manifest excludes `tests/`, and Cargo drops their targets from the published manifest with a warning for each. The alternative was to amend section 9.7 to ship the tests that need only registry dependencies.

| Finding | Change | Sections |
|---|---|---|
| The spike's tests of the source protocol were deleted with no record: a pending read asked again with the same range, a source reused after a dropped probe, and no read of zero bytes | In Phase 2 the library reads nothing, so they cannot run yet. [`deferred-cases.md`](deferred-cases.md) section 5 keeps their inputs and expected results for plan Phase 3, and its status no longer claims that the library's tests took over every other case. The surface tests also took over the spike's remaining bounds: the model types and the prober are `'static`, and the completeness statuses are returned by reference | 15 |
| A forward-only reader's rest was compared with the input after the cursor, which passes when the probe consumes more than it counts, and blocking `detect_stream` was not run | The surface tests compare the cursor with the bytes that the result counts, for blocking `probe_stream` and `detect_stream` and for both runtimes; before detection finds a format the primary input is the only source | — |
| The struct-literal test does not catch a field made public beside a private one | The structure check, as chosen above; `api-guidelines-checklist.md` claims construction only for the test | 14 |
| `dump_tags` printed two untitled sibling chapters alike, as "chapter 0" | It prints the edition and the chapter's path, and the title as a quoted string. `EntityLocation`'s rustdoc example had the same gap and prints the path too | 15.4 |
| `scan_directory` wrote a file's lines in separate writes, so another worker's lines could come between them | Each file's lines are written under one lock of standard output after its probe | 15.9 |
| `video_summary` printed a rate beside a variable mode as "constancy not shown" | A variable mode is printed with its rate | 15.2 |
| `default_audio_language` called the first audio stream "default audio" when none is marked default | It says "first audio, none marked default" | 15.3 |
| The quick start wrote a title as it came, so a line break split the line and a quote made it ambiguous | A title is written as a quoted string with its quotes and control characters escaped, and a third test covers one | 15.1 |
| The quick start's complete fixture had a primary language and a title but empty `languages` and `titles` | The fixture holds both lists, from which the primary values come | 15.1 |
| `format_details` printed a newer kind's empty lists as if nothing were recorded | It says that a newer kind's lists are not read. The accessors' and `UnrecognizedDetails`'s rustdoc say so too | 11.1, 15.10 |
| `format_details` printed an observed value of a newer kind as "at least {kind}" | It prints a bound of that kind. `ObservedBound`'s rustdoc example had the same pattern and prints "a value of the kind …" | 15.10 |
| The package shipped `tests/`, which plan section 9.7 excludes | As chosen above; the expected package list drops the 47 files | — |
| CI's feature-combination build left out the examples | It builds every target of every combination, the examples and the tests included (plan section 9.8) | — |
| `examples.md` and section 15 said that every example runs to an ordinary error | They tell the probe's outcome from the program's exit status: eleven exit unsuccessfully, `export_json` and `scan_directory` successfully | 15 |

**The second review of tasks 12 and 13.** On 2026-11-27 the maintainer reviewed the staged snapshot again, which the fixes above had not yet joined: four new findings, one of priority 2 and three of priority 3, besides the fourteen above, with `git diff --cached --check` passing, and the surface tests and the quick start's tests passing in a copy of the index. Each holds; the third was already fixed outside the index. The maintainer chose one of the fixes:

- **`dump_tags` is tested like the quick start,** since its targets were misreported a second time. Its rendering half, `print_tag_sets`, writes to any `io::Write`, and four tests compare the text written for tag sets read from JSON byte for byte: a level that has a number and no name, beside a tree of tags and a value of two lines; every kind of target, with a chapter's path; an incomplete scope, with a level that has a name and no number; and a scope and a reference kind of a newer version (plan section 9.7). The alternative was to check the fix outside the repository, leaving the example compile-only until Phase 5.

| Finding | Change | Sections |
|---|---|---|
| `dump_tags` printed a level that has a number and no name as "no level" | It prints the number, the name, both or neither. A Matroska level always has its number, `TargetTypeValue`, which defaults to 50, while its name, `TargetType`, is optional (RFC 9559 sections 5.1.8.1.1.1 and 5.1.8.1.1.2) | 15.4 |
| `dump_tags` read a target scope of a newer version as targets that were not read, and a reference kind of a newer version as an identifier unresolved in the report | It matches `Incomplete` and `Unmatched` by name and names a newer scope or kind as written. An incomplete scope says that the targets were not all read or kept, since the probe can also read a target that it cannot keep | 15.4 |
| The surface tests dropped the spike's assertion that `MediaReport` and `Prober` are `'static` | Already fixed by the changes above: every model type, `MediaReport` among them, is asserted `'static`, and `Prober` is asserted `Send` and `'static` | — |
| `api-guidelines-checklist.md` said that every derived `Debug` writes its type's name | It says that a struct's writes the struct's name, and an enum's the name of its variant, as the standard library documents | — |

Two more changes came from revising them:

- **The file's text in `dump_tags`.** A tag's name and value and the flat title were written as they came, so a value of several lines broke the tree, as a title did in the quick start. They are written as quoted strings, and a tag that only groups its children no longer ends in " = ".
- **The changelog** said that each example ends with an ordinary error. It says that each probe does, as `examples.md` does since the review above.

**The third review of the G3.2 proposal.** On 2026-11-27 the maintainer's third review of the test kit's proposal, `docs/design/test-kit.md`, asked what a file probe gives when its retained-data limit cannot hold the charge of its own path, which plan section 7.5 makes the probe's first. The maintainer chose that the path is left out and the entry stays, rather than a path kept outside the limit. Section 6.15 states the rule, and section 5.3 counts it among the things whose loss stops no part, so `exhausted(&Limit::RetainedData)` holds without a part that `first_stopped()` names for it. The path's display string and raw form are the strings that the charge covers, so nothing of the path is kept. Plan Phase 3, task 7, tests a file probe at its own limit one byte below the charge and exactly at it.

**The review of plan Phase 3, task 7.** On 2026-11-29 the maintainer's review of the budget read a stream declaration, a diagnostic and a companion that a toy probe under no working memory read whole and then dropped, uncounted, where the walk's own storage did not fit. Counting each was refused by the record's rules, which accepted an omitted count only beside `Streams`, `Diagnostics` or `RetainedData`. The maintainer chose to count it, with `WorkingMemory` standing wherever `RetainedData` does in the rules of the omitted counts (section 5.3), rather than to hold the item in a fixed slot of the walk. The same rule serves a list of the report that the allocator refuses, which plan section 7.5 stops with the working memory named. The reader checks the amended rule, and `json-output.md` section 7.2 states it for the wire form. The joint review of G3.6 confirms the amendment.

**G3.5, the detection inventory.** On 2026-12-06 the maintainer approved the detection inventory of `0.1.0` and its public contract, `docs/design/detection.md`, with the amendments that its section 13 lists. Section 5.1 takes the outcomes of a probe whose detection identified a detect-only format or the RIFF family beside an entry with a check that waits at a limit or the pinned prefix, the candidates of a probe that the pinned prefix kept from deciding, the confidence of an error's candidates, an entry that detection did not decide beside the candidate used, the validation checks, and a family's place in the rank. Section 6.4 names the fifty `Format` variants. Section 8 takes the four named levels of `Confidence`, an insufficient detection without a reason or a length at the pinned prefix, and the least length that decides.


**G3.6, the phase gate of plan Phase 3.** On 2026-12-09 the maintainer's gate review of plan revision 156 held the gate on, among other items, three questions of detection that its approval had left open. The maintainer chose that detection's outcome stands where the bytes that a source delivered before a failed read already decide every rule, which amended R19 through GS.4 and section 4.4 here; the two others, a second access unit delimiter of the NAL-unit runs and the EBML header's children that it holds once, change `docs/design/detection.md` alone. The review of those items, the same day, read the rules after one whose read failed wait for bytes that the source held, and the rustdoc of the source traits and of the detection entry points still promise that every failure ends the probe; the maintainer chose that a probe asks a source nothing more once a read of it failed, which section 4.4 states with the bytes that the source holds. The second review of those items, the same day, read the procedure of section 5.1 still send every failure to `SourceFailed`, which now carries the exception and the failure that a later check or walk meets, and read the cache's blocks of a failed source keep detection's store from the bytes that a rule waited for; the maintainer chose that those blocks go back one at a time, never one that holds a byte of the read that needs the room, which section 4.4 states.

**Plan Phase 4, task 1.** On 2026-12-10, when the phase began after G3.6, the maintainer chose the identification `UnsupportedVersion` for a codec configuration of a version that this version does not read (section 5.4), and the naming of a codec's details beside a format of the same name (section 11.2). The task added `CodecDetails::Flac` and `details::flac::FlacDetails`, which `details` re-exports (section 11.1); the review of revision 163 of the task, on 2026-12-11, made `details::flac` public, as section 11.2 promised. New variants and types of open sets are compatible; G4.1 confirms them with the phase.

**Plan Phase 4, task 2.** On 2026-12-11 the maintainer chose how the codec registry fixes the variants of `Codec` for `0.1.0` (section 6.4): one per codec of a family that plan section 4.2 lists as one row, `PlainText` for the plain-text subtitles of Matroska, `Pcm` for the A-law and µ-law of ITU-T G.711, `DtsUhd` apart from `Dts`, and the base codec for a track that holds an extension or a part of its stream. The task added 49 variants, which are compatible; G4.1 confirms them with the phase.

**Plan Phase 4, the review of task 2.** On 2026-12-11 the maintainer's review of revision 166 found that plan section 4.3 identifies Speex in a wave-format track from the WAVE registry, which had no tag for it. The maintainer approved the format tag 0xA109 of the community list of format tags through GS.2, and `Codec::Speex` joins section 6.4's list, 72 variants in all, a compatible addition that G4.1 confirms with the phase. No other public item changed: the registry's fifth entry state, a code whose configuration names its codec, is internal, and such a code gives `Codec::Unknown` with its raw identifier kept until the parser that reads the configuration names the codec.

**Plan Phase 4, the second review of task 2.** On 2026-12-11 the maintainer's review of revision 167 changed no public item. The registry's tables gain the AVI codes of RFC 2361 that name a codec and the ISO sample entries `icpv`, `icpa`, `icpt`, `icps`, `m4ae`, `stxt` and `sbtt`, and `A_MLP` promises no parsed header, which changes what a code names, not the types of section 6.4. Detection reads AC-3 syncframes of `bsid` 9 and 10, which the Matroska codec mapping gives for the halved and quartered sample rates, in every carriage, as the maintainer chose: an AC-3 stream of them is detected as AC-3 (section 5.1), with no new variant.

**Plan Phase 4, the third review of task 2.** On 2026-12-12 the maintainer's review of revision 168 changed no public item. A registry code that points to a code of another namespace carries the most support that the codec named there may have, identification only for the MPEG-4 audio enhancement layer `m4ae`, so such a track's header state is "identified" whatever its object type names (section 6.4); the tables gain QuickTime's `2vuy` and the RIFF code `Y410`, both uncompressed video, from two sources approved through GS.2. The values' fuzz target, which the published build does not have, refuses a codec code of another width than its namespace's when a seed is encoded.

**Plan Phase 4, the fourth review of task 2.** On 2026-12-12 the maintainer's review of revision 169 changed no public item. Detection's reading of AC-3's `bsid` 9 and 10, alone and among TrueHD's access units, which the second review made, changes what a published build reports for the same input, so the changelog lists it under "Changed output", as the maintainer chose (plan section 9.6); a unit test holds TrueHD with those syncframes between its access units and before them.

**Plan Phase 4, task 3.** On 2026-12-12 the maintainer chose distinct A-law and µ-law encodings, complete byte maps and dimensions for verified Opus matrices, and the original WAVE extra bytes. Sections 6.6 and 11.1 give the new audio enums and four typed detail variants. The normalized fields follow the [field guide](../guide/fields.md#56-xiph-and-lossless-audio).

**First review of Phase 4, task 3.** On 2026-12-12 the maintainer chose to expose all six prescribed QuickTime version 2 fields and retain their actual values. Sections 6.6 and 11.1 also clarify the representation of G.711, WAVE format tags and exact QuickTime clocks.

**Second review of Phase 4, task 3.** On 2026-12-12 the maintainer chose the prefix to retain on excess data in each framing mode and the two accepted QuickTime version 1 compression identifiers. Section 11.1 and the [field guide](../guide/fields.md#57-pcm-and-speech) describe the behavior. The public signatures are unchanged.

**Third review of Phase 4, task 3.** On 2026-12-12 the maintainer chose the parsed Opus prefix and the handling of mapping fields from newer writers in section 11.1. The [field guide](../guide/fields.md#57-pcm-and-speech) covers the independent QuickTime version 1 placeholder checks. A later syntax failure preserves earlier field warnings and the stored prefix. Public signatures are unchanged.

**Phase 4, task 4.** On 2026-12-12 the maintainer chose three detail variants for MPEG-4 audio configuration, common fields for additional AAC types, a separate core count and a partial status for uncertain extensions. A protected ADTS header retains its positions and header CRC. A known frame boundary allows MPEG 2.5 and free format within the available evidence. See [the task decisions](../plans/plan-init-project.md#phase-4--codec-header-parsers-core-set).

**First review of task 4.** On 2026-12-13 the maintainer chose empty configuration details with `Codec::Unknown` until the first type is complete and allowed same-major writers to improve the header status even for plain LC. The [JSON guide](../guide/json-output.md#83-aac-and-mpeg-audio) describes the checks on complete and truncated records.

**Second review of task 4.** On 2026-12-13 the maintainer chose to omit an incomplete ADTS length when its high bits already prove damage. A later writer can supply known fields after a program configuration without naming that element in a way this reader recognizes. The final header word settles completion for both frame formats even when the payload can affect the output.

**Third review of task 4.** On 2026-12-13 the maintainer chose to accept a stricter writer's damage report for those frame field violations. This reader still preserves the fields and emits warnings. When a writer reports a parsed program configuration with `extension_flag` set, it must supply `extension_flag_3` even if there is no trailing marker. A work limit reached after a matching PS identifier leaves the earlier fields intact and `parametric_stereo()` absent.

**Fourth review of task 4.** On 2026-12-13 the maintainer chose `aac.extension_sampling_frequency_index` for a reserved extension index and `aac.extension_sampling_frequency` for a zero explicit extension frequency. Keep the existing core warnings, including `audio.sample_rate_zero` for an explicit zero.

**Plan Phase 4, task 5, part 5a.** On 2026-12-13 `CodecDetails` gains `Ac3(Ac3Details)` and `EnhancedAc3(EnhancedAc3Details)`, with `details::ac3` and `details::enhanced_ac3` public, and `EnhancedAc3Substream`, the record of one substream that the E-AC-3 details list. `Speaker` gains the ten positions of section 6.6. Each addition is compatible: the enums are open and non-exhaustive, and each type has its compile-fail doc test and its twin in `downstream/`. The maintainer chose seven rules before the part: four parts for task 5, the speakers, the walk of an E-AC-3 access unit, the DTS refinement as a profile, the bit stream information read whole and kept in part, the codec that a syncframe's `bsid` decides, and a broken walk malformed. After the part's review, the same day, `Ac3Details` gains `reserved()` and `EnhancedAc3Substream` gains `first_reserved()` and `second_reserved()`, the specific boxes' reserved bits as stored, which must be 0 (ETSI TS 102 366 sections F.4.2.8, F.6.2.6 and F.6.2.11), as the field guide's rule for a forbidden value keeps them; `substream_identifier()` keeps its number, which the form writes as a decimal string (R24). Each addition is compatible. After the part's second review, the same day, `EnhancedAc3Substream` implements neither `Copy` nor `Default`, which section 3.3 gives no type of the report model but the value types and the options: a default record wrote `{}`, which its own reader refused. The surface test refuses either trait on every model type but those. Nothing is released, so no caller loses them. After the part's fourth review, the same day, `EnhancedAc3Details::substreams()` returns `&[EnhancedAc3Substream]`, empty where none was read, as rule 2 of section 5.1 gives a list, where it returned an `Option` of a slice; nothing is released, so no caller depends on the old signature.

**Plan Phase 4, task 5, part 5c.** On 2026-12-14 `CodecDetails` gains `Dts(DtsDetails)`, with `details::dts` public: a frame's core frame header and the header of its first extension substream, or the DTS specific box `ddts`, each field as stored. `DtsDetails::presentations` and `DtsDetails::assets` are slices of the records `DtsPresentation` and `DtsAsset`, one for each audio presentation and audio asset of the extension substream, written always and required on input, as `EnhancedAc3Details::substreams` is (sections 5.1 and 3.3); like `EnhancedAc3Substream`, the records are neither `Copy` nor `Default`. Each addition is compatible: the enum is open and non-exhaustive, and each type has its compile-fail doc test and its twin in `downstream/`. The maintainer chose eight rules before the part: what a core frame's extension audio gives, that presentation 0 of extension substream 0 gives the channels where it activates asset 0 alone, how much of a frame is read, that the extension substream's CRC is not verified, where the loudspeaker masks' surround pairs go, that a `VERNUM` above 7 is an unsupported version, what the details keep, and how the profile is named. A profile's coded value may be absent: a core frame alone has its name only (section 6.4).

**Plan Phase 4, task 5, part 5d.** On 2026-12-15 `CodecDetails` gains `Ac4(Ac4Details)`, with `details::ac4` public: the decoder specific information of the AC-4 specific box `dac4`, `ac4_dsi_v1()` or TS 103 190-1's `ac4_dsi()` of version 0, each field as stored. `Ac4Details::presentations`, `Ac4Details::substream_groups`, `Ac4Details::substreams` and `Ac4Details::targets` are slices of the records `Ac4Presentation`, `Ac4SubstreamGroup`, `Ac4Substream` and `Ac4Target`, each list in the order of the syntax, a presentation's groups or substreams and its targets after those of the presentations before it, written always and required on input, as `DtsDetails::presentations` is (sections 5.1 and 3.3); the records are neither `Copy` nor `Default`. A presentation's name and a language tag are text where their bytes are UTF-8 and bytes otherwise (`json-output.md` section 5.3). `Speaker` gains `BottomFrontLeft`, `BottomFrontRight` and `BottomFrontCenter`, AC-4's `Bfl`, `Bfr` and `Bfc` (section 6.6). Each addition is compatible: the enums are open and non-exhaustive, and each type has its compile-fail doc test and its twin in `downstream/`. The maintainer chose seven rules before the part: that `ac4_dsi_version` 0 is read too, that the presentations a decoder may select, every one but those that their filter disables or that hold EMDF substreams alone, give the stream's values only where they agree, that the immersive signaling lists the kinds that the presentations' fields show, what the details keep, that a `bitstream_version` above 2 warns, and that a constant bit rate alone gives the stream's bit rate.

**Plan Phase 4, task 6, part 6b.** On 2026-12-16 `CodecDetails` gains `Av1(Av1Details)`, with `details::av1` public: the fields of an AV1 sequence header OBU, its OBU header with `obu_size` and `sequence_header_obu()` through `film_grain_params_present` (AV1 specification, sections 5.3 and 5.5), each as stored and one that the header's branch does not read absent. `Av1Details::operating_points` gives its operating points, a slice of `Av1OperatingPoint`, and `Av1Details::configuration` the AV1 codec configuration record before it as `Av1CodecConfigurationDetails`, absent where the header came from a temporal unit; a record of a version other than 1 keeps its marker and version alone, and neither record is `Copy` nor `Default` (section 3.3). A frame rate beyond the exact range is an exact value of the stream's `frame_rate` (R24). Each addition is compatible: the enum is open and non-exhaustive, and each type has its compile-fail doc test and its twin in `downstream/`. The maintainer chose four rules before the part: a temporal unit is searched for its sequence header past the OBUs that may come before it, a packet's frame ending the search and a stream walking on; the record's fixed fields are read with the sequence header of its `configOBUs`, whose values stand where the two disagree; the `av01` codecs string comes only beside such a header, without its defaults; and a reserved `seq_profile` is of an unsupported version.

**Plan Phase 4, task 6, part 6a.** On 2026-12-15 `CodecDetails` gains `Vp8(Vp8Details)` and `Vp9(Vp9Details)`, with `details::vp8`, `details::vp9` and `details::vp_codec_configuration` public: the uncompressed data chunk of a VP8 key frame (RFC 6386 section 9.1), and the uncompressed header of a VP9 key frame or intra-only frame through `render_size()` (VP9 section 6.2), each field as stored and one that the frame's branch does not read absent. `Vp8Details::configuration` and `Vp9Details::configuration` give the VP codec configuration box `vpcC` of an ISO sample entry as the record `VpCodecConfigurationDetails`, which both codecs share and which is neither `Copy` nor `Default` (section 3.3); it is absent where no box was read, and a box of a version other than 1 keeps its version alone. Each addition is compatible: the enum is open and non-exhaustive, and each type has its compile-fail doc test and its twin in `downstream/`. The maintainer chose eight rules before the part: its delivery in two parts, AV1 after the VP family; the v1.3.0 edition of the AV1 binding; a VP9 packet's first frame read through its render size, a frame that refers to others holding no header; VP9's `color_space` giving the matrix coefficients and the range alone; the nine fields of the `vpcC` codecs string always; a VP8 frame of a version above 3 identified as of an unsupported version; the box nested in each codec's details; and a VP8 dimension of 0 giving no size, with a warning.

**Plan Phase 4, task 5, part 5b.** On 2026-12-13 `CodecDetails` gains `TrueHd(TrueHdDetails)`, with `details::truehd` public: the configuration that a TrueHD major sync states, or the MLP specific box's `format_info` and `peak_data_rate`, each field as stored. `Speaker` gains the four positions of section 6.6. Each addition is compatible: the enums are open and non-exhaustive, and the type has its compile-fail doc test and its twin in `downstream/`. The maintainer chose seven rules before the part: the 8-channel presentation gives the channels, the table follows where the two Dolby documents agree, a wrong check nibble or signature is malformed and the CRC is not verified, the first access unit carries a major sync, the details keep the configuration, a packet holds one access unit, and a constant rate gives the bit rate. The normalized audio fields that a codec header gives gain the immersive signaling of `AudioInformation::immersive` (section 6.6), which a 16-channel presentation's channel meaning states; the public type is unchanged.

**The review of the plan at revision 265.** On 2026-12-24 the maintainer's review tried the form with reports of later phases and found no room for two of them, and no state for a header in another file. Three things follow, all compatible, for G8.1 to freeze. `Identification` gains `ExternalMedia`, a final state (section 5.4). `MapState` gains `NotFound`, with the checks of section 6.11. And a stream's header that lies in a companion that was not read has the companion's reason, which stood against the companions alone (sections 5.4 and 6.15); the maintainer chose this over a new kind of reason and over a final state. The two scan windows of `0.3.0` are limits and no options (section 4.5), also the maintainer's choice. The specification adds the rule that the reason is that of the first companion that the search needed, and that a header with a companion's reason stands beside companions that fell short for the same cause.

**The review of the plan at revision 269.** On 2026-12-24 the maintainer's review tried 52 more reports and found two kinds that the reader refused for good. `Streams` and `HeaderBytesPerStream` now stand against each part that they can keep from being read in a later phase (section 4.5), and a limit of a newer version beside an omitted count (section 5.3). Both changes accept more and refuse nothing new. The review of revision 270, the same day, found that the first also accepted a report whose discovery was complete beside timing or tags that `Streams` had cut short, which contradicts itself: the limit is paired with discovery alone (section 4.5).

**The review of the plan at revision 271.** On 2026-12-24 the maintainer's review tried 73 reports of later phases and found one contradiction that the reader still accepted, of any limit: `first_stopped()` named a part for a limit that no reason of that part named, with no reason omitted. A `Completeness` now holds a reason for each such limit, kept, first or counted (section 5.3), as every record that the library builds does. No report of a later phase is ruled out by it, since a limit is paired with a part only as its reason is recorded.

**The review of the plan at revision 276.** On 2026-12-24 the maintainer's review tried 17 more reports of later phases and found that the reader refused the details of a header of another form for 28 of the 29 kinds, since it held details without a field that it knows to the header state. Reading now takes them beside every state but that of a header which the report could not keep (sections 5.4 and 11.1), which accepts more and refuses nothing new, and a later form keeps its fields in members of its own. `PgsDetails::frame_rate()` became `frame_rate_code()`, so that its 16 is not read as 16 frames per second.

**The review of plan revision 278.** On 2026-12-24 the maintainer's review tried 22 more reports of a stream with headers of two forms. Reading refused the per-stream header limit against the companions, where it had cut the second form in a companion, and no other part could hold that reason; the limit now stops the companions too (section 4.5), which accepts more and refuses nothing new. And a second form in the probed file itself, cut short, had been left to a diagnostic beside a complete report, which R23 rules out: discovery falls short for it (section 5.4).

**The review of the plan at revision 279.** On 2026-12-24 the maintainer's review found that companion lookup would have taken `UnwindSafe` and `RefUnwindSafe` from `Prober`, which section 13 said it would not change. As the maintainer chose, `Prober` keeps both, and sections 3.3 and 13 say how. Two gaps in the rules on shortfalls are closed too: a reason of discovery that names a stream never means a missing stream (section 5.3), and a header that lies in a companion names its stream against the companions too, with one rule for a companion that was opened and ends inside the header (section 5.4). Reading accepted all of these before.

**The review of plan revision 280.** On 2026-12-25 the maintainer's review found the example of `DiscoveryStatus` telling a caller that no stream is missing beside a status of a newer version, and four shortfalls that two writers could still report differently. A status of a newer version now says that streams may be missing, and section 5.3 lists which reasons of discovery name a stream, the audio inside a DV stream and an omitted reference of one stream among them; a companion that was not read gives the companions one reason without a stream (sections 5.4 and 13); and a header that no companion holds is a shortfall of the headers alone (section 5.4). Reading is unchanged.

**The review of plan revision 281.** On 2026-12-25 the maintainer's review read three reports whose own records say that streams are missing while the example of `DiscoveryStatus` answered that none is. The review left it open whether reading refuses them or the example asks more; reading refuses them, so that one question to `reasons()` stays enough for every caller (section 5.3). Two more reports of the same fault, found while fixing it, are refused too: the stream limit exhausted beside no part that it stopped (section 4.5), and a reason of a stream that speaks of the whole input (section 5.3). Three gaps for later writers are closed: a DV frame that was cut (section 5.3), an opened companion that gave no byte (section 5.4), and companions that share a reason (sections 5.3 and 13).

**The review of plan revision 282.** On 2026-12-25 the maintainer's review found two reports that still said themselves that streams are missing while the example of `DiscoveryStatus` answered that none is, both through an exception for a newer version: a reason of a newer kind that named a stream, and a part of a newer version that the stream limit was paired with. The stream limit now has its reason of discovery whatever stands beside it (sections 4.5 and 5.3). It also read one omitted reason stand for two shortfalls of two parts, since two minimum counts were each held to `omitted_reasons()` alone; reading now holds one, of the fewest reasons that give everything together (section 5.3). Three rules for later writers are corrected: a DV frame that was read and shows no audio leaves discovery incomplete, and an earlier stop of a limit stays the first (section 5.3), and a header that one companion gave a part of keeps that part where the next gives no byte (section 5.4).

**The review of plan revision 283.** On 2026-12-25 the maintainer's review found three kinds of report that no probe can write and that reading accepted: a header whose reason a companion of the report cannot have had, taken as omitted (sections 5.4 and 5.5); a companion refused by the retained data beside its reference that the limit left out, with one reason of the companions for the two (section 5.3); and the stream limit exhausted beside no refused declaration (section 4.5). Reading refuses all three, and holds two more statements to the companions' reasons in the same way: companions that are not enabled, and an expected companion that no entry requested (section 5.3). Three descriptions are corrected: where a reason is not repeated, a DV frame whose fields the report cannot keep (section 5.3), and what the external references tell of companions that share a reason (section 13). Found on the way: a header's `CompanionLimited` had stood for a limit that the record says stopped the headers, which it no longer does (sections 5.3 and 5.4).

**The review of the plan at revision 284.** On 2026-12-25 the maintainer's review approved the plan and raised four points of this document, two for G8.1 and two for G14.3. A source-table entry whose reservation the allocator refuses had no reason that reading accepts: `CompanionLimited` names `WorkingMemory` before a request too (sections 5.5 and 13), which accepts more and refuses nothing new. The rule on the fields that the report could not keep spoke of any reason that names `RetainedData`; it means `LimitExhausted`, and a companion that the limit refused leaves the fields that an earlier one gave (section 5.4), as reading already had it. As the maintainer chose, `limit_reached` takes a type of its own, `ResolverLimit`, and the identifier of a DVD title set's object file holds the file's number (section 13); neither has shipped. They also settled a question that revision 284 had left open: reading asks for the external reference of a companion that was never requested, listed or counted (section 6.12), which refuses reports that no probe writes.

**The review of plan revision 322.** On 2026-12-30 the maintainer's review raised two points of this document, both for G5.2. Two quantities of one stream, such as the x coordinates of red and green, had one name in the details, so that no reader could tell them apart and reading refused the second. As the maintainer chose, over a separate member for the component, a name leads through the members of its structure (section 11.3), which changes the names of FFV1's two chroma subsampling factors. And the offset of an error says where a read failed, which is ahead of what a partial report holds once a probe goes back in its input (section 10.1). As the maintainer chose, over a member of its own or no check at all, the reason of the stream's header tells such an error. The review of revision 323 narrowed that to a header that was begun, beside no declaration that the failure cut short, since a header that was not attempted has the same reason (sections 5.4 and 10.1).

**The gate review of plan revision 370.** On 2027-01-02 the maintainer's review approved the API and raised one point of this document, for G5.2 and the freeze at G8.1: a stream without a packet, or whose packets hold no header, left a whole file incomplete for "truncated input". As the maintainer chose, over an incomplete report with a reason of its own and over one value for both, `Identification` has two more values, `NoPackets` and `NoHeader`, which are final (section 5.4). Both are additions to an open set. The rule holds for a header in a companion too, where the review of revision 280 had called it a shortfall. Packets that are declared encrypted give `Protected` also where nothing says whose they are (sections 5.4 and 11.4).

**The review of plan revision 371.** On 2027-01-02 the maintainer's review found the new states right and two cases in which a header that was missed looked final: a packet ahead of its stream's declaration, whose stream was reported without packets, and a configuration record beside a first sample that damage hides, whose header counted as parsed. Section 5.4 now states both, and that damage behind what a parser needed of a packet hides nothing. Section 11.4 limits its sentence on a track without a block to a header that lies only in blocks that can be read. No type or member changes.

**The review of plan revision 372.** On 2027-01-02 the maintainer's review found that the documents and the parsers disagreed on a packet that damage breaks off inside its header. Section 5.4 now says that such a packet does not end there, so that its first bytes alone make no header malformed or whole, and that a header which any packet began, not only the last, was cut short where no later one completes it. No type or member changes.
