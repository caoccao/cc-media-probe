# Deferred cases

| | |
|---|---|
| **Status** | Written on 2026-11-27 for plan Phase 2, task 13, when the API spike `spikes/api-scenarios/` was deleted, as the maintainer asked at the approval review of revision 66 and chose the same day. On 2026-11-29, plan Phase 3, task 6, turned the source protocol's cases into tests of the library and deleted the I/O spike `spikes/input/`, whose cases that no permanent test can hold yet joined this document, as the maintainer chose that day. The review of task 6, the same day, found two of the spike's protocol cases and a bound of the header assembler's memory dropped with it; the library's tests took the first two, section 5.3 the third, and an audit of every test of the spike added four more to sections 5.2 and 5.3. Plan Phase 3, task 7, turned the budget's cases of sections 5.1 and 5.2 into tests of the library on 2026-11-29, and left the two that need the header assembler or companion lookup in the sections of task 16 and Phase 14, now sections 5.1 and 5.2. |
| **What it keeps** | The inputs and the expected results of the spikes' cases that the library cannot run before a later phase. From the API spike: the H.264 details of Phase 4, the Matroska details of Phase 5 and the ISO base media details of Phase 6, whose types arrive there. The library's tests took over every other case of that spike's tests (plan Phase 2, tasks 11 and 13), the source protocol among them in plan Phase 3, task 6, when the library made its first reads (`crates/cc-media-probe/src/prober/tests/protocol.rs`). From the I/O spike: the budget's cases of plan Phase 3, task 7, the header assembler's of task 16 that its plan section does not list, and companion lookup's of Phase 14, section 5. |
| **Its life** | Each phase turns its cases into tests of its own type, in the form that its gate approves, and removes them from this document in the same change. The document is deleted with the last of them. |

In Phase 2, `FormatDetails` and `CodecDetails` hold only their catch-all, so the library's tests read these details as a kind of a newer version, which keeps its members unread. That shows that a reader of this version keeps them, but neither the typed accessors nor the rules that reading a typed detail checks. The spike's stub had a type for each, and these are the cases that it tested.

## Contents

