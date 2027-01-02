# Specification map

| | |
|---|---|
| **Status** | Written for G3.6 on 2026-12-09, at revision 157 of the plan, and revised at revision 158 after the review of G3.6's items, which asked the check to read every cell whole, and at revision 159 after its second review, which asked every row of section 3 to list a module, as the skeleton of plan Phase 3: the areas of the library that have code, `detect/`, `codecs/` and `utilities/`. Each format phase adds its modules and the specifications that they follow (plan section 11). Plan Phase 4, task 1, at revision 161 on 2026-12-10, added the FLAC codec's modules, the shared mapping of `codecs/` and `tags/`, with RFC 9639, the FLAC binding to ISO base media and the Vorbis comment. Plan Phase 4, task 2, at revision 166 on 2026-12-11, added the codec registry, `registry/`, with the sources of its tables, and the review of task 2, at revision 167 the same day, the sources of a codec that a configuration names and of two format tags, and its second review, at revision 168 the same day, the 2015 edition of ISO/IEC 14496-12 for the ISO sample entries and the Matroska codec mapping for AC-3's detection, and its third review, at revision 169 on 2026-12-12, Apple's technical note TN2162 and Microsoft's page of 10-bit and 16-bit YUV formats for two codes of the registry, and ETSI TS 102 366 and the Matroska codec mapping for TrueHD's detection, which reads AC-3 syncframes. Phase 4 task 3 added the Opus, Vorbis, ALAC and PCM readers at revision 171 on 2026-12-12. Revision 172 ties the WAVE frame and rate checks to the RIFF PCM formulas and the six fixed fields to QuickTime sound sample description version 2. Revision 173 traces whole-byte sample storage to the RIFF examples and the channel and fixed fields to all three QuickTime versions. Revision 174 traces unrecognized Opus identification families to RFC 8486 sections 5.2 and 6 and the PCM placeholders to QuickTime version 1. Revision 175 adds AAC and MPEG audio and moves the shared frame arithmetic into the utilities. Revision 199 adds VP8 and VP9 with RFC 6386, the VP9 specification, the VP binding and ITU-T H.273 for the code points of a video header, and moves the bounded record that the audio and video readers share into `codecs/reading/`. Revision 185 adds the TrueHD reader and the MLP sync's check that it shares with detection, and the Dolby descriptions to the shared audio layout. Revision 186, after the review of revision 185, gives the 16-channel presentation's immersive signaling a module of its own. Revision 189 adds the DTS reader, the synchronization words and sizes that it shares with detection, and TS 102 114 to the shared audio layout, whose count of a mask's channels TrueHD and DTS share. Revision 191, after the second review of revision 189's part, gives the least end of the extension substream's header and of its asset descriptors a module of its own. Revision 192, after the third review, traces the header of the DTS specific box's `ReservedBox`, which the DTS reader now reads, to the box structure of ISO/IEC 14496-12. Revision 193, after the fourth review, adds `codecs/audio/dts/extent.rs`, the sizes of a frame's structures against a packet's end. Revision 195 adds the AC-4 reader of plan Phase 4, task 5, part 5d, after TS 103 190-1 and TS 103 190-2 with RFC 6381 for its codecs parameter, the immersive kinds that it shares with TrueHD, the places of a record's bytes, which the Opus and PCM readers share with it, and the writer of bits from which the tests of the DTS and AC-4 readers build their structures. `codecs/audio/dts/due.rs`, the least end of a structure's fields, moves to `codecs/audio/due.rs`, which the AC-4 reader shares. Revision 197, after the second review of plan Phase 4, task 5, part 5d, maps `codecs/audio/ac4/most.rs`, the most bytes of the AC-4 header and presentations, to both parts of ETSI TS 103 190. Revision 198, after the third review of that part, maps `codecs/audio/ac4/reach.rs`, the lengths that the box can still take as its fields read show them, to both parts too, and `codecs/audio/due.rs` gains the most end of a structure's fields beside the least. Revision 202 adds the AV1 reader of plan Phase 4, task 6, part 6b, after the AV1 specification and its ISO binding, with the Matroska codec mapping for its temporal units and RFC 6381 for its codecs parameter; the OBU header's types and `leb128()`, which detection shares with it, move to `utilities/av1/`, and DTS's lists of records to `codecs/reading/lists.rs`, which the AV1 details share. Revision 206 adds the readers of plan Phase 4, task 7: MPEG-1 and MPEG-2 video after ITU-T H.262, the description of ISO/IEC 11172-2 and its course table of the pel aspect ratios; Motion JPEG after ITU-T T.81, T.871 and the OpenDML extensions; ProRes after SMPTE RDD 36; DV after the description of IEC 61834-2, SMPTE ST 314, the consumer packs' patent and RFC 6469; and FFV1 after RFC 9043, whose CRC joins `utilities/crc32/constants.rs`; each with the Matroska codec mapping where it gives a carriage's layout. Revision 214 adds the H.264 readers of plan Phase 4, task 8, part 8a, after ITU-T H.264, the committed description of ISO/IEC 14496-15, RFC 6381 and the bindings of their carriages, and revision 223 the modules of part 8b, the first picture's activation, its resolution, the candidates' agreement, the record's declared values and the step that joins a record and its first access unit, moving one set's normalized fields, which ITU-T H.273 gives their code points, from `map.rs` to `normalized.rs`; revision 224, after the review of revision 223, adds `codecs/video/h264/slice.rs`, the first fields of a slice header read byte by byte, each byte once; and revision 227, after the review of revision 226, adds `codecs/video/h264/delays.rs`, the delay fields that a set's HRD parameters call for in a buffering-period message and the rules of the message's presence, and `codecs/video/h264/extension.rs`, the record's High-profile extension and the bytes after the record, moved from `record.rs`; and revision 230, after the review of revision 229, adds `codecs/video/h264/recovery.rs`, the warnings of a recovery-point message's fields, and splits the H.264 reader's constants into `codecs/video/h264/constants/`, those of its units, those of the SEI messages that it reads and the findings of its mapping; and revision 231, after the review of revision 230, adds `codecs/video/h264/escaping.rs`, the emulation prevention bytes that the rest of an SEI message's payload takes, and `codecs/video/h264/message.rs`, what the walk reads of the first SEI message, moved from `links.rs`; and revision 234, after the review of revision 233, adds `codecs/video/h264/suffixes.rs`, the values that a buffering-period message's identifier may still take, told apart by the bits of its suffix still to read; and revision 244, after the review of revision 243, adds `codecs/video/h264/candidates.rs`, the candidates of the first picture's activation read where they lie, moved from `resolution.rs` and `details.rs`. Revision 274, plan Phase 4, task 10, adds the subtitle codecs' modules under `codecs/subtitle/` and the image headers' under `codecs/image/`, and moves the JPEG header's to `codecs/jpeg/`, which Motion JPEG and the attached pictures share. Revision 290, plan Phase 5, part 5a, adds the first container's modules, the EBML layer and the element schema of Matroska under `containers/matroska/`, after RFC 8794, RFC 9559 and its element schema, and `utilities/ebml/`, the variable-size integers that detection shares with them. |
| **Plan** | Section [5.5](../plans/plan-init-project.md#55-spec-traceability), spec traceability, and section [10](../plans/plan-init-project.md#10-documentation-plan) |
| **Checked by** | `node scripts/check.ts`, among the checks of the specification tables (`scripts/checks/specifications/spec-map/`) |

This map ties each module of the library that reads a file's structure to the specifications that it follows, and each specification back to those modules. A module's own documentation names the sections that it follows, and each field that it reads carries the specification's name for it (plan section 5.5); the map names the documents. The rules of detection carry their sources in the inventory's data structure too, where a rule without one does not compile (`crates/cc-media-probe/src/detect/inventory.rs`).

## Contents

1. [How the map is kept](#1-how-the-map-is-kept)
2. [Modules](#2-modules)
3. [Specifications](#3-specifications)
4. [Source exceptions approved at G1.5](#4-source-exceptions-approved-at-g15)

## 1. How the map is kept

- **Modules.** A module is named by its path below `crates/cc-media-probe/src/`. The map lists every module of the areas that plan section 5.5 names, `containers/`, `codecs/`, `tags/`, `text/`, `disc/`, `detect/` and `registry/`, and of `utilities/`, whose format-specific helpers it requires: every Rust file there but the module roots, which only declare (R30), and the tests. A helper of `utilities/` that no format's specification shapes is listed too, with "None" and what it is, so that every helper is placed on one side or the other.
- **Specifications.** A specification is named as the coverage table names it (`docs/specs/coverage.tsv`): the identifier of a row of `docs/specs/manifest.tsv`, `rfc` and the number of a row of `docs/specs/rfc/manifest.tsv`, or the file name of a description of a paid standard in `docs/specs/iso-iec/`, which G1.6 approved in its place.
- **None.** A module that follows no specification, such as detection's store of the bytes read or the header assembler of plan section 7.4, says "None" and what it is.
- **Cells.** Each module, specification and source is named by a code span. A cell that lists several separates them with a comma and a space, and the cell of a module that follows none is "None", alone or with a colon and what the module is. Only a module follows none: every row of section 3 lists at least one module, since a row that lists none pairs with nothing and the comparison of the two sections would pass over it, as the second review of G3.6's items found of a row whose cell was "None". The check names a cell that holds anything else, such as a source's name without its code span, which it passed over before the review of G3.6's items, and a row of section 3 that lists no module.
- **Source exceptions.** Section 4 lists the descriptions that G1.5 approved for formats without a normative specification, with the decision of the gate on 2026-11-21 (development log).

The check of `node scripts/check.ts` fails where a cell does not read so, or where the map and the repository part. A missing manifest of the documents, which the check of the documents names, leaves section 4 uncompared:

```mermaid
flowchart TD
  M["spec-map.md"] --> L{"Every cell a code span, a list of them,<br/>or None in section 2, and every row<br/>of section 3 a module?"}
  L -->|no| E["Finding: a cell that does not read so,<br/>or a specification without a module"]
  L -->|yes| A{"Every module of the areas<br/>has a row, and every row<br/>a module?"}
  A -->|no| F["Finding: a module missing,<br/>or a row without a module"]
  A -->|yes| B{"Every specification<br/>named is a document<br/>of the manifests?"}
  B -->|no| G["Finding: an unknown source"]
  B -->|yes| C{"Section 3 is the inverse<br/>of section 2?"}
  C -->|no| H["Finding: a pair that<br/>one section lacks"]
  C -->|yes| D{"Section 4 lists exactly<br/>the rows that G1.5 approved?"}
  D -->|no| I["Finding: an exception<br/>missing or not approved there"]
  D -->|yes| P["The map passes"]
```

## 2. Modules

### 2.1 `detect/`

| Module | Specifications |
|---|---|
| `detect/bits.rs` | None: a reader of bits of which the bytes held may hold a part |
| `detect/checks/avi.rs` | `microsoft-avi-riff-reference`, `microsoft-riff-mci-1-0` |
| `detect/checks/ebml.rs` | `rfc8794`, `rfc9559`, `webm-container-guidelines` |
| `detect/checks/iso.rs` | `iso-iec-14496-12.md` |
| `detect/checks/kind.rs` | None: which validation check each probed format has |
| `detect/checks/state.rs` | None: a candidate's state and where a check stopped |
| `detect/classify.rs` | None: detection's outcome from the rules' judgments |
| `detect/constants/audio.rs` | `dolby-truehd-bitstream`, `etsi-ts-102114`, `etsi-ts-102114-v1-2-1`, `etsi-ts-102366`, `iso-iec-13818-7.md` |
| `detect/constants/checks.rs` | `iso-iec-14496-12.md`, `microsoft-avi-riff-reference`, `microsoft-riff-mci-1-0`, `rfc8794`, `rfc9559` |
| `detect/constants/common.rs` | None: the constants of detection's own machinery |
| `detect/constants/containers.rs` | `3gpp-ts-26244`, `3gpp2-c-s0050-b`, `adobe-flv-f4v-10-1`, `apple-caf-specification`, `apple-quicktime-file-format`, `dvdinfo-ifo`, `dvdinfo-ifo-vts`, `ebu-tech-3306-v1-1`, `etsi-en-300421`, `iec-61834-2.md`, `iso-iec-11172-1.md`, `iso-iec-14496-12-2015`, `iso-iec-14496-12.md`, `itu-r-bs-2088-2`, `itu-t-h-222-0`, `microsoft-asf-specification`, `microsoft-avi-riff-reference`, `microsoft-riff-mci-1-0`, `multimedia-wiki-ivf`, `multimedia-wiki-realmedia`, `multimedia-wiki-wave64`, `realnetworks-rmff`, `rfc3533`, `rfc4867`, `rfc8794`, `rfc9559`, `rfc9639`, `tausoft-tta`, `wavpack-5-file-format`, `webm-container-guidelines` |
| `detect/constants/segments.rs` | `jpo-jp-5339002`, `thescorpius-pgs` |
| `detect/constants/text.rs` | `ietf-draft-cellar-codec`, `kotus-ssa-v4-plus`, `loc-subrip`, `multimedia-wiki-microdvd`, `titlevision-usf`, `unicode-core-chapter-3`, `w3c-xml-1-0` |
| `detect/constants/video.rs` | `aom-av1-specification`, `iso-iec-11172-2.md`, `itu-t-h-262`, `itu-t-h-264`, `itu-t-h-265`, `itu-t-h-266`, `smpte-st-2042-1`, `smpte-st-421` |
| `detect/constants/xml.rs` | `w3c-xml-1-0` |
| `detect/ebml_string.rs` | `rfc8794` |
| `detect/entry.rs` | None: the shape of an entry of the inventory, with its sources |
| `detect/evaluation.rs` | None: what a rule concluded |
| `detect/fields.rs` | None: a header's fields read over the bytes held |
| `detect/held.rs` | None: the bytes that detection holds |
| `detect/id3v2.rs` | `id3-v2-4-structure` |
| `detect/inventory.rs` | `3gpp-ts-26244`, `3gpp2-c-s0050-b`, `adobe-flv-f4v-10-1`, `aom-av1-specification`, `apple-caf-specification`, `apple-quicktime-file-format`, `bda-bd-j-baseline-application`, `dolby-truehd-bitstream`, `dvdinfo-ifo`, `dvdinfo-ifo-vts`, `ebu-tech-3306-v1-1`, `etsi-en-300421`, `etsi-ts-102114`, `etsi-ts-102114-v1-2-1`, `etsi-ts-102366`, `iec-61834-2.md`, `ietf-draft-cellar-codec`, `iso-iec-11172-1.md`, `iso-iec-11172-2.md`, `iso-iec-11172-3.md`, `iso-iec-13818-3.md`, `iso-iec-13818-7.md`, `iso-iec-14496-12-2015`, `iso-iec-14496-12.md`, `itu-r-bs-2088-2`, `itu-t-h-222-0`, `itu-t-h-262`, `itu-t-h-264`, `itu-t-h-265`, `itu-t-h-266`, `jpo-jp-5339002`, `kotus-ssa-v4-plus`, `loc-aac-adif`, `loc-subrip`, `microsoft-asf-specification`, `microsoft-avi-riff-reference`, `microsoft-riff-mci-1-0`, `mp4ra-brands`, `multimedia-wiki-adts`, `multimedia-wiki-ivf`, `multimedia-wiki-microdvd`, `multimedia-wiki-realmedia`, `multimedia-wiki-wave64`, `realnetworks-rmff`, `rfc3533`, `rfc4867`, `rfc8794`, `rfc9559`, `rfc9639`, `smpte-st-2042-1`, `smpte-st-314`, `smpte-st-421`, `tausoft-tta`, `thescorpius-pgs`, `titlevision-usf`, `uspto-us-7039850`, `uspto-us-8086331`, `w3c-mse-byte-stream-format-isobmff`, `w3c-webvtt`, `w3c-xml-1-0`, `wavpack-5-file-format`, `webm-container-guidelines` |
| `detect/judgment.rs` | None: the judgment of each rule over the bytes held |
| `detect/level.rs` | None: the four levels of confidence |
| `detect/outcome.rs` | None: what detection gives its callers |
| `detect/procedure.rs` | None: the ordered procedure of a probe's candidates |
| `detect/progress.rs` | None: what the rules keep between passes |
| `detect/reading.rs` | None: detection's reads over the internal source |
| `detect/refusals.rs` | None: the reads that a limit refused |
| `detect/rules/ac3.rs` | `etsi-ts-102366`, `ietf-draft-cellar-codec` |
| `detect/rules/annex_b.rs` | `itu-t-h-264`, `itu-t-h-265`, `itu-t-h-266` |
| `detect/rules/audio_frames.rs` | `iso-iec-11172-3.md`, `iso-iec-13818-3.md`, `iso-iec-13818-7.md` |
| `detect/rules/dts.rs` | `etsi-ts-102114`, `etsi-ts-102114-v1-2-1` |
| `detect/rules/ebml.rs` | `rfc8794`, `rfc9559`, `webm-container-guidelines` |
| `detect/rules/iso.rs` | `3gpp-ts-26244`, `3gpp2-c-s0050-b`, `apple-quicktime-file-format`, `iso-iec-14496-12-2015`, `iso-iec-14496-12.md` |
| `detect/rules/magic.rs` | `adobe-flv-f4v-10-1`, `apple-caf-specification`, `dvdinfo-ifo`, `dvdinfo-ifo-vts`, `microsoft-asf-specification`, `multimedia-wiki-ivf`, `multimedia-wiki-realmedia`, `realnetworks-rmff`, `rfc3533`, `rfc4867`, `rfc9639`, `tausoft-tta`, `wavpack-5-file-format` |
| `detect/rules/obu.rs` | `aom-av1-specification` |
| `detect/rules/riff.rs` | `ebu-tech-3306-v1-1`, `itu-r-bs-2088-2`, `microsoft-avi-riff-reference`, `microsoft-riff-mci-1-0`, `multimedia-wiki-wave64` |
| `detect/rules/segments.rs` | `jpo-jp-5339002`, `thescorpius-pgs` |
| `detect/rules/streams.rs` | `bda-bd-j-baseline-application`, `etsi-en-300421`, `iec-61834-2.md`, `iso-iec-11172-1.md`, `itu-t-h-222-0` |
| `detect/rules/text/characters.rs` | `unicode-core-chapter-3`, `w3c-xml-1-0` |
| `detect/rules/text/completions.rs` | `w3c-xml-1-0` |
| `detect/rules/text/cues.rs` | `loc-subrip`, `multimedia-wiki-microdvd` |
| `detect/rules/text/first_line.rs` | `ietf-draft-cellar-codec`, `kotus-ssa-v4-plus`, `w3c-webvtt` |
| `detect/rules/text/fit.rs` | None: how characters fit a template, which the rules that use it name |
| `detect/rules/text/microdvd.rs` | `multimedia-wiki-microdvd` |
| `detect/rules/text/scans.rs` | None: the text rules' scans that keep their place |
| `detect/rules/text/subrip.rs` | `loc-subrip` |
| `detect/rules/text/unicode.rs` | `unicode-core-chapter-3`, `w3c-xml-1-0` |
| `detect/rules/truehd.rs` | `dolby-truehd-bitstream`, `etsi-ts-102366`, `ietf-draft-cellar-codec`, `uspto-us-8086331` |
| `detect/rules/video.rs` | `iso-iec-11172-2.md`, `itu-t-h-262`, `smpte-st-2042-1`, `smpte-st-421` |
| `detect/rules/xml/characters.rs` | `w3c-xml-1-0` |
| `detect/rules/xml/encoding.rs` | `w3c-xml-1-0` |
| `detect/rules/xml/markup.rs` | `w3c-xml-1-0` |
| `detect/rules/xml/prolog.rs` | `w3c-xml-1-0` |
| `detect/rules/xml/tokens.rs` | `w3c-xml-1-0` |
| `detect/rules/xml/usf.rs` | `titlevision-usf`, `w3c-xml-1-0` |
| `detect/run.rs` | None: a run of consecutive units of a weak signature |
| `detect/slots.rs` | None: a slot of the lists that detection keeps without a buffer |
| `detect/view.rs` | None: the bytes that a rule reads |

### 2.2 `codecs/`

| Module | Specifications |
|---|---|
| `codecs/assemble/assembler.rs` | None: the header assembler of one stream (plan section 7.4) |
| `codecs/assemble/constants.rs` | None: the assembler's own sizes (plan section 7.4) |
| `codecs/assemble/contract.rs` | None: the codec header parsing contract (plan section 7.4, D17) |
| `codecs/assemble/ending.rs` | None: how a stream's search for its header ended (plan section 7.4) |
| `codecs/assemble/pending.rs` | None: what decides a header parser's next call (plan section 7.4) |
| `codecs/assemble/stopping.rs` | None: how the header assembler ends a stream's search, after the parser's last call at a limit or another end (plan section 7.4) |
| `codecs/assemble/storage.rs` | None: the storage that a stream's continuation values keep outside themselves, once for the stream (plan section 7.4) |
| `codecs/audio/aac/adts.rs` | `iso-iec-13818-7.md`, `multimedia-wiki-adts`, `uspto-us-7039850` |
| `codecs/audio/aac/configuration.rs` | `iso-iec-14496-3.md`, `iteh-iso-iec-14496-3-amd-1-corrigendum-1`, `iteh-iso-iec-14496-3-amd-1-preview` |
| `codecs/audio/aac/constants.rs` | `etsi-ts-102005`, `iso-iec-13818-7.md`, `iso-iec-14496-3.md`, `iteh-iso-iec-14496-3-amd-1-corrigendum-1`, `iteh-iso-iec-14496-3-amd-1-preview`, `multimedia-wiki-mpeg-4-audio`, `rfc6416` |
| `codecs/audio/aac/details.rs` | None: building typed details from completed fields |
| `codecs/audio/aac/map.rs` | `etsi-ts-102005`, `iso-iec-13818-7.md`, `iso-iec-14496-3.md`, `multimedia-wiki-mpeg-4-audio`, `rfc6416` |
| `codecs/audio/aac/parser.rs` | `iso-iec-13818-7.md`, `iso-iec-14496-3.md` |
| `codecs/audio/ac3/boxes.rs` | `etsi-ts-102366`, `ietf-draft-cellar-codec` |
| `codecs/audio/ac3/constants.rs` | `dolby-truehd-bitstream`, `etsi-ts-102366` |
| `codecs/audio/ac3/details.rs` | None: building typed details from completed fields |
| `codecs/audio/ac3/enhanced.rs` | `etsi-ts-102366` |
| `codecs/audio/ac3/layout.rs` | `etsi-ts-102366` |
| `codecs/audio/ac3/map.rs` | `etsi-ts-102366`, `ietf-draft-cellar-codec` |
| `codecs/audio/ac3/parser.rs` | `etsi-ts-102366` |
| `codecs/audio/ac3/syntax.rs` | `etsi-ts-102366` |
| `codecs/audio/ac4/constants.rs` | `etsi-ts-103190-1`, `etsi-ts-103190-2` |
| `codecs/audio/ac4/details.rs` | None: building typed details by reading again the bytes that the parser read |
| `codecs/audio/ac4/group.rs` | `etsi-ts-103190-1`, `etsi-ts-103190-2` |
| `codecs/audio/ac4/map.rs` | `etsi-ts-103190-1`, `etsi-ts-103190-2` |
| `codecs/audio/ac4/most.rs` | `etsi-ts-103190-1`, `etsi-ts-103190-2` |
| `codecs/audio/ac4/parser.rs` | `etsi-ts-103190-1`, `etsi-ts-103190-2` |
| `codecs/audio/ac4/presentation.rs` | `etsi-ts-103190-1`, `etsi-ts-103190-2` |
| `codecs/audio/ac4/reach.rs` | `etsi-ts-103190-1`, `etsi-ts-103190-2` |
| `codecs/audio/ac4/sink.rs` | `etsi-ts-103190-1`, `etsi-ts-103190-2` |
| `codecs/audio/ac4/string.rs` | `etsi-ts-103190-2`, `rfc6381` |
| `codecs/audio/ac4/summary.rs` | `etsi-ts-103190-1`, `etsi-ts-103190-2` |
| `codecs/audio/ac4/syntax.rs` | `etsi-ts-103190-1`, `etsi-ts-103190-2` |
| `codecs/audio/alac/constants.rs` | `apple-alac-magic-cookie`, `apple-caf-specification` |
| `codecs/audio/alac/details.rs` | None: building typed details from completed fields |
| `codecs/audio/alac/map.rs` | `apple-alac-magic-cookie`, `apple-caf-specification` |
| `codecs/audio/alac/parser.rs` | `apple-alac-magic-cookie` |
| `codecs/audio/constants.rs` | `apple-alac-magic-cookie`, `rfc7845`, `xiph-vorbis-specification` |
| `codecs/audio/dts/asset.rs` | `etsi-ts-102114` |
| `codecs/audio/dts/boxes.rs` | `etsi-ts-102114`, `iso-iec-14496-12-2015`, `iso-iec-14496-12.md` |
| `codecs/audio/dts/constants.rs` | `etsi-ts-102114`, `iso-iec-14496-12-2015`, `iso-iec-14496-12.md` |
| `codecs/audio/dts/core.rs` | `etsi-ts-102114` |
| `codecs/audio/dts/details.rs` | None: building typed details from completed fields |
| `codecs/audio/dts/extent.rs` | `etsi-ts-102114` |
| `codecs/audio/dts/layout.rs` | `etsi-ts-102114` |
| `codecs/audio/dts/map.rs` | `etsi-ts-102114` |
| `codecs/audio/dts/parser.rs` | `etsi-ts-102114`, `ietf-draft-cellar-codec` |
| `codecs/audio/dts/profile.rs` | `etsi-ts-102114` |
| `codecs/audio/dts/substream.rs` | `etsi-ts-102114` |
| `codecs/audio/dts/walk.rs` | `etsi-ts-102114` |
| `codecs/audio/due.rs` | `etsi-ts-102114`, `etsi-ts-103190-1`, `etsi-ts-103190-2` |
| `codecs/audio/flac/comment.rs` | `rfc9639` |
| `codecs/audio/flac/constants.rs` | `rfc9639`, `xiph-flac-in-isobmff` |
| `codecs/audio/flac/details.rs` | None: the typed details of a FLAC header, from what its parser read |
| `codecs/audio/flac/finding.rs` | `rfc9639`, `xiph-flac-in-isobmff` |
| `codecs/audio/flac/map.rs` | `rfc9639`, `xiph-flac-in-isobmff` |
| `codecs/audio/flac/parser.rs` | `rfc9639`, `xiph-flac-in-isobmff` |
| `codecs/audio/flac/stream_information.rs` | `rfc9639` |
| `codecs/audio/flac/types.rs` | `rfc9639`, `xiph-flac-in-isobmff` |
| `codecs/audio/immersive.rs` | `dolby-truehd-bitstream`, `etsi-ts-103190-2` |
| `codecs/audio/layout.rs` | `dolby-truehd-bitstream`, `etsi-ts-102366`, `rfc7845`, `xiph-vorbis-specification` |
| `codecs/audio/mpeg_audio/constants.rs` | `iso-iec-11172-3.md`, `iso-iec-13818-3.md`, `mp4ra-oti`, `rfc6381` |
| `codecs/audio/mpeg_audio/details.rs` | None: building typed details from completed fields |
| `codecs/audio/mpeg_audio/map.rs` | `iso-iec-11172-3.md`, `iso-iec-13818-3.md` |
| `codecs/audio/mpeg_audio/parser.rs` | `iso-iec-11172-3.md`, `iso-iec-13818-3.md` |
| `codecs/audio/mpeg_audio/string.rs` | `iso-iec-14496-3.md`, `mp4ra-oti`, `rfc6381` |
| `codecs/audio/opus/constants.rs` | `rfc7845`, `rfc8486`, `xiph-opus-in-isobmff` |
| `codecs/audio/opus/details.rs` | None: building typed details from completed fields |
| `codecs/audio/opus/map.rs` | `rfc7845`, `rfc8486`, `xiph-opus-in-isobmff` |
| `codecs/audio/opus/parser.rs` | `rfc7845`, `rfc8486`, `xiph-opus-in-isobmff` |
| `codecs/audio/pcm/constants.rs` | `apple-quicktime-file-format`, `iso-iec-23003-5.md`, `microsoft-audio-subtype-guids`, `microsoft-riff-mci-1-0`, `microsoft-waveformatex`, `microsoft-waveformatextensible`, `rfc2361` |
| `codecs/audio/pcm/details.rs` | None: building typed details from completed fields |
| `codecs/audio/pcm/map.rs` | `apple-quicktime-file-format`, `iso-iec-23003-5.md`, `microsoft-audio-subtype-guids`, `microsoft-riff-mci-1-0`, `microsoft-waveformatex`, `microsoft-waveformatextensible`, `rfc2361` |
| `codecs/audio/pcm/parser.rs` | `iso-iec-23003-5.md` |
| `codecs/audio/pcm/quicktime.rs` | `apple-quicktime-file-format` |
| `codecs/audio/pcm/wave.rs` | `microsoft-waveformatex`, `microsoft-waveformatextensible` |
| `codecs/audio/truehd/constants.rs` | `dolby-truehd-bitstream`, `dolby-truehd-isobmff` |
| `codecs/audio/truehd/details.rs` | None: building typed details from completed fields |
| `codecs/audio/truehd/immersive.rs` | `dolby-truehd-bitstream` |
| `codecs/audio/truehd/layout.rs` | `dolby-truehd-bitstream`, `dolby-truehd-isobmff` |
| `codecs/audio/truehd/map.rs` | `dolby-truehd-bitstream`, `dolby-truehd-isobmff` |
| `codecs/audio/truehd/parser.rs` | `dolby-truehd-bitstream`, `dolby-truehd-isobmff`, `ietf-draft-cellar-codec` |
| `codecs/audio/truehd/syntax.rs` | `dolby-truehd-bitstream`, `dolby-truehd-isobmff`, `ietf-draft-cellar-codec` |
| `codecs/audio/vorbis/constants.rs` | `xiph-vorbis-specification` |
| `codecs/audio/vorbis/details.rs` | None: building typed details from completed fields |
| `codecs/audio/vorbis/map.rs` | `xiph-vorbis-specification` |
| `codecs/audio/vorbis/parser.rs` | `xiph-vorbis-specification` |
| `codecs/image/attachment.rs` | None: what an attached picture's image header gives its attachment (api.md section 4.3) |
| `codecs/image/constants.rs` | `iana-media-types`, `itu-t-t-81`, `microsoft-bitmapfileheader`, `microsoft-bitmapinfoheader`, `rfc2083`, `rfc7903`, `rfc9649`, `w3c-gif89a`, `w3c-png-3` |
| `codecs/image/formats.rs` | `microsoft-bitmapfileheader`, `microsoft-bitmapinfoheader`, `rfc2083`, `rfc9649`, `w3c-gif89a` |
| `codecs/image/parser.rs` | `itu-t-t-81` |
| `codecs/jpeg/constants.rs` | `itu-t-t-81`, `itu-t-t-871`, `opendml-avi-1-02` |
| `codecs/jpeg/header.rs` | `ietf-draft-cellar-codec`, `itu-t-t-81` |
| `codecs/jpeg/reader.rs` | `itu-t-t-81`, `itu-t-t-871`, `opendml-avi-1-02` |
| `codecs/mapping/audio_header.rs` | None: the normalized audio fields that a codec header states |
| `codecs/mapping/constants.rs` | None: the codes of the findings that every codec shares |
| `codecs/mapping/declared.rs` | None: which normalized video fields a configuration declares |
| `codecs/mapping/finding.rs` | None: what a codec header's mapping reports |
| `codecs/mapping/subtitle_header.rs` | None: the normalized subtitle fields that a codec header states |
| `codecs/mapping/video_header.rs` | None: the normalized video fields that a codec header states |
| `codecs/reading/bits.rs` | None: incremental reads of bit fields within one bounded record |
| `codecs/reading/fields.rs` | None: the adapter of one bounded record to the parser contract (plan section 7.4) |
| `codecs/reading/lists.rs` | None: the lists of records that a header's details take, each charged to retained data |
| `codecs/reading/record.rs` | None: one bounded record that a parser reads, and the stops of a read (plan section 7.4) |
| `codecs/reading/span.rs` | None: the places of a record's bytes that a parser keeps |
| `codecs/reading/writer.rs` | None: the bits, written most significant first, from which the tests of the readers build their structures |
| `codecs/subtitle/constants.rs` | `w3c-webvtt` |
| `codecs/subtitle/dvb_subtitle/constants.rs` | `etsi-en-300743` |
| `codecs/subtitle/dvb_subtitle/map.rs` | `etsi-en-300743` |
| `codecs/subtitle/dvb_subtitle/parser.rs` | `etsi-en-300743`, `ietf-draft-cellar-codec` |
| `codecs/subtitle/lines.rs` | `w3c-webvtt` |
| `codecs/subtitle/pgs/constants.rs` | `thescorpius-pgs` |
| `codecs/subtitle/pgs/map.rs` | `thescorpius-pgs` |
| `codecs/subtitle/pgs/parser.rs` | `ietf-draft-cellar-codec`, `thescorpius-pgs` |
| `codecs/subtitle/segments.rs` | None: the walk over the segments of a bitmap subtitle stream, whose syntax each codec gives |
| `codecs/subtitle/three_gpp_timed_text/constants.rs` | `3gpp-ts-26245`, `iso-iec-14496-12.md` |
| `codecs/subtitle/three_gpp_timed_text/map.rs` | `3gpp-ts-26245` |
| `codecs/subtitle/three_gpp_timed_text/parser.rs` | `3gpp-ts-26245`, `iso-iec-14496-12.md` |
| `codecs/subtitle/vobsub/constants.rs` | `ietf-draft-cellar-codec` |
| `codecs/subtitle/vobsub/index.rs` | `ietf-draft-cellar-codec` |
| `codecs/subtitle/vobsub/map.rs` | `ietf-draft-cellar-codec` |
| `codecs/subtitle/vobsub/parser.rs` | `ietf-draft-cellar-codec` |
| `codecs/subtitle/webvtt/blocks.rs` | `w3c-webvtt` |
| `codecs/subtitle/webvtt/constants.rs` | `w3c-webvtt` |
| `codecs/subtitle/webvtt/map.rs` | `w3c-webvtt` |
| `codecs/subtitle/webvtt/parser.rs` | `ietf-draft-cellar-codec`, `iso-iec-14496-30.md`, `w3c-webvtt` |
| `codecs/subtitle/webvtt/region.rs` | `w3c-webvtt` |
| `codecs/video/av1/configuration.rs` | `aom-av1-isobmff` |
| `codecs/video/av1/constants.rs` | `aom-av1-isobmff`, `aom-av1-specification` |
| `codecs/video/av1/details.rs` | `aom-av1-specification` |
| `codecs/video/av1/map.rs` | `aom-av1-isobmff`, `aom-av1-specification` |
| `codecs/video/av1/parser.rs` | `aom-av1-isobmff`, `aom-av1-specification`, `ietf-draft-cellar-codec` |
| `codecs/video/av1/sequence.rs` | `aom-av1-specification` |
| `codecs/video/av1/stated.rs` | `aom-av1-isobmff`, `aom-av1-specification` |
| `codecs/video/av1/string.rs` | `aom-av1-isobmff`, `rfc6381` |
| `codecs/video/av1/unit.rs` | `aom-av1-specification` |
| `codecs/video/av1/walk.rs` | `aom-av1-isobmff`, `aom-av1-specification` |
| `codecs/video/color.rs` | `itu-t-h-273` |
| `codecs/video/constants.rs` | `itu-t-h-273` |
| `codecs/video/dv/constants.rs` | `iec-61834-2.md`, `rfc6469`, `smpte-st-314` |
| `codecs/video/dv/map.rs` | `iec-61834-2.md`, `smpte-st-314`, `uspto-us-5907444` |
| `codecs/video/dv/parser.rs` | `iec-61834-2.md`, `smpte-st-314` |
| `codecs/video/dv/reader.rs` | `iec-61834-2.md`, `rfc6469`, `smpte-st-314`, `uspto-us-5907444` |
| `codecs/video/ffv1/constants.rs` | `rfc9043` |
| `codecs/video/ffv1/details.rs` | `rfc9043` |
| `codecs/video/ffv1/map.rs` | `rfc9043` |
| `codecs/video/ffv1/parameters.rs` | `rfc9043` |
| `codecs/video/ffv1/parser.rs` | `ietf-draft-cellar-codec`, `rfc9043` |
| `codecs/video/ffv1/range.rs` | `rfc9043` |
| `codecs/video/h264/activation.rs` | `itu-t-h-264` |
| `codecs/video/h264/agreement.rs` | `itu-t-h-264` |
| `codecs/video/h264/candidates.rs` | `iso-iec-14496-15.md`, `itu-t-h-264` |
| `codecs/video/h264/constants/findings.rs` | `iso-iec-14496-15.md`, `itu-t-h-264` |
| `codecs/video/h264/constants/messages.rs` | `itu-t-h-264` |
| `codecs/video/h264/constants/units.rs` | `iso-iec-14496-15.md`, `itu-t-h-264`, `rfc6381` |
| `codecs/video/h264/contents.rs` | `itu-t-h-264` |
| `codecs/video/h264/declared.rs` | `iso-iec-14496-15.md`, `itu-t-h-264` |
| `codecs/video/h264/delays.rs` | `itu-t-h-264` |
| `codecs/video/h264/details.rs` | `iso-iec-14496-15.md`, `itu-t-h-264` |
| `codecs/video/h264/escaping.rs` | `itu-t-h-264` |
| `codecs/video/h264/extension.rs` | `ietf-draft-cellar-codec`, `iso-iec-14496-15.md`, `itu-t-h-264` |
| `codecs/video/h264/finding.rs` | `itu-t-h-264` |
| `codecs/video/h264/links.rs` | `itu-t-h-264` |
| `codecs/video/h264/map.rs` | `iso-iec-14496-15.md`, `itu-t-h-264` |
| `codecs/video/h264/message.rs` | `itu-t-h-264` |
| `codecs/video/h264/names.rs` | `itu-t-h-264` |
| `codecs/video/h264/normalized.rs` | `itu-t-h-264`, `itu-t-h-273` |
| `codecs/video/h264/parser.rs` | `adobe-flv-f4v-10-1`, `ietf-draft-cellar-codec`, `iso-iec-14496-15.md`, `itu-t-h-264`, `w3c-mse-byte-stream-format-isobmff` |
| `codecs/video/h264/picture.rs` | `itu-t-h-264` |
| `codecs/video/h264/prefixed.rs` | `iso-iec-14496-15.md`, `itu-t-h-264` |
| `codecs/video/h264/record.rs` | `ietf-draft-cellar-codec`, `iso-iec-14496-15.md`, `itu-t-h-264` |
| `codecs/video/h264/recovery.rs` | `itu-t-h-264` |
| `codecs/video/h264/resolution.rs` | `itu-t-h-264` |
| `codecs/video/h264/sequence.rs` | `itu-t-h-264` |
| `codecs/video/h264/slice.rs` | `itu-t-h-264` |
| `codecs/video/h264/source.rs` | `iso-iec-14496-15.md`, `itu-t-h-264` |
| `codecs/video/h264/storage.rs` | `itu-t-h-264` |
| `codecs/video/h264/stream.rs` | `itu-t-h-264` |
| `codecs/video/h264/string.rs` | `rfc6381` |
| `codecs/video/h264/suffixes.rs` | `itu-t-h-264` |
| `codecs/video/h264/unit.rs` | `itu-t-h-264` |
| `codecs/video/h264/usability.rs` | `itu-t-h-264` |
| `codecs/video/h264/warnings.rs` | `itu-t-h-264` |
| `codecs/video/h265/access_unit.rs` | `itu-t-h-265` |
| `codecs/video/h265/activation.rs` | `itu-t-h-265` |
| `codecs/video/h265/conformance.rs` | `itu-t-h-265` |
| `codecs/video/h265/constants/findings.rs` | `iso-iec-14496-15.md`, `itu-t-h-265` |
| `codecs/video/h265/constants/profiles.rs` | `itu-t-h-265` |
| `codecs/video/h265/constants/units.rs` | `iso-iec-14496-15.md`, `itu-t-h-265` |
| `codecs/video/h265/contents.rs` | `iso-iec-14496-15.md`, `itu-t-h-265` |
| `codecs/video/h265/declared.rs` | `iso-iec-14496-15.md`, `itu-t-h-265` |
| `codecs/video/h265/map.rs` | `iso-iec-14496-15.md`, `itu-t-h-265` |
| `codecs/video/h265/names.rs` | `itu-t-h-265` |
| `codecs/video/h265/normalized.rs` | `itu-t-h-265` |
| `codecs/video/h265/parser.rs` | `ietf-draft-cellar-codec`, `iso-iec-14496-15.md`, `itu-t-h-265`, `mp4ra-sample-entries` |
| `codecs/video/h265/picture.rs` | `itu-t-h-265` |
| `codecs/video/h265/profile.rs` | `itu-t-h-265` |
| `codecs/video/h265/record.rs` | `iso-iec-14496-15.md`, `itu-t-h-265` |
| `codecs/video/h265/runs.rs` | `itu-t-h-265` |
| `codecs/video/h265/sequence.rs` | `itu-t-h-265` |
| `codecs/video/h265/slice.rs` | `itu-t-h-265` |
| `codecs/video/h265/storage.rs` | `itu-t-h-265` |
| `codecs/video/h265/unit.rs` | `itu-t-h-265` |
| `codecs/video/h265/usability.rs` | `itu-t-h-265` |
| `codecs/video/h265/video.rs` | `itu-t-h-265` |
| `codecs/video/h265/walk.rs` | `iso-iec-14496-15.md`, `itu-t-h-265` |
| `codecs/video/h266/activation.rs` | `itu-t-h-266` |
| `codecs/video/h266/conformance.rs` | `itu-t-h-266` |
| `codecs/video/h266/constants/findings.rs` | `itu-t-h-266`, `itu-t-h-274` |
| `codecs/video/h266/constants/profiles.rs` | `itu-t-h-266` |
| `codecs/video/h266/constants/units.rs` | `itu-t-h-266` |
| `codecs/video/h266/contents.rs` | `itu-t-h-266` |
| `codecs/video/h266/map.rs` | `itu-t-h-266` |
| `codecs/video/h266/normalized.rs` | `itu-t-h-266`, `itu-t-h-274` |
| `codecs/video/h266/parser.rs` | `itu-t-h-266` |
| `codecs/video/h266/picture_header.rs` | `itu-t-h-266` |
| `codecs/video/h266/sequence.rs` | `itu-t-h-266` |
| `codecs/video/h266/sets.rs` | `itu-t-h-266` |
| `codecs/video/h266/timing.rs` | `itu-t-h-266` |
| `codecs/video/h266/tools.rs` | `itu-t-h-266` |
| `codecs/video/h266/unit.rs` | `itu-t-h-266` |
| `codecs/video/h266/usability.rs` | `itu-t-h-266`, `itu-t-h-274` |
| `codecs/video/h266/walk.rs` | `itu-t-h-266` |
| `codecs/video/motion_jpeg/constants.rs` | `itu-t-t-81`, `itu-t-t-871`, `opendml-avi-1-02` |
| `codecs/video/motion_jpeg/details.rs` | `itu-t-t-81` |
| `codecs/video/motion_jpeg/map.rs` | `itu-t-t-81`, `itu-t-t-871`, `opendml-avi-1-02` |
| `codecs/video/mpeg_video/constants.rs` | `iso-iec-11172-2.md`, `itu-t-h-262`, `nthu-cs6570-compression` |
| `codecs/video/mpeg_video/map.rs` | `iso-iec-11172-2.md`, `itu-t-h-262`, `itu-t-h-273` |
| `codecs/video/mpeg_video/parser.rs` | `ietf-draft-cellar-codec`, `itu-t-h-222-0`, `itu-t-h-262` |
| `codecs/video/mpeg_video/region.rs` | `iso-iec-11172-2.md`, `itu-t-h-262` |
| `codecs/video/mpeg_video/scan.rs` | `itu-t-h-262` |
| `codecs/video/mpeg_video/walk.rs` | `itu-t-h-262` |
| `codecs/video/parameter_sets/agreement.rs` | `itu-t-h-264`, `itu-t-h-265`, `itu-t-h-266` |
| `codecs/video/parameter_sets/combine.rs` | `iso-iec-14496-15.md`, `itu-t-h-264`, `itu-t-h-265` |
| `codecs/video/parameter_sets/constants.rs` | `iso-iec-14496-15.md`, `itu-t-h-264`, `itu-t-h-265`, `itu-t-h-266`, `itu-t-h-274` |
| `codecs/video/parameter_sets/data_walk.rs` | `itu-t-h-264`, `itu-t-h-265`, `itu-t-h-266` |
| `codecs/video/parameter_sets/finding.rs` | `itu-t-h-265`, `itu-t-h-266` |
| `codecs/video/parameter_sets/finding_set.rs` | None: the findings that a walk keeps of what it read and did not keep, one bit for each (plan section 7.4) |
| `codecs/video/parameter_sets/header.rs` | `iso-iec-14496-15.md` |
| `codecs/video/parameter_sets/identifiers.rs` | `itu-t-h-264`, `itu-t-h-265`, `itu-t-h-266` |
| `codecs/video/parameter_sets/kept.rs` | `itu-t-h-265`, `itu-t-h-266` |
| `codecs/video/parameter_sets/message.rs` | `itu-t-h-265`, `itu-t-h-266`, `itu-t-h-274` |
| `codecs/video/parameter_sets/normalized.rs` | `itu-t-h-264`, `itu-t-h-265`, `itu-t-h-266`, `itu-t-h-273`, `itu-t-h-274` |
| `codecs/video/parameter_sets/rbsp.rs` | `itu-t-h-264`, `itu-t-h-265`, `itu-t-h-266` |
| `codecs/video/parameter_sets/reading.rs` | `itu-t-h-264`, `itu-t-h-265`, `itu-t-h-266` |
| `codecs/video/parameter_sets/record.rs` | `iso-iec-14496-15.md` |
| `codecs/video/parameter_sets/room.rs` | None: the room that the working memory holds for a walk's parameter sets (plan section 7.5) |
| `codecs/video/parameter_sets/search.rs` | `itu-t-h-265`, `itu-t-h-266` |
| `codecs/video/parameter_sets/signal.rs` | `itu-t-h-264`, `itu-t-h-265` |
| `codecs/video/parameter_sets/source.rs` | `iso-iec-14496-15.md` |
| `codecs/video/prores/constants.rs` | `smpte-rdd-36` |
| `codecs/video/prores/map.rs` | `itu-t-h-273`, `smpte-rdd-36` |
| `codecs/video/prores/parser.rs` | `ietf-draft-cellar-codec`, `smpte-rdd-36` |
| `codecs/video/prores/reader.rs` | `smpte-rdd-36` |
| `codecs/video/vp8/constants.rs` | `rfc6386` |
| `codecs/video/vp8/frame.rs` | `rfc6386` |
| `codecs/video/vp8/map.rs` | `rfc6386` |
| `codecs/video/vp8/parser.rs` | `rfc6386` |
| `codecs/video/vp9/constants.rs` | `webm-vp9-bitstream-0-7` |
| `codecs/video/vp9/frame.rs` | `webm-vp9-bitstream-0-7` |
| `codecs/video/vp9/map.rs` | `webm-vp9-bitstream-0-7` |
| `codecs/video/vp9/parser.rs` | `webm-vp9-bitstream-0-7` |
| `codecs/video/vp_codec_configuration/constants.rs` | `rfc6386`, `webm-vp-codec-isobmff`, `webm-vp9-bitstream-0-7` |
| `codecs/video/vp_codec_configuration/map.rs` | `rfc6386`, `webm-vp-codec-isobmff` |
| `codecs/video/vp_codec_configuration/reader.rs` | `webm-vp-codec-isobmff` |
| `codecs/video/vp_codec_configuration/rules.rs` | `rfc6386`, `webm-vp-codec-isobmff`, `webm-vp9-bitstream-0-7` |
| `codecs/video/vp_codec_configuration/string.rs` | `rfc6381`, `webm-vp-codec-isobmff` |
| `codecs/video/vp_header.rs` | `webm-vp-codec-isobmff` |

### 2.3 `tags/`

| Module | Specifications |
|---|---|
| `tags/vorbis_comment/fields.rs` | `rfc9639`, `xiph-vorbis-comment` |

### 2.4 `registry/`

| Module | Specifications |
|---|---|
| `registry/code.rs` | `rfc8794` |
| `registry/constants.rs` | `rfc2361`, `rfc8794` |
| `registry/entry.rs` | None: the shape of an entry of the codec registry, with its source |
| `registry/iso_sample_entry.rs` | `iso-iec-14496-12-2015`, `iso-iec-14496-30.md`, `mp4ra-sample-entries` |
| `registry/lookup.rs` | None: what a stored code names, read through the tables of its namespace |
| `registry/matroska.rs` | `ietf-draft-cellar-codec`, `webm-container-guidelines` |
| `registry/mpeg4_object_type.rs` | `mp4ra-oti`, `rfc6381` |
| `registry/quicktime.rs` | `apple-quicktime-file-format`, `apple-tn2162`, `mp4ra-sample-entries-qt` |
| `registry/riff_video.rs` | `microsoft-10-bit-and-16-bit-yuv-video-formats`, `microsoft-dv-in-avi`, `microsoft-fourcc-codes`, `microsoft-riff-mci-1-0`, `microsoft-video-subtype-guids`, `rfc2361` |
| `registry/wave_format.rs` | `iana-wave-avi-codec-registry`, `itu-r-bs-2088-2`, `microsoft-audio-subtype-guids`, `microsoft-heaacwaveinfo`, `microsoft-waveformatextensible`, `multimedia-wiki-twocc`, `rfc2361` |
| `registry/wave_subformat.rs` | `microsoft-waveformatextensible`, `rfc2361` |

### 2.5 `utilities/`

| Module | Specifications |
|---|---|
| `utilities/bit_order.rs` | `rfc8794` |
| `utilities/constants.rs` | None: the constants of the utilities' own arithmetic |
| `utilities/crc32/checksum.rs` | `rfc2083`, `rfc3533` |
| `utilities/crc32/constants.rs` | `rfc2083`, `rfc3533`, `rfc8794`, `rfc9043` |
| `utilities/crc32/parameters.rs` | `rfc2083` |
| `utilities/decimal.rs` | None: decimal text held at exactly its length |
| `utilities/dts/constants.rs` | `etsi-ts-102114`, `etsi-ts-102114-v1-2-1` |
| `utilities/ebml/constants.rs` | `rfc8794`, `rfc9559` |
| `utilities/ebml/integer.rs` | `rfc8794` |
| `utilities/exact_float.rs` | None: integers within 2^53 as exact doubles |
| `utilities/exact_fraction/arithmetic.rs` | None: exact arithmetic of fractions |
| `utilities/exact_fraction/fraction.rs` | None: a fraction kept exact and reduced |
| `utilities/exact_fraction/text.rs` | None: a fraction's parts in decimal (`json-output.md` section 8) |
| `utilities/four_character_code.rs` | None: the four bytes that name a box or a chunk, whatever the format |
| `utilities/greatest_common_divisor.rs` | None: Euclid's algorithm |
| `utilities/hexadecimal.rs` | None: lowercase hexadecimal text (R24) |
| `utilities/id3v2_skip/constants.rs` | `id3-v2-2`, `id3-v2-3`, `id3-v2-4-structure` |
| `utilities/id3v2_skip/header.rs` | `id3-v2-2`, `id3-v2-3`, `id3-v2-4-structure` |
| `utilities/id3v2_skip/skip.rs` | `id3-v2-2`, `id3-v2-3`, `id3-v2-4-structure` |
| `utilities/inflate/constants.rs` | `rfc1950` |
| `utilities/inflate/inflater.rs` | `rfc1950`, `rfc1951` |
| `utilities/mpeg_audio/constants.rs` | `iso-iec-11172-3.md`, `iso-iec-13818-3.md`, `iso-iec-13818-7.md`, `multimedia-wiki-adts`, `uspto-us-7039850` |
| `utilities/ac3/constants.rs` | `etsi-ts-102366`, `ietf-draft-cellar-codec` |
| `utilities/ac3/frame.rs` | `etsi-ts-102366`, `ietf-draft-cellar-codec` |
| `utilities/av1/constants.rs` | `aom-av1-specification` |
| `utilities/av1/size.rs` | `aom-av1-specification` |
| `utilities/mpeg_audio/frame.rs` | `iso-iec-11172-3.md`, `iso-iec-13818-3.md`, `iso-iec-13818-7.md`, `multimedia-wiki-adts`, `uspto-us-7039850` |
| `utilities/natural/arithmetic.rs` | None: arithmetic of naturals of any width |
| `utilities/natural/constants.rs` | None: the constants of the naturals |
| `utilities/natural/decimal.rs` | None: a natural in decimal |
| `utilities/natural/digits.rs` | None: a natural read from decimal digits |
| `utilities/natural/number.rs` | None: a natural of any width |
| `utilities/natural/reduction.rs` | None: Stein's binary greatest common divisor |
| `utilities/readers/bits.rs` | `itu-t-h-264`, `itu-t-h-265` |
| `utilities/readers/bytes.rs` | None: a reader of whole bytes, whatever the format |
| `utilities/readers/constants.rs` | `iso-iec-14496-12.md`, `itu-t-h-264`, `itu-t-h-265` |
| `utilities/readers/error.rs` | None: why a reader gave no value |
| `utilities/readers/exp_golomb.rs` | `itu-t-h-264`, `itu-t-h-265` |
| `utilities/readers/fixed_point.rs` | `iso-iec-14496-12.md` |
| `utilities/readers/integers.rs` | None: fixed-width integers in either byte order |
| `utilities/text/byte_order_mark.rs` | `unicode-core-chapter-3`, `whatwg-encoding` |
| `utilities/text/constants/findings.rs` | None: the codes of the diagnostics of a text |
| `utilities/text/constants/marks.rs` | `rfc2781`, `rfc3629`, `unicode-core-chapter-3`, `whatwg-encoding` |
| `utilities/text/constants/units.rs` | `unicode-core-chapter-3`, `whatwg-encoding` |
| `utilities/text/decoder.rs` | `rfc2781`, `rfc3629`, `unicode-core-chapter-3`, `whatwg-encoding` |
| `utilities/text/decoding.rs` | None: the choice of a decoder, by plan D22 |
| `utilities/text/finding.rs` | None: what a format reports of a text that it guessed or could not decode |
| `utilities/text/tables.rs` | `whatwg-encoding` |
| `utilities/text/undeclared.rs` | None: the guess for a text that declares no encoding, by G3.4 |
| `utilities/truehd/check.rs` | `dolby-truehd-bitstream` |
| `utilities/truehd/constants.rs` | `dolby-truehd-bitstream` |
| `utilities/widths.rs` | None: conversions between `usize` and `u64` |

### 2.6 `containers/`

| Module | Specifications |
|---|---|
| `containers/matroska/constants.rs` | `rfc8794`, `rfc9559`, `webm-container-guidelines` |
| `containers/matroska/ebml/checksum.rs` | `rfc8794` |
| `containers/matroska/ebml/constants.rs` | `rfc8794` |
| `containers/matroska/ebml/document.rs` | `rfc8794`, `rfc9559` |
| `containers/matroska/ebml/element.rs` | `rfc8794`, `rfc9559` |
| `containers/matroska/ebml/header.rs` | `rfc8794`, `rfc9559` |
| `containers/matroska/ebml/navigator.rs` | `rfc8794` |
| `containers/matroska/ebml/open.rs` | `rfc8794` |
| `containers/matroska/ebml/value.rs` | `rfc8794` |
| `containers/matroska/information.rs` | `rfc8794`, `rfc9559` |
| `containers/matroska/mapping.rs` | `rfc9559`, `webm-container-guidelines` |
| `containers/matroska/notices.rs` | `rfc8794`, `rfc9559`, `webm-container-guidelines` |
| `containers/matroska/numbers.rs` | `rfc9559` |
| `containers/matroska/probe.rs` | `rfc9559` |
| `containers/matroska/reading.rs` | `rfc8794` |
| `containers/matroska/schema/constants.rs` | `rfc8794`, `rfc9559` |
| `containers/matroska/schema/definition.rs` | `rfc8794` |
| `containers/matroska/schema/lookup.rs` | None: the search of the schema by an Element ID |
| `containers/matroska/schema/occurrence.rs` | `rfc8794` |
| `containers/matroska/schema/tables/attachments.rs` | `matroska-elements`, `rfc9559` |
| `containers/matroska/schema/tables/chapters.rs` | `matroska-elements`, `rfc9559` |
| `containers/matroska/schema/tables/cluster.rs` | `matroska-elements`, `rfc9559` |
| `containers/matroska/schema/tables/constants.rs` | None: the groups of the schema |
| `containers/matroska/schema/tables/cues.rs` | `matroska-elements`, `rfc9559` |
| `containers/matroska/schema/tables/document_header.rs` | `rfc8794`, `rfc9559` |
| `containers/matroska/schema/tables/information.rs` | `matroska-elements`, `rfc9559` |
| `containers/matroska/schema/tables/segment.rs` | `matroska-elements`, `rfc9559` |
| `containers/matroska/schema/tables/tags.rs` | `matroska-elements`, `rfc9559` |
| `containers/matroska/schema/tables/track_parts.rs` | `matroska-elements`, `rfc9559` |
| `containers/matroska/schema/tables/tracks.rs` | `matroska-elements`, `rfc9559` |
| `containers/matroska/schema/tables/video.rs` | `matroska-elements`, `rfc9559` |
| `containers/matroska/schema/versions.rs` | `rfc8794`, `rfc9559` |
| `containers/matroska/seek.rs` | `rfc9559` |
| `containers/matroska/staging.rs` | `rfc8794`, `rfc9559` |
| `containers/matroska/timing.rs` | `rfc9559` |
| `containers/matroska/version_notes.rs` | `rfc8794`, `rfc9559` |
| `containers/matroska/walk.rs` | `rfc8794`, `rfc9559`, `webm-container-guidelines` |

## 3. Specifications

Each specification that a module follows, with those modules, the inverse of section 2.

| Specification | Modules |
|---|---|
| `3gpp-ts-26244` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/iso.rs` |
| `3gpp-ts-26245` | `codecs/subtitle/three_gpp_timed_text/constants.rs`, `codecs/subtitle/three_gpp_timed_text/map.rs`, `codecs/subtitle/three_gpp_timed_text/parser.rs` |
| `3gpp2-c-s0050-b` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/iso.rs` |
| `adobe-flv-f4v-10-1` | `codecs/video/h264/parser.rs`, `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/magic.rs` |
| `aom-av1-isobmff` | `codecs/video/av1/configuration.rs`, `codecs/video/av1/constants.rs`, `codecs/video/av1/map.rs`, `codecs/video/av1/parser.rs`, `codecs/video/av1/stated.rs`, `codecs/video/av1/string.rs`, `codecs/video/av1/walk.rs` |
| `aom-av1-specification` | `codecs/video/av1/constants.rs`, `codecs/video/av1/details.rs`, `codecs/video/av1/map.rs`, `codecs/video/av1/parser.rs`, `codecs/video/av1/sequence.rs`, `codecs/video/av1/stated.rs`, `codecs/video/av1/unit.rs`, `codecs/video/av1/walk.rs`, `detect/constants/video.rs`, `detect/inventory.rs`, `detect/rules/obu.rs`, `utilities/av1/constants.rs`, `utilities/av1/size.rs` |
| `apple-alac-magic-cookie` | `codecs/audio/alac/constants.rs`, `codecs/audio/alac/map.rs`, `codecs/audio/alac/parser.rs`, `codecs/audio/constants.rs` |
| `apple-caf-specification` | `codecs/audio/alac/constants.rs`, `codecs/audio/alac/map.rs`, `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/magic.rs` |
| `apple-quicktime-file-format` | `codecs/audio/pcm/constants.rs`, `codecs/audio/pcm/map.rs`, `codecs/audio/pcm/quicktime.rs`, `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/iso.rs`, `registry/quicktime.rs` |
| `apple-tn2162` | `registry/quicktime.rs` |
| `bda-bd-j-baseline-application` | `detect/inventory.rs`, `detect/rules/streams.rs` |
| `dolby-truehd-bitstream` | `codecs/audio/ac3/constants.rs`, `codecs/audio/immersive.rs`, `codecs/audio/layout.rs`, `codecs/audio/truehd/constants.rs`, `codecs/audio/truehd/immersive.rs`, `codecs/audio/truehd/layout.rs`, `codecs/audio/truehd/map.rs`, `codecs/audio/truehd/parser.rs`, `codecs/audio/truehd/syntax.rs`, `detect/constants/audio.rs`, `detect/inventory.rs`, `detect/rules/truehd.rs`, `utilities/truehd/check.rs`, `utilities/truehd/constants.rs` |
| `dolby-truehd-isobmff` | `codecs/audio/truehd/constants.rs`, `codecs/audio/truehd/layout.rs`, `codecs/audio/truehd/map.rs`, `codecs/audio/truehd/parser.rs`, `codecs/audio/truehd/syntax.rs` |
| `dvdinfo-ifo` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/magic.rs` |
| `dvdinfo-ifo-vts` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/magic.rs` |
| `ebu-tech-3306-v1-1` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/riff.rs` |
| `etsi-en-300421` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/streams.rs` |
| `etsi-en-300743` | `codecs/subtitle/dvb_subtitle/constants.rs`, `codecs/subtitle/dvb_subtitle/map.rs`, `codecs/subtitle/dvb_subtitle/parser.rs` |
| `etsi-ts-102005` | `codecs/audio/aac/constants.rs`, `codecs/audio/aac/map.rs` |
| `etsi-ts-102114` | `codecs/audio/dts/asset.rs`, `codecs/audio/dts/boxes.rs`, `codecs/audio/dts/constants.rs`, `codecs/audio/dts/core.rs`, `codecs/audio/dts/extent.rs`, `codecs/audio/dts/layout.rs`, `codecs/audio/dts/map.rs`, `codecs/audio/dts/parser.rs`, `codecs/audio/dts/profile.rs`, `codecs/audio/dts/substream.rs`, `codecs/audio/dts/walk.rs`, `codecs/audio/due.rs`, `detect/constants/audio.rs`, `detect/inventory.rs`, `detect/rules/dts.rs`, `utilities/dts/constants.rs` |
| `etsi-ts-102114-v1-2-1` | `detect/constants/audio.rs`, `detect/inventory.rs`, `detect/rules/dts.rs`, `utilities/dts/constants.rs` |
| `etsi-ts-102366` | `codecs/audio/ac3/boxes.rs`, `codecs/audio/ac3/constants.rs`, `codecs/audio/ac3/enhanced.rs`, `codecs/audio/ac3/layout.rs`, `codecs/audio/ac3/map.rs`, `codecs/audio/ac3/parser.rs`, `codecs/audio/ac3/syntax.rs`, `codecs/audio/layout.rs`, `detect/constants/audio.rs`, `detect/inventory.rs`, `detect/rules/ac3.rs`, `detect/rules/truehd.rs`, `utilities/ac3/constants.rs`, `utilities/ac3/frame.rs` |
| `etsi-ts-103190-1` | `codecs/audio/ac4/constants.rs`, `codecs/audio/ac4/group.rs`, `codecs/audio/ac4/map.rs`, `codecs/audio/ac4/most.rs`, `codecs/audio/ac4/parser.rs`, `codecs/audio/ac4/presentation.rs`, `codecs/audio/ac4/reach.rs`, `codecs/audio/ac4/sink.rs`, `codecs/audio/ac4/summary.rs`, `codecs/audio/ac4/syntax.rs`, `codecs/audio/due.rs` |
| `etsi-ts-103190-2` | `codecs/audio/ac4/constants.rs`, `codecs/audio/ac4/group.rs`, `codecs/audio/ac4/map.rs`, `codecs/audio/ac4/most.rs`, `codecs/audio/ac4/parser.rs`, `codecs/audio/ac4/presentation.rs`, `codecs/audio/ac4/reach.rs`, `codecs/audio/ac4/sink.rs`, `codecs/audio/ac4/string.rs`, `codecs/audio/ac4/summary.rs`, `codecs/audio/ac4/syntax.rs`, `codecs/audio/due.rs`, `codecs/audio/immersive.rs` |
| `iana-media-types` | `codecs/image/constants.rs` |
| `iana-wave-avi-codec-registry` | `registry/wave_format.rs` |
| `id3-v2-2` | `utilities/id3v2_skip/constants.rs`, `utilities/id3v2_skip/header.rs`, `utilities/id3v2_skip/skip.rs` |
| `id3-v2-3` | `utilities/id3v2_skip/constants.rs`, `utilities/id3v2_skip/header.rs`, `utilities/id3v2_skip/skip.rs` |
| `id3-v2-4-structure` | `detect/id3v2.rs`, `utilities/id3v2_skip/constants.rs`, `utilities/id3v2_skip/header.rs`, `utilities/id3v2_skip/skip.rs` |
| `iec-61834-2.md` | `codecs/video/dv/constants.rs`, `codecs/video/dv/map.rs`, `codecs/video/dv/parser.rs`, `codecs/video/dv/reader.rs`, `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/streams.rs` |
| `ietf-draft-cellar-codec` | `codecs/audio/ac3/boxes.rs`, `codecs/audio/ac3/map.rs`, `codecs/audio/dts/parser.rs`, `codecs/audio/truehd/parser.rs`, `codecs/audio/truehd/syntax.rs`, `codecs/jpeg/header.rs`, `codecs/subtitle/dvb_subtitle/parser.rs`, `codecs/subtitle/pgs/parser.rs`, `codecs/subtitle/vobsub/constants.rs`, `codecs/subtitle/vobsub/index.rs`, `codecs/subtitle/vobsub/map.rs`, `codecs/subtitle/vobsub/parser.rs`, `codecs/subtitle/webvtt/parser.rs`, `codecs/video/av1/parser.rs`, `codecs/video/ffv1/parser.rs`, `codecs/video/h264/extension.rs`, `codecs/video/h264/parser.rs`, `codecs/video/h264/record.rs`, `codecs/video/h265/parser.rs`, `codecs/video/mpeg_video/parser.rs`, `codecs/video/prores/parser.rs`, `detect/constants/text.rs`, `detect/inventory.rs`, `detect/rules/ac3.rs`, `detect/rules/text/first_line.rs`, `detect/rules/truehd.rs`, `registry/matroska.rs`, `utilities/ac3/constants.rs`, `utilities/ac3/frame.rs` |
| `iso-iec-11172-1.md` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/streams.rs` |
| `iso-iec-11172-2.md` | `codecs/video/mpeg_video/constants.rs`, `codecs/video/mpeg_video/map.rs`, `codecs/video/mpeg_video/region.rs`, `detect/constants/video.rs`, `detect/inventory.rs`, `detect/rules/video.rs` |
| `iso-iec-11172-3.md` | `codecs/audio/mpeg_audio/constants.rs`, `codecs/audio/mpeg_audio/map.rs`, `codecs/audio/mpeg_audio/parser.rs`, `detect/inventory.rs`, `detect/rules/audio_frames.rs`, `utilities/mpeg_audio/constants.rs`, `utilities/mpeg_audio/frame.rs` |
| `iso-iec-13818-3.md` | `codecs/audio/mpeg_audio/constants.rs`, `codecs/audio/mpeg_audio/map.rs`, `codecs/audio/mpeg_audio/parser.rs`, `detect/inventory.rs`, `detect/rules/audio_frames.rs`, `utilities/mpeg_audio/constants.rs`, `utilities/mpeg_audio/frame.rs` |
| `iso-iec-13818-7.md` | `codecs/audio/aac/adts.rs`, `codecs/audio/aac/constants.rs`, `codecs/audio/aac/map.rs`, `codecs/audio/aac/parser.rs`, `detect/constants/audio.rs`, `detect/inventory.rs`, `detect/rules/audio_frames.rs`, `utilities/mpeg_audio/constants.rs`, `utilities/mpeg_audio/frame.rs` |
| `iso-iec-14496-12-2015` | `codecs/audio/dts/boxes.rs`, `codecs/audio/dts/constants.rs`, `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/iso.rs`, `registry/iso_sample_entry.rs` |
| `iso-iec-14496-12.md` | `codecs/audio/dts/boxes.rs`, `codecs/audio/dts/constants.rs`, `codecs/subtitle/three_gpp_timed_text/constants.rs`, `codecs/subtitle/three_gpp_timed_text/parser.rs`, `detect/checks/iso.rs`, `detect/constants/checks.rs`, `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/iso.rs`, `utilities/readers/constants.rs`, `utilities/readers/fixed_point.rs` |
| `iso-iec-14496-15.md` | `codecs/video/h264/candidates.rs`, `codecs/video/h264/constants/findings.rs`, `codecs/video/h264/constants/units.rs`, `codecs/video/h264/declared.rs`, `codecs/video/h264/details.rs`, `codecs/video/h264/extension.rs`, `codecs/video/h264/map.rs`, `codecs/video/h264/parser.rs`, `codecs/video/h264/prefixed.rs`, `codecs/video/h264/record.rs`, `codecs/video/h264/source.rs`, `codecs/video/h265/constants/findings.rs`, `codecs/video/h265/constants/units.rs`, `codecs/video/h265/contents.rs`, `codecs/video/h265/declared.rs`, `codecs/video/h265/map.rs`, `codecs/video/h265/parser.rs`, `codecs/video/h265/record.rs`, `codecs/video/h265/walk.rs`, `codecs/video/parameter_sets/combine.rs`, `codecs/video/parameter_sets/constants.rs`, `codecs/video/parameter_sets/header.rs`, `codecs/video/parameter_sets/record.rs`, `codecs/video/parameter_sets/source.rs` |
| `iso-iec-14496-3.md` | `codecs/audio/aac/configuration.rs`, `codecs/audio/aac/constants.rs`, `codecs/audio/aac/map.rs`, `codecs/audio/aac/parser.rs`, `codecs/audio/mpeg_audio/string.rs` |
| `iso-iec-14496-30.md` | `codecs/subtitle/webvtt/parser.rs`, `registry/iso_sample_entry.rs` |
| `iso-iec-23003-5.md` | `codecs/audio/pcm/constants.rs`, `codecs/audio/pcm/map.rs`, `codecs/audio/pcm/parser.rs` |
| `iteh-iso-iec-14496-3-amd-1-corrigendum-1` | `codecs/audio/aac/configuration.rs`, `codecs/audio/aac/constants.rs` |
| `iteh-iso-iec-14496-3-amd-1-preview` | `codecs/audio/aac/configuration.rs`, `codecs/audio/aac/constants.rs` |
| `itu-r-bs-2088-2` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/riff.rs`, `registry/wave_format.rs` |
| `itu-t-h-222-0` | `codecs/video/mpeg_video/parser.rs`, `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/streams.rs` |
| `itu-t-h-262` | `codecs/video/mpeg_video/constants.rs`, `codecs/video/mpeg_video/map.rs`, `codecs/video/mpeg_video/parser.rs`, `codecs/video/mpeg_video/region.rs`, `codecs/video/mpeg_video/scan.rs`, `codecs/video/mpeg_video/walk.rs`, `detect/constants/video.rs`, `detect/inventory.rs`, `detect/rules/video.rs` |
| `itu-t-h-264` | `codecs/video/h264/activation.rs`, `codecs/video/h264/agreement.rs`, `codecs/video/h264/candidates.rs`, `codecs/video/h264/constants/findings.rs`, `codecs/video/h264/constants/messages.rs`, `codecs/video/h264/constants/units.rs`, `codecs/video/h264/contents.rs`, `codecs/video/h264/declared.rs`, `codecs/video/h264/delays.rs`, `codecs/video/h264/details.rs`, `codecs/video/h264/escaping.rs`, `codecs/video/h264/extension.rs`, `codecs/video/h264/finding.rs`, `codecs/video/h264/links.rs`, `codecs/video/h264/map.rs`, `codecs/video/h264/message.rs`, `codecs/video/h264/names.rs`, `codecs/video/h264/normalized.rs`, `codecs/video/h264/parser.rs`, `codecs/video/h264/picture.rs`, `codecs/video/h264/prefixed.rs`, `codecs/video/h264/record.rs`, `codecs/video/h264/recovery.rs`, `codecs/video/h264/resolution.rs`, `codecs/video/h264/sequence.rs`, `codecs/video/h264/slice.rs`, `codecs/video/h264/source.rs`, `codecs/video/h264/storage.rs`, `codecs/video/h264/stream.rs`, `codecs/video/h264/suffixes.rs`, `codecs/video/h264/unit.rs`, `codecs/video/h264/usability.rs`, `codecs/video/h264/warnings.rs`, `codecs/video/parameter_sets/agreement.rs`, `codecs/video/parameter_sets/combine.rs`, `codecs/video/parameter_sets/constants.rs`, `codecs/video/parameter_sets/data_walk.rs`, `codecs/video/parameter_sets/identifiers.rs`, `codecs/video/parameter_sets/normalized.rs`, `codecs/video/parameter_sets/rbsp.rs`, `codecs/video/parameter_sets/reading.rs`, `codecs/video/parameter_sets/signal.rs`, `detect/constants/video.rs`, `detect/inventory.rs`, `detect/rules/annex_b.rs`, `utilities/readers/bits.rs`, `utilities/readers/constants.rs`, `utilities/readers/exp_golomb.rs` |
| `itu-t-h-265` | `codecs/video/h265/access_unit.rs`, `codecs/video/h265/activation.rs`, `codecs/video/h265/conformance.rs`, `codecs/video/h265/constants/findings.rs`, `codecs/video/h265/constants/profiles.rs`, `codecs/video/h265/constants/units.rs`, `codecs/video/h265/contents.rs`, `codecs/video/h265/declared.rs`, `codecs/video/h265/map.rs`, `codecs/video/h265/names.rs`, `codecs/video/h265/normalized.rs`, `codecs/video/h265/parser.rs`, `codecs/video/h265/picture.rs`, `codecs/video/h265/profile.rs`, `codecs/video/h265/record.rs`, `codecs/video/h265/runs.rs`, `codecs/video/h265/sequence.rs`, `codecs/video/h265/slice.rs`, `codecs/video/h265/storage.rs`, `codecs/video/h265/unit.rs`, `codecs/video/h265/usability.rs`, `codecs/video/h265/video.rs`, `codecs/video/h265/walk.rs`, `codecs/video/parameter_sets/agreement.rs`, `codecs/video/parameter_sets/combine.rs`, `codecs/video/parameter_sets/constants.rs`, `codecs/video/parameter_sets/data_walk.rs`, `codecs/video/parameter_sets/finding.rs`, `codecs/video/parameter_sets/identifiers.rs`, `codecs/video/parameter_sets/kept.rs`, `codecs/video/parameter_sets/message.rs`, `codecs/video/parameter_sets/normalized.rs`, `codecs/video/parameter_sets/rbsp.rs`, `codecs/video/parameter_sets/reading.rs`, `codecs/video/parameter_sets/search.rs`, `codecs/video/parameter_sets/signal.rs`, `detect/constants/video.rs`, `detect/inventory.rs`, `detect/rules/annex_b.rs`, `utilities/readers/bits.rs`, `utilities/readers/constants.rs`, `utilities/readers/exp_golomb.rs` |
| `itu-t-h-266` | `codecs/video/h266/activation.rs`, `codecs/video/h266/conformance.rs`, `codecs/video/h266/constants/findings.rs`, `codecs/video/h266/constants/profiles.rs`, `codecs/video/h266/constants/units.rs`, `codecs/video/h266/contents.rs`, `codecs/video/h266/map.rs`, `codecs/video/h266/normalized.rs`, `codecs/video/h266/parser.rs`, `codecs/video/h266/picture_header.rs`, `codecs/video/h266/sequence.rs`, `codecs/video/h266/sets.rs`, `codecs/video/h266/timing.rs`, `codecs/video/h266/tools.rs`, `codecs/video/h266/unit.rs`, `codecs/video/h266/usability.rs`, `codecs/video/h266/walk.rs`, `codecs/video/parameter_sets/agreement.rs`, `codecs/video/parameter_sets/constants.rs`, `codecs/video/parameter_sets/data_walk.rs`, `codecs/video/parameter_sets/finding.rs`, `codecs/video/parameter_sets/identifiers.rs`, `codecs/video/parameter_sets/kept.rs`, `codecs/video/parameter_sets/message.rs`, `codecs/video/parameter_sets/normalized.rs`, `codecs/video/parameter_sets/rbsp.rs`, `codecs/video/parameter_sets/reading.rs`, `codecs/video/parameter_sets/search.rs`, `detect/constants/video.rs`, `detect/inventory.rs`, `detect/rules/annex_b.rs` |
| `itu-t-h-273` | `codecs/video/color.rs`, `codecs/video/constants.rs`, `codecs/video/h264/normalized.rs`, `codecs/video/mpeg_video/map.rs`, `codecs/video/parameter_sets/normalized.rs`, `codecs/video/prores/map.rs` |
| `itu-t-h-274` | `codecs/video/h266/constants/findings.rs`, `codecs/video/h266/normalized.rs`, `codecs/video/h266/usability.rs`, `codecs/video/parameter_sets/constants.rs`, `codecs/video/parameter_sets/message.rs`, `codecs/video/parameter_sets/normalized.rs` |
| `itu-t-t-81` | `codecs/image/constants.rs`, `codecs/image/parser.rs`, `codecs/jpeg/constants.rs`, `codecs/jpeg/header.rs`, `codecs/jpeg/reader.rs`, `codecs/video/motion_jpeg/constants.rs`, `codecs/video/motion_jpeg/details.rs`, `codecs/video/motion_jpeg/map.rs` |
| `itu-t-t-871` | `codecs/jpeg/constants.rs`, `codecs/jpeg/reader.rs`, `codecs/video/motion_jpeg/constants.rs`, `codecs/video/motion_jpeg/map.rs` |
| `jpo-jp-5339002` | `detect/constants/segments.rs`, `detect/inventory.rs`, `detect/rules/segments.rs` |
| `kotus-ssa-v4-plus` | `detect/constants/text.rs`, `detect/inventory.rs`, `detect/rules/text/first_line.rs` |
| `loc-aac-adif` | `detect/inventory.rs` |
| `loc-subrip` | `detect/constants/text.rs`, `detect/inventory.rs`, `detect/rules/text/cues.rs`, `detect/rules/text/subrip.rs` |
| `matroska-elements` | `containers/matroska/schema/tables/attachments.rs`, `containers/matroska/schema/tables/chapters.rs`, `containers/matroska/schema/tables/cluster.rs`, `containers/matroska/schema/tables/cues.rs`, `containers/matroska/schema/tables/information.rs`, `containers/matroska/schema/tables/segment.rs`, `containers/matroska/schema/tables/tags.rs`, `containers/matroska/schema/tables/track_parts.rs`, `containers/matroska/schema/tables/tracks.rs`, `containers/matroska/schema/tables/video.rs` |
| `microsoft-10-bit-and-16-bit-yuv-video-formats` | `registry/riff_video.rs` |
| `microsoft-asf-specification` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/magic.rs` |
| `microsoft-audio-subtype-guids` | `codecs/audio/pcm/constants.rs`, `codecs/audio/pcm/map.rs`, `registry/wave_format.rs` |
| `microsoft-avi-riff-reference` | `detect/checks/avi.rs`, `detect/constants/checks.rs`, `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/riff.rs` |
| `microsoft-bitmapfileheader` | `codecs/image/constants.rs`, `codecs/image/formats.rs` |
| `microsoft-bitmapinfoheader` | `codecs/image/constants.rs`, `codecs/image/formats.rs` |
| `microsoft-dv-in-avi` | `registry/riff_video.rs` |
| `microsoft-fourcc-codes` | `registry/riff_video.rs` |
| `microsoft-heaacwaveinfo` | `registry/wave_format.rs` |
| `microsoft-riff-mci-1-0` | `codecs/audio/pcm/constants.rs`, `codecs/audio/pcm/map.rs`, `detect/checks/avi.rs`, `detect/constants/checks.rs`, `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/riff.rs`, `registry/riff_video.rs` |
| `microsoft-video-subtype-guids` | `registry/riff_video.rs` |
| `microsoft-waveformatex` | `codecs/audio/pcm/constants.rs`, `codecs/audio/pcm/map.rs`, `codecs/audio/pcm/wave.rs` |
| `microsoft-waveformatextensible` | `codecs/audio/pcm/constants.rs`, `codecs/audio/pcm/map.rs`, `codecs/audio/pcm/wave.rs`, `registry/wave_format.rs`, `registry/wave_subformat.rs` |
| `mp4ra-brands` | `detect/inventory.rs` |
| `mp4ra-oti` | `codecs/audio/mpeg_audio/constants.rs`, `codecs/audio/mpeg_audio/string.rs`, `registry/mpeg4_object_type.rs` |
| `mp4ra-sample-entries` | `codecs/video/h265/parser.rs`, `registry/iso_sample_entry.rs` |
| `mp4ra-sample-entries-qt` | `registry/quicktime.rs` |
| `multimedia-wiki-adts` | `codecs/audio/aac/adts.rs`, `detect/inventory.rs`, `utilities/mpeg_audio/constants.rs`, `utilities/mpeg_audio/frame.rs` |
| `multimedia-wiki-ivf` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/magic.rs` |
| `multimedia-wiki-microdvd` | `detect/constants/text.rs`, `detect/inventory.rs`, `detect/rules/text/cues.rs`, `detect/rules/text/microdvd.rs` |
| `multimedia-wiki-mpeg-4-audio` | `codecs/audio/aac/constants.rs`, `codecs/audio/aac/map.rs` |
| `multimedia-wiki-realmedia` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/magic.rs` |
| `multimedia-wiki-twocc` | `registry/wave_format.rs` |
| `multimedia-wiki-wave64` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/riff.rs` |
| `nthu-cs6570-compression` | `codecs/video/mpeg_video/constants.rs` |
| `opendml-avi-1-02` | `codecs/jpeg/constants.rs`, `codecs/jpeg/reader.rs`, `codecs/video/motion_jpeg/constants.rs`, `codecs/video/motion_jpeg/map.rs` |
| `realnetworks-rmff` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/magic.rs` |
| `rfc1950` | `utilities/inflate/constants.rs`, `utilities/inflate/inflater.rs` |
| `rfc1951` | `utilities/inflate/inflater.rs` |
| `rfc2083` | `codecs/image/constants.rs`, `codecs/image/formats.rs`, `utilities/crc32/checksum.rs`, `utilities/crc32/constants.rs`, `utilities/crc32/parameters.rs` |
| `rfc2361` | `codecs/audio/pcm/constants.rs`, `codecs/audio/pcm/map.rs`, `registry/constants.rs`, `registry/riff_video.rs`, `registry/wave_format.rs`, `registry/wave_subformat.rs` |
| `rfc2781` | `utilities/text/constants/marks.rs`, `utilities/text/decoder.rs` |
| `rfc3533` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/magic.rs`, `utilities/crc32/checksum.rs`, `utilities/crc32/constants.rs` |
| `rfc3629` | `utilities/text/constants/marks.rs`, `utilities/text/decoder.rs` |
| `rfc4867` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/magic.rs` |
| `rfc6381` | `codecs/audio/ac4/string.rs`, `codecs/audio/mpeg_audio/constants.rs`, `codecs/audio/mpeg_audio/string.rs`, `codecs/video/av1/string.rs`, `codecs/video/h264/constants/units.rs`, `codecs/video/h264/string.rs`, `codecs/video/vp_codec_configuration/string.rs`, `registry/mpeg4_object_type.rs` |
| `rfc6386` | `codecs/video/vp8/constants.rs`, `codecs/video/vp8/frame.rs`, `codecs/video/vp8/map.rs`, `codecs/video/vp8/parser.rs`, `codecs/video/vp_codec_configuration/constants.rs`, `codecs/video/vp_codec_configuration/map.rs`, `codecs/video/vp_codec_configuration/rules.rs` |
| `rfc6416` | `codecs/audio/aac/constants.rs`, `codecs/audio/aac/map.rs` |
| `rfc6469` | `codecs/video/dv/constants.rs`, `codecs/video/dv/reader.rs` |
| `rfc7845` | `codecs/audio/constants.rs`, `codecs/audio/layout.rs`, `codecs/audio/opus/constants.rs`, `codecs/audio/opus/map.rs`, `codecs/audio/opus/parser.rs` |
| `rfc7903` | `codecs/image/constants.rs` |
| `rfc8486` | `codecs/audio/opus/constants.rs`, `codecs/audio/opus/map.rs`, `codecs/audio/opus/parser.rs` |
| `rfc8794` | `containers/matroska/constants.rs`, `containers/matroska/ebml/checksum.rs`, `containers/matroska/ebml/constants.rs`, `containers/matroska/ebml/document.rs`, `containers/matroska/ebml/element.rs`, `containers/matroska/ebml/header.rs`, `containers/matroska/ebml/navigator.rs`, `containers/matroska/ebml/open.rs`, `containers/matroska/ebml/value.rs`, `containers/matroska/information.rs`, `containers/matroska/notices.rs`, `containers/matroska/reading.rs`, `containers/matroska/schema/constants.rs`, `containers/matroska/schema/definition.rs`, `containers/matroska/schema/occurrence.rs`, `containers/matroska/schema/tables/document_header.rs`, `containers/matroska/schema/versions.rs`, `containers/matroska/staging.rs`, `containers/matroska/version_notes.rs`, `containers/matroska/walk.rs`, `detect/checks/ebml.rs`, `detect/constants/checks.rs`, `detect/constants/containers.rs`, `detect/ebml_string.rs`, `detect/inventory.rs`, `detect/rules/ebml.rs`, `registry/code.rs`, `registry/constants.rs`, `utilities/bit_order.rs`, `utilities/crc32/constants.rs`, `utilities/ebml/constants.rs`, `utilities/ebml/integer.rs` |
| `rfc9043` | `codecs/video/ffv1/constants.rs`, `codecs/video/ffv1/details.rs`, `codecs/video/ffv1/map.rs`, `codecs/video/ffv1/parameters.rs`, `codecs/video/ffv1/parser.rs`, `codecs/video/ffv1/range.rs`, `utilities/crc32/constants.rs` |
| `rfc9559` | `containers/matroska/constants.rs`, `containers/matroska/ebml/document.rs`, `containers/matroska/ebml/element.rs`, `containers/matroska/ebml/header.rs`, `containers/matroska/information.rs`, `containers/matroska/mapping.rs`, `containers/matroska/notices.rs`, `containers/matroska/numbers.rs`, `containers/matroska/probe.rs`, `containers/matroska/schema/constants.rs`, `containers/matroska/schema/tables/attachments.rs`, `containers/matroska/schema/tables/chapters.rs`, `containers/matroska/schema/tables/cluster.rs`, `containers/matroska/schema/tables/cues.rs`, `containers/matroska/schema/tables/document_header.rs`, `containers/matroska/schema/tables/information.rs`, `containers/matroska/schema/tables/segment.rs`, `containers/matroska/schema/tables/tags.rs`, `containers/matroska/schema/tables/track_parts.rs`, `containers/matroska/schema/tables/tracks.rs`, `containers/matroska/schema/tables/video.rs`, `containers/matroska/schema/versions.rs`, `containers/matroska/seek.rs`, `containers/matroska/staging.rs`, `containers/matroska/timing.rs`, `containers/matroska/version_notes.rs`, `containers/matroska/walk.rs`, `detect/checks/ebml.rs`, `detect/constants/checks.rs`, `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/ebml.rs`, `utilities/ebml/constants.rs` |
| `rfc9639` | `codecs/audio/flac/comment.rs`, `codecs/audio/flac/constants.rs`, `codecs/audio/flac/finding.rs`, `codecs/audio/flac/map.rs`, `codecs/audio/flac/parser.rs`, `codecs/audio/flac/stream_information.rs`, `codecs/audio/flac/types.rs`, `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/magic.rs`, `tags/vorbis_comment/fields.rs` |
| `rfc9649` | `codecs/image/constants.rs`, `codecs/image/formats.rs` |
| `smpte-rdd-36` | `codecs/video/prores/constants.rs`, `codecs/video/prores/map.rs`, `codecs/video/prores/parser.rs`, `codecs/video/prores/reader.rs` |
| `smpte-st-2042-1` | `detect/constants/video.rs`, `detect/inventory.rs`, `detect/rules/video.rs` |
| `smpte-st-314` | `codecs/video/dv/constants.rs`, `codecs/video/dv/map.rs`, `codecs/video/dv/parser.rs`, `codecs/video/dv/reader.rs`, `detect/inventory.rs` |
| `smpte-st-421` | `detect/constants/video.rs`, `detect/inventory.rs`, `detect/rules/video.rs` |
| `tausoft-tta` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/magic.rs` |
| `thescorpius-pgs` | `codecs/subtitle/pgs/constants.rs`, `codecs/subtitle/pgs/map.rs`, `codecs/subtitle/pgs/parser.rs`, `detect/constants/segments.rs`, `detect/inventory.rs`, `detect/rules/segments.rs` |
| `titlevision-usf` | `detect/constants/text.rs`, `detect/inventory.rs`, `detect/rules/xml/usf.rs` |
| `unicode-core-chapter-3` | `detect/constants/text.rs`, `detect/rules/text/characters.rs`, `detect/rules/text/unicode.rs`, `utilities/text/byte_order_mark.rs`, `utilities/text/constants/marks.rs`, `utilities/text/constants/units.rs`, `utilities/text/decoder.rs` |
| `uspto-us-5907444` | `codecs/video/dv/map.rs`, `codecs/video/dv/reader.rs` |
| `uspto-us-7039850` | `codecs/audio/aac/adts.rs`, `detect/inventory.rs`, `utilities/mpeg_audio/constants.rs`, `utilities/mpeg_audio/frame.rs` |
| `uspto-us-8086331` | `detect/inventory.rs`, `detect/rules/truehd.rs` |
| `w3c-gif89a` | `codecs/image/constants.rs`, `codecs/image/formats.rs` |
| `w3c-mse-byte-stream-format-isobmff` | `codecs/video/h264/parser.rs`, `detect/inventory.rs` |
| `w3c-png-3` | `codecs/image/constants.rs` |
| `w3c-webvtt` | `codecs/subtitle/constants.rs`, `codecs/subtitle/lines.rs`, `codecs/subtitle/webvtt/blocks.rs`, `codecs/subtitle/webvtt/constants.rs`, `codecs/subtitle/webvtt/map.rs`, `codecs/subtitle/webvtt/parser.rs`, `codecs/subtitle/webvtt/region.rs`, `detect/inventory.rs`, `detect/rules/text/first_line.rs` |
| `w3c-xml-1-0` | `detect/constants/text.rs`, `detect/constants/xml.rs`, `detect/inventory.rs`, `detect/rules/text/characters.rs`, `detect/rules/text/completions.rs`, `detect/rules/text/unicode.rs`, `detect/rules/xml/characters.rs`, `detect/rules/xml/encoding.rs`, `detect/rules/xml/markup.rs`, `detect/rules/xml/prolog.rs`, `detect/rules/xml/tokens.rs`, `detect/rules/xml/usf.rs` |
| `wavpack-5-file-format` | `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/magic.rs` |
| `webm-container-guidelines` | `containers/matroska/constants.rs`, `containers/matroska/mapping.rs`, `containers/matroska/notices.rs`, `containers/matroska/walk.rs`, `detect/checks/ebml.rs`, `detect/constants/containers.rs`, `detect/inventory.rs`, `detect/rules/ebml.rs`, `registry/matroska.rs` |
| `webm-vp-codec-isobmff` | `codecs/video/vp_codec_configuration/constants.rs`, `codecs/video/vp_codec_configuration/map.rs`, `codecs/video/vp_codec_configuration/reader.rs`, `codecs/video/vp_codec_configuration/rules.rs`, `codecs/video/vp_codec_configuration/string.rs`, `codecs/video/vp_header.rs` |
| `webm-vp9-bitstream-0-7` | `codecs/video/vp9/constants.rs`, `codecs/video/vp9/frame.rs`, `codecs/video/vp9/map.rs`, `codecs/video/vp9/parser.rs`, `codecs/video/vp_codec_configuration/constants.rs`, `codecs/video/vp_codec_configuration/rules.rs` |
| `whatwg-encoding` | `utilities/text/byte_order_mark.rs`, `utilities/text/constants/marks.rs`, `utilities/text/constants/units.rs`, `utilities/text/decoder.rs`, `utilities/text/tables.rs` |
| `xiph-flac-in-isobmff` | `codecs/audio/flac/constants.rs`, `codecs/audio/flac/finding.rs`, `codecs/audio/flac/map.rs`, `codecs/audio/flac/parser.rs`, `codecs/audio/flac/types.rs` |
| `xiph-opus-in-isobmff` | `codecs/audio/opus/constants.rs`, `codecs/audio/opus/map.rs`, `codecs/audio/opus/parser.rs` |
| `xiph-vorbis-comment` | `tags/vorbis_comment/fields.rs` |
| `xiph-vorbis-specification` | `codecs/audio/constants.rs`, `codecs/audio/layout.rs`, `codecs/audio/vorbis/constants.rs`, `codecs/audio/vorbis/map.rs`, `codecs/audio/vorbis/parser.rs` |

## 4. Source exceptions approved at G1.5

The formats without a public normative specification take their behavior from public descriptions, which G1.5 approved on 2026-11-21 for what each covers, as the source dossier proposed (`docs/design/source-dossier.md`); three of them serve a reduction of their format. The rows below are those of the manifest whose `approved` cell names G1.5. The descriptions that GS.2 approved later are rows of the manifest too, and their modules name them in section 2.

| Source | What it covers | Decision |
|---|---|---|
| `apple-alac-magic-cookie` | ALAC configuration | Approved; it is hosted in an implementation's repository, of which only this file is opened |
| `dirac-ogg-mapping` | Dirac in Ogg | Approved as the public description of what it covers |
| `dvdinfo-ifo-vts` | DVD-Video title set tables | Approved as the public description of what it covers |
| `dvdinfo-lpcm` | DVD LPCM headers | Approved as the public description of what it covers |
| `dvdinfo-pci` | DVD presentation control packets; VobButtons | Approved for a reduction: VobButtons identified in Matroska, a `btn` file a hint only (R22) |
| `dvdinfo-pgc` | DVD-Video program chains | Approved as the public description of what it covers |
| `dvdinfo-spu` | VobSub sub-picture packets | Approved as the public description of what it covers |
| `id3-v1` | ID3v1 and ID3v1.1 tags | Approved as the public description of what it covers |
| `kotus-ssa-v4-plus` | SSA/ASS scripts | Approved as the public description of what it covers |
| `loc-subrip` | SubRip files | Approved as the public description of what it covers |
| `mp3-tech-info-tag` | MPEG audio VBR headers: Xing/Info and its extension | Approved as the public description of what it covers |
| `multimedia-wiki-ivf` | IVF file and frame headers | Approved as the public description of what it covers |
| `multimedia-wiki-microdvd` | MicroDVD detection | Approved for a reduction: MicroDVD detected and never probed |
| `multimedia-wiki-realmedia` | RealAudio file headers and RealAudio type-specific data | Approved as the public description of what it covers |
| `multimedia-wiki-wave64` | Wave64 chunk header and chunk identifiers | Approved as the public description of what it covers |
| `multimedia-wiki-xsub` | XSUB packet header | Approved as the public description of what it covers |
| `realnetworks-rmff` | RealMedia container: headers, data and index sections, metadata | Approved as the public description of what it covers |
| `tausoft-tta` | TTA file header, seek table and frames | Approved as the public description of what it covers |
| `thescorpius-pgs` | PGS segments | Approved as the public description of what it covers |
| `titlevision-usf` | USF documents | Approved as the public description of what it covers |
| `xiph-wiki-chapter-extension` | Chapter comments in Vorbis comment blocks | Approved as the public description of what it covers |
| `xiph-wiki-kate` | Kate identification header | Approved for a reduction: Kate identified, its header not read |