1. [How to read it](#1-how-to-read-it)
2. [H.264 (plan Phase 4)](#2-h264-plan-phase-4)
3. [Matroska (plan Phase 5)](#3-matroska-plan-phase-5)
4. [ISO base media (plan Phase 6)](#4-iso-base-media-plan-phase-6)
5. [The I/O spike (plan Phase 3, task 16, and Phase 14)](#5-the-io-spike-plan-phase-3-task-16-and-phase-14)

## 1. How to read it

- **The input** is the JSON that the spike's stub read, as it wrote it. The stub's detail types kept Serde's default form: a variant is a map of its name (`{"IsoBaseMedia": {...}}`), and an enum's value is its name in `UpperCamelCase` (`"ConfigurationRecord"`). The library's form is that of `json-output.md` section 8: the `kind` first, the names in `snake_case`, and identifiers as decimal strings. A phase rewrites each input in its type's form before it reads it.
- **The expected results** are the stub's assertions, accessor by accessor. The names of the accessors are the stub's, which `api.md` sections 11.4 and 11.5 sketch; each phase's gate reviews its type's names (plan Phase 2, task 2).
- **The source** names the review that asked for the case and the spike's test that held it.

## 2. H.264 (plan Phase 4)

### 2.1 The picture parameter sets and the links that were read

**Source.** The twelfth review of `api.md`, section 11.5; the spike's `tests/h264.rs`. A caller sees why a slice's reference resolved to nothing: the details keep every picture parameter set read and the identifiers that the first picture's activation named.

**Input.** An `avc1` record whose only sequence parameter set is 0, with a picture parameter set that names set 1, and a second picture parameter set from a linked parameter-set track, cut short after its own identifier:

```json
{
  "sequence_parameter_sets": [{
    "origin": "ConfigurationRecord",
    "profile_indication": 100,
    "level_indication": 31,
    "sequence_parameter_set_identifier": 0
  }],
  "picture_parameter_sets": [
    {
      "origin": "ConfigurationRecord",
      "picture_parameter_set_identifier": 0,
      "sequence_parameter_set_identifier": 1
    },
    { "origin": "ParameterSetTrack", "picture_parameter_set_identifier": 2 }
  ],
  "activation": { "picture_parameter_set_identifier": 0 },
  "conflicts": []
}
```

**Expected.**

| Accessor | Result |
|---|---|
| `sequence_parameter_sets()[0].sequence_parameter_set_identifier()` | `Some(0)` |
| `sequence_parameter_sets()[0].origin()` | `ConfigurationRecord` |
| `picture_parameter_sets()[0].picture_parameter_set_identifier()` | `Some(0)` |
| `picture_parameter_sets()[0].sequence_parameter_set_identifier()` | `Some(1)`, a set that the record does not hold |
| `picture_parameter_sets()[1].origin()` | `ParameterSetTrack` |
| `picture_parameter_sets()[1].sequence_parameter_set_identifier()` | `None`: the set was cut short after `pic_parameter_set_id` (ITU-T H.264 7.3.2.2) |
| `activation().picture_parameter_set_identifier()` | `Some(0)` |
| `activation().buffering_period_sequence_parameter_set_identifier()` | `None` |
| `primary_sequence_parameter_set()` | `None`: only an observed chain establishes the primary set (plan Phase 4, the H.264 row; the maintainer's choice at the seventh review) |

The stub's other accessors, which the case does not set: `constraint_set_flags()`, and `picture_width_in_macroblocks_minus_one()`, which follows `seq_parameter_set_id` (7.3.2.1.1), so a primary set can end before it, as the tenth review found and scenario 15.10 shows. The origins are `ConfigurationRecord`, such as an `avcC` box or a Matroska `CodecPrivate`; a sample of the stream itself, as `avc3` allows; and `ParameterSetTrack`, a sample of the track that `avcp` links (plan Phase 6, task 4).

### 2.2 The lists of version 1.0 are required

**Source.** The nineteenth review of `api.md`; the spike's `tests/record_rules.rs`, `the_lists_and_flags_of_version_1_0_are_required`.

**Input.** `{"sequence_parameter_sets": [], "picture_parameter_sets": [], "conflicts": []}`, and the same without `picture_parameter_sets`.

**Expected.** The first reads; the second is refused, with an error that names the missing member `picture_parameter_sets`. A list of the form is written when empty, so a reader of version 1.0 never meets it absent (`json-output.md` section 5.2).

## 3. Matroska (plan Phase 5)

No test of the spike read Matroska's details. The typed part of scenario 15.10, which `api.md` keeps as an approved sketch, holds what the stub's type gave and Phase 5 adds to the shipped example, as `examples.md` section 4 says:

- `document_type()`, the `DocType`, always present; `writing_application()`, the `WritingApp`, optional.
- `track(stream_index)` finds a track's details by the stream's index.
- `flag_default()` is a stored value, `Some` with `is_stored()` true when the track entry stored the flag, `Some` with the default 1 when the entry omitted it, and `None` when the entry was cut short before the flag could be read.
- `track_number()` and `codec_identifier()` are optional even though RFC 9559 makes `TrackNumber` and `CodecID` mandatory: EBML fixes no order among a master's children, so a cut can fall before any of them.

The stub's other accessors: `document_type_version()`, `document_type_read_version()` and `timestamp_scale()`, stored values with their defaults, each absent only when the input ended before the element could be read, and `muxing_application()`.

## 4. ISO base media (plan Phase 6)

### 4.1 A first sample's description that was not kept

**Source.** The fifth review of `api.md`; the spike's `tests/report.rs`, `a_known_description_that_was_not_kept_leaves_the_codec_absent`. The library's tests hold its codec part: a codec without candidates and without every candidate is absent and displays as "a description that was not read".

**Input.** The first fragment selects description 2, which the retained-data limit kept the probe from keeping:

```json
{
  "IsoBaseMedia": {
    "fragment_track_identifiers": ["1"],
    "tracks": [{ "stream_index": 0, "first_sample_description_index": 2 }]
  }
}
```

**Expected.** `track(0).first_sample_description_index()` is `Some(2)`: the index is kept while the description it selects is not (plan Phase 6, task 7).

### 4.2 A description cut off before its format code

**Source.** The eleventh review of `api.md`; the spike's `tests/report.rs`, `an_iso_description_cut_off_before_its_format_code_is_a_description_that_was_not_read`. The codec part is held by the library's tests, as in section 4.1.

**Input.** The first sample selects description 1, cut off before its format code:

```json
{
  "IsoBaseMedia": {
    "fragment_track_identifiers": [],
    "tracks": [{ "stream_index": 0, "first_sample_description_index": 1 }]
  }
}
```

**Expected.** `track(0).first_sample_description_index()` is `Some(1)`. A track with sample descriptions is never "a codec that the input never named", so its codec misses a candidate.

### 4.3 Track identifiers in an error's observations

**Source.** The fourth review of `api.md`; the spike's `tests/document.rs`, `an_identifier_is_a_string_at_every_width`.

**Input.** A document whose entry is the error `no_stream_inventory`, whose observations keep the 32-bit `track_ID` of each track fragment header read (ISO/IEC 14496-12, `tfhd`):

```json
{
  "format_details": {
    "IsoBaseMedia": { "fragment_track_identifiers": ["1", "4294967295"], "tracks": [] }
  },
  "diagnostics": []
}
```

**Expected.** `fragment_track_identifiers()` is `[1, 4294967295]`, `u32::MAX` the last; the document is written back exactly as read; and the same document with `"fragment_track_identifiers": [1]`, a number, is refused, since an identifier is a string at every width (`json-output.md` section 5.4).

### 4.4 A track identifier in canonical decimal at its own width

**Source.** The thirteenth review of `api.md`; the spike's `tests/wire_values.rs`, `an_integer_identifier_is_canonical_decimal_at_its_own_width`.

**Input.** `{"IsoBaseMedia": {"fragment_track_identifiers": [identifier], "tracks": []}}` for each identifier below.

**Expected.** `"4294967295"` reads; `"01"`, `"+1"`, `"4294967296"`, `"-1"` and `""` are each refused: the text is canonical decimal within 32 bits.

### 4.5 The tracks are required and written when empty

**Source.** The nineteenth review of `api.md`; the spike's `tests/record_rules.rs`, `the_lists_and_flags_of_version_1_0_are_required`.

**Input.** `{"fragment_track_identifiers": [], "tracks": []}`, and the same without `tracks`.

**Expected.** The first reads and is written back exactly, `"tracks": []` included; the second is refused, with an error that names the missing member `tracks`.

## 5. The I/O spike (plan Phase 3, task 16, and Phase 14)

Plan Phase 3, task 6, deleted the I/O spike `spikes/input/` on 2026-11-29. Its cases of the toy walk, the source protocol, the forward-only window and the failing sources are tests of the library and fixtures of the test kit now: `crates/cc-media-probe/src/input/`, `src/toy/` and `src/prober/tests/`, and `crates/cc-media-probe-testkit/fixtures/toy/`. The protocol's case of a pending forward-only read asked again with the same buffer, and its probe of a source that is not `Send`, joined `src/prober/tests/protocol.rs` only after the review of task 6 found them missing. The header assembler's cases that plan section 7.4 lists under "Tests" are task 16's already, and the fixtures `toy/header-across-packets`, `toy/packets-back-to-back`, `toy/large-packet`, `toy/setup-and-parameters` and `toy/interleaved-streams` hold the five that task 6 named. The spike's state machine, its hand-written baseline and its measurements of D8 went with it: G3.1 decided on them, and the development log keeps the numbers. What remains are the cases below, which need the assembler of task 16 or the lookup of Phase 14.

The spike ran them with small internal sizes of its own: blocks of 64 bytes and 2 in the cache, a window of 512 bytes, a pinned prefix of 64, reads of 16 on a forward-only input and pieces of 16. The library's sizes are fixed (`src/input/constants.rs`), so each task states the case in them, or gives itself a way to set them in its tests, as `BlockCache::sized` and `Window::sized` do. The spike's typical file was a toy file of a title `Concert`; a packet-mode stream 1 and a stream-mode stream 2; stream 1's setup of 1920 by 1080 with 2 parameters and a payload unit of 10 bytes in one packet; stream 2's payload unit of 4 bytes and the first 5 bytes of a setup of 640 by 480 with 3 parameters in one packet, and the setup's rest with its parameters 1, 2 and 3 in the next; stream 1's parameters 7 and 8; a list of a title `Encore` and a reference to the first title; and a stream 3 of the codec `OTHR` with the packet `opaque`.

Plan Phase 3, task 7, turned the cases of the read allowance and the working memory into tests of the library on 2026-11-29: `src/prober/tests/limits.rs`, `memory.rs` and `retained.rs`, `src/input/budget/`, and the tests of the block cache and the window in `src/input/`. Their sizes are the library's, but for blocks of 64 bytes through `BlockCache::sized` and the window's sizes through `Window::sized`. A buffer that the allocator refuses is the budget's own test, since no buffer of the walk has a size that an allocator cannot give. Two of their cases need a later task, and joined its section below: the streams that still wait under a read limit, and the catalog's working storage with companion lookup on.

### 5.1 The header assembler (task 16)

**Source.** Plan section 7.4, "End of input, limits", and section 7.5; the spike's `tests/cases/failures.rs`, `assembly.rs` and `limits.rs`. Plan section 7.4 lists the assembler's other cases under "Tests". The last four below also need the working memory or the work units of task 7.

- **The bytes before a failure.** A packet whose read fails after its setup arrived, with pieces of 8 and of 16 bytes, through each of the seven inputs: the setup is kept as partially parsed and cut short, with the reason `source_failed`, and one packet was offered to its stream, so the bytes that a read delivered before it failed reach their stream however the pieces fall.
- **Every stream's state.** On a caller's source, a seekable reader, a forward-only reader and an async source, a failure leaves a stream with its setup cut short, a stream with payload only not found, and a stream not begun not attempted, each with the reason `source_failed`, and returns every charge.
- **A stream that waits holds one piece.** A packet-mode stream and 1,000 packets, each a payload unit of 30 bytes, in memory: every packet is offered to the stream, and the peak working memory stays within the scratch storage, one piece and the 255 bytes of a text, and what a waiting stream holds, one piece and its continuation, so a stream that never finds its header holds no more than one piece however many packets it waits through, as the review of task 6 asked to keep.
- **The continuation within the header limit.** A stream-mode stream whose one packet is a setup of 320 by 240 with 5 parameters and its parameters 1 to 5: under a per-stream header limit of 12 bytes and the continuation's size, the header is parsed; one byte less, the setup is partially parsed and cut short with the header limit named; under one byte less than the continuation's size, no header is found, with the header limit named. The continuation counts toward the limit (found by the audit after the review of task 6).
- **The continuation within the working memory.** A packet-mode stream whose one packet is a setup of 320 by 240 without parameters: under the scratch storage and 8 bytes, no header is found, with the working memory named; under that and the continuation's size, the header is parsed, and no charge stays at the end (found by the audit).
- **A parser call within the work units left.** A packet-mode stream whose one packet is a setup of 320 by 240 with 1 parameter and its parameter 5: under 5 work units, no header is found, with the work units named and exhausted, 5 charged; under 2 and 12, the header is parsed and nothing is exhausted, so a call examines no more bytes than the units left (found by the audit).
- **The streams that still wait** (from the read allowance's cases, task 7). The typical file in memory under a read limit of 70: detection identifies it, and every stream whose header is not parsed is not found, or partially parsed and cut short, with the read limit named.

### 5.2 Companion lookup (Phase 14, task 1)

**Source.** Plan section 7.7 and `api.md` section 13; the spike's `tests/cases/companions.rs` and `lookup.rs`, which ran on macOS alone, as the maintainer chose on 2026-11-27. The fixtures `toy/movie` and `toy/movie-companion` are their two-file input, whose comments give the results of a found companion.

- **The built-in resolver.** A companion beside the probed file is opened; a link to a file inside the root, in a folder of the layout, is followed, and one that leads outside the root is declined; a directory of the companion's name, a missing companion and an input without a folder are told apart; one identifier named twice makes one request, and two names of one file give an alias; a hard link to the probed file is an alias of source 0; a named pipe is declined before an open that would wait for a writer; a folder that cannot be resolved fails the request with its cause.
- **Requests and limits.** With lookup off no request is made, and an invalid identifier makes none either. The request limit refuses a further companion before any request. Under a sources-opened limit of 1, a missing companion leaves the allowance to the next. A failing companion ends the probe with its identifier, source 1, and the partial report, the primary input staying opened. The read allowance is shared by the primary input and its companion.
- **Identities.** A custom resolver's token equal to the primary file's identity is no alias of source 0, while two equal tokens of companions make an alias. A token is held under the working memory: one that the working memory cannot hold makes its entry `limit_reached` with the working memory named, and every token's charge is returned. Built-in lookup charges no identity when no companion is named, so a working memory that the file needs exactly is exhausted by nothing.
- **Async.** A custom async resolver serves an async source as a blocking one serves bytes.
- **The catalog's working storage** (from the working memory's cases, task 7). A file that expects 200 companions: with lookup off and with a custom resolver under a request limit of 0, the same 200 companions listed, 200 diagnostics of the request limit with lookup on, a higher peak with lookup on than off, and under the peak of the probe with lookup off, the working memory exhausted, every charge returned. Task 7's tests list 20,000 companions, each named twice, once each in the order found, with lookup off.
