# Architecture

| | |
|---|---|
| **Status** | Written for G3.6 on 2026-12-09, at revision 157 of the plan, from the code of plan Phase 3, and revised at revision 158 after the review of G3.6's items, which asked for the reads after a failed one and the cache's reads to be stated as they are, and at revision 159 after its second review, which asked for a failed source's blocks to give way to the reads that do not need them. Phase 5b at revision 305 adds the first public walker, shared by Matroska and WebM, and carries the unused candidates of an ambiguous detection into its diagnostics. Each phase that adds a layer's first code updates it. Plan Phase 4, task 1, at revision 161 on 2026-12-10, added the codecs' parsers and their shared mapping to section 1, and task 2, at revision 166 on 2026-12-11, the codec registry, whose review, at revision 167 the same day, left a codec to the parser of its configuration where a field of that names it, and whose second review, at revision 168 the same day, widened AC-3's detection to `bsid` 9 and 10, and whose third review, at revision 169 on 2026-12-12, had a code that points to another carry the most support of the codec named there. Phase 4, task 3, adds the single-record parser to section 7 on 2026-12-12. Revision 172 clarifies how this reader finishes at the header limit. Revision 173 clarifies how to preserve the same fields across delivery splits. Revision 174 clarifies how to resume an Opus matrix and retain field warnings. Revision 175 adds bit continuations, MPEG-4 audio dispatch and shared frame arithmetic in sections 6 and 7. Revision 176 clarifies how to resume after a recognized AAC extension identifier and how to identify an empty header. Revision 177 clarifies the work charge for an optional marker and the first decisive ADTS length check. Revision 178 separates the buffered length from the bytes the work limit permits the parser to read. Revision 179 covers resumption within a packet of unknown length and the protected ADTS length check. Revision 180 adds the AC-3 tables that detection and the AC-3 and E-AC-3 reader share. Revision 181 lets a parser pass over the bytes held beyond its allowance and a cut packet call that moved its prefix be followed at once. Revision 182 has a packet wait at the start of a syncframe whose header a delivery cut. Revision 183 has a call go on after a header that passed no audio over, and ends a walked syncframe that the allowance cuts past a known end as malformed. Revision 184 decides that overrun at the syncframe's length in a packet, whatever cut the read. Revision 185 shares the MLP sync's check between TrueHD detection and its reader. Revision 189 shares DTS's synchronization words and sizes between its detection and its reader. Revision 195 has the AC-4 reader's details read its box again through the byte where the parser stopped. Revision 199 moves the bounded record that the audio and the video readers share into `codecs/reading/`, adds the video mapping beside the audio one, and the outcome of a packet that holds no header. Revision 202 adds AV1's walk over the OBUs of a temporal unit, whose packet without a sequence header keeps no place for the next packet, and moves the OBU syntax that detection shares with it into `utilities/av1/`. Revision 206 adds the five video readers of plan Phase 4, task 7, MPEG video's walk over start codes among them, and lets a header give a video stream's fields with those of the audio embedded in it, as DV's auxiliary packs do. Revision 214 adds H.264's readers of plan Phase 4, task 8, part 8a: the configuration record, whose details read its sets again from its bytes, and the walks of a stream's own data, length-prefixed NAL units and the start-code byte stream, each parameter set held whole before it is read, with the bit reader of detection reading each payload without its emulation prevention bytes. Revision 216, after the part's second review, lets a parser state the bytes that an earlier call examined and that it holds, which the assembler gives beyond the allowance (`HeaderParser::held_examined`). Revision 217, after its third review, lets a parser give the continuation with which a new packet starts (`HeaderParser::next_packet`). Revision 219, after its fifth review, has H.264's walks hold a unit's header byte that they judged before a wait among those bytes, and revision 220, after its sixth, keeps the unit's kind that the byte gave in the continuation, so that the next call neither reads nor judges it again. |
| **Sources** | Plan sections [7](../plans/plan-init-project.md#7-architecture) and [8](../plans/plan-init-project.md#8-public-api-design); D8, D9, D16 and D17; [`api.md`](../design/api.md), [`detection.md`](../design/detection.md), [`limits.md`](../design/limits.md), [`test-kit.md`](../design/test-kit.md) and [`toy-format.md`](../design/toy-format.md) |

This guide explains how `cc-media-probe` is built: its layers, how a probe's bytes flow through them, how the library reads its inputs, how one code base serves blocking and async callers, how the budget bounds a probe, and how codec headers are parsed. The plan and the design documents hold the rules; this guide gives the picture and links to them.

## Contents

1. [Layers](#1-layers)
2. [Data flow](#2-data-flow)
3. [The I/O model](#3-the-io-model)
4. [Blocking and async from one code base](#4-blocking-and-async-from-one-code-base)
5. [The budget](#5-the-budget)
6. [Detection](#6-detection)
7. [The codec header parsing contract](#7-the-codec-header-parsing-contract)
8. [Repository builds](#8-repository-builds)

## 1. Layers

A probe passes through five layers, each a set of modules of `crates/cc-media-probe/src/` (plan section 7.2):

- **Entry points.** The ten blocking functions at the crate root (`entry/`), the methods of `Prober` with its options and limits (`prober/`), and the async functions of `asynchronous/`, one module for each runtime's I/O traits behind its feature. Every entry point builds the internal source of its input and ends in the same procedure (`prober/procedure.rs`).
- **Input.** `input/` turns every kind of input into one positional source, `InternalSource`, and holds the probe's budget (section 3).
- **Detection.** `detect/` names the format from the bytes, with its inventory of rules, and, for a probe, runs the validation check of each candidate in its rank (section 6).
- **Walkers and codecs.** One walker per container family under `containers/`, from plan Phase 5, reads the structure and feeds each stream's header assembler (`codecs/assemble/`), which drives the codec's header parser (section 7). Matroska and WebM share a walker in `containers/matroska/`. It drives the EBML navigator, checks seek entries against the top-level walk and builds segment details, track identities and flags. The walker and the JSON reader use the same mapping from track flags to dispositions. Only the first document can supply the inventory. Its valid `Tracks` header reaches it. Every decoded extent protects its contents during index recovery, including a mislabeled cluster. Recurring copies hold their field storage failures until the walk chooses a copy. Later parts add the remaining track fields, headers, tags, chapters and attachments. Other public formats still end at detection. Repository builds also have the toy walker (section 8). The codecs' parsers come in plan Phase 4, each in a directory of its own, such as `codecs/audio/flac/`, with its mapping to the normalized fields, its findings, and its typed details in `details/`; what every codec's mapping gives lives once in `codecs/mapping/`, and the tag structures that a codec header holds, such as a Vorbis comment, in `tags/`. Until a container of the published build carries a codec, its fuzz target is the parser's caller. A walker names a stream's codec through the codec registry, `registry/`, which holds one table for each namespace of codes that a container stores, such as Matroska's `CodecID` or an ISO sample entry, and gives the code's raw identifier and the codec that it names, an unknown codec for a code in no table, or leaves the codec to the parser of the configuration that the container stores with the code where a field of it names the codec, as the audio object type does for MPEG-4 object type 0x40; a code that points to a code of another namespace, such as an ISO sample entry to its object type, carries the most support that the codec named there may have, which the walker passes to the lookup of that code; until a walker reads a code, the values' fuzz target is its caller.
- **Report.** The recording that every walk shares (`completeness/recording/`, `diagnostics/`, `error/`) builds the `MediaReport` of `model/` with its completeness, or the `Error` with what was established; `document/` and `form/` write and read their serialized form.

Shared helpers live in `utilities/`: the readers of bytes and bits, the CRC-32 checksums, exact arithmetic, text decoding, the inflater and the skip over a leading ID3v2 tag. Each module that follows a specification names it, and [`spec-map.md`](spec-map.md) maps the modules to their specifications.

```mermaid
flowchart TD
  E["Entry points<br/>entry/, prober/, asynchronous/"] --> I["Input<br/>input/: one positional source, the budget"]
  I --> D["Detection<br/>detect/: rules, validation checks"]
  D --> W["Walkers<br/>containers/, from Phase 5;<br/>the toy format in repository builds"]
  W --> A["Header assemblers and parsers<br/>codecs/"]
  W --> R["Report<br/>completeness/, diagnostics/, error/, model/"]
  A --> R
  U["utilities/: readers, checksums,<br/>text, inflate, ID3v2 skip"] -.-> D
  U -.-> W
  U -.-> A
```

## 2. Data flow

The plan's data flow (section 7.3): a caller's input becomes a source whose every read is charged to the budget; detection names the format; the container's walker walks its structure with bounded reads and, in one traversal, offers each stream's assembler the bytes that may hold its codec header; the parsers' typed outcomes and the walker's findings are normalized into the report.

```mermaid
flowchart TD
  CALLER(["Caller"]) --> ENTRY["Entry point<br/>blocking or async"]
  INPUT["File · Read + Seek · bytes · forward-only stream ·<br/>async reader · the caller's own source"] --> SRC
  ENTRY --> SRC["Source<br/>positional reads, block cache;<br/>every read charged to the shared budget"]
  SRC --> DET["Detect<br/>identified · family only · ambiguous ·<br/>hint only · insufficient data · unknown"]
  DET -->|"on a forward-only source the<br/>detection prefix stays pinned"| PROBER["Container prober<br/>walks structure with bounded reads;<br/>declares streams with properties,<br/>tags, chapters, attachments"]
  PROBER -->|"in one traversal: configuration bytes and<br/>the leading piece of every packet reached"| ASM["Header assembler<br/>one per stream; keeps what is still needed"]
  ASM -->|"bytes, context, continuation"| PARSE["Codec header parsers<br/>pure functions"]
  PARSE -->|"typed outcome"| ASM
  ASM -.->|"which streams are still waiting"| PROBER
  PROBER --> NORM["Normalize"]
  ASM --> NORM
  NORM --> REPORT(["MediaReport<br/>universal model, typed details, provenance,<br/>diagnostics, completeness"])
```

A probe follows the ordered procedure of `api.md` section 5.1: the format option, if the caller set one, decides alone; otherwise detection runs, and a probe uses the first candidate whose validation check passes, in the candidates' rank. A format that is detected but not probed yet ends the probe with `UnsupportedFormat` naming it (R20). An error keeps what was established: a partial report, or the observations of detection.

## 3. The I/O model

Every walker reads one trait, `InternalSource` (`input/internal.rs`): positional reads of a range, and the input's length where it is known (D8). Three paths lie under it (plan section 8.7):

- **Bytes in memory** are read in place (`input/memory.rs`).
- **A positional or seekable input**, a file among them, a `Read + Seek` reader, a caller's `PositionalSource` and their async forms, is read through a cache of aligned 64 KiB blocks (`input/cache.rs`, `input/blocks.rs`), so that a walk that reads a file's end, or a range twice, is served from the cache while the block that holds the range stays there. The cache holds at most eight blocks and reuses the block used least recently; the first block is required, and the others are optional memory, which gives way to a buffer that an activity requires (section 5). A range whose block was reused or given back is read and charged to the read allowance again.
- **A forward-only input**, a `Read` stream or an async reader without seeking, is read through a bounded sliding window (`input/window.rs`, D9). The bytes that detection read stay pinned for the whole probe, so the walker can read them again (plan section 8.6). A read behind the window and outside the prefix gives "range unavailable" for that range only; the walker treats the element as unreadable, records the reason, and continues (plan section 7.6).

The blocking entry points accept a caller's input by value. Internally, the block cache or window borrows that reader or positional source through its trait (`prober/blocking.rs`). This keeps a single compiled walk for each blocking adapter across caller types. Only calls to the underlying reader or source use dynamic dispatch. The borrow requires no heap allocation.

Reads follow a few rules wherever they go:

- **Exact limits.** Each read is clamped to the remaining read allowance before it is issued, so no read passes the limit by a byte (plan section 7.5).
- **The end is observed.** A source of unknown length has ended only where a read of at least one byte gave none, and the library never asks for zero bytes (`api.md` section 4.4).
- **Short reads and interruptions.** `fill!` (`input/fill.rs`) reads a whole range, asking again after a short read; `ErrorKind::Interrupted` is retried.
- **Failures.** Any other error ends the probe with `SourceFailed`, which keeps the input's error as its cause and carries what was established (R19). The one exception, which G3.6 added: where the bytes that the library holds after a failed read already decide every rule of detection, detection's outcome stands, as a validation check's would, since a check asks for no byte past one that decides it (`detection.md` section 5.1). Once a read failed, the library asks the source nothing more: detection judges its rules again over what the source holds, the blocks that its cache filled or its pinned prefix (`input/holdings.rs`), and a probe's checks read only those, ending with the failure where they need more, as the maintainer chose at the review of G3.6's items. Those blocks then hold the only copy of their bytes, so a buffer that does not fit beside them takes them back one at a time, never one that holds a byte of the read that needs it (`Sparing` in `input/budget/room.rs`), as the maintainer chose at its second review.

```mermaid
flowchart LR
  B["Bytes in memory"] --> M["Memory<br/>read in place"]
  P["File · Read + Seek ·<br/>PositionalSource · async seekable"] --> C["Block cache<br/>aligned 64 KiB blocks"]
  F["Read · async reader"] --> W["Sliding window<br/>pinned detection prefix"]
  M --> S["InternalSource<br/>positional reads, every read<br/>clamped to the read allowance"]
  C --> S
  W --> S
  S --> X["Detection and the walker"]
```

## 4. Blocking and async from one code base

The walkers, detection and the header assembler are written once, as `async` functions over `InternalSource` (D8, which G3.1 approved on the I/O spike's measurements, by an exception to one of its bars that the development log records):

- **Blocking entry points** build their source over a blocking input, whose reads never wait, and drive the whole probe with `poll_once` (`input/poll_once.rs`), the minimal executor of D8: one poll with a waker that does nothing. No runtime is involved.
- **Async entry points** build their source over the runtime's reader and await the same probe. Within one probe, a read that returned `Poll::Pending` is asked again with the same position and length (`api.md` section 9.3, "Repeated requests").
- **What waits.** `fill!` first reads what the source gives at once, as plain code, and only a read that must wait builds and awaits a future, since an await where nothing waits costs more than a walker's own work (the I/O spike's measurement, plan Phase 3, task 2).

The async surface has one module for each runtime's I/O traits, `asynchronous::tokio` and `asynchronous::futures`, behind their features; no function is generic over either runtime, and enabling both changes neither module (D15). A caller's own async source implements a trait that needs no feature.

```mermaid
flowchart TD
  BE["Blocking entry point"] --> BS["Source over a blocking input<br/>reads never wait"]
  AE["Async entry point"] --> AS["Source over the runtime's reader<br/>reads may wait"]
  BS --> P["The probe: async functions<br/>over InternalSource"]
  AS --> P
  P -->|"blocking: one poll,<br/>a waker that does nothing"| BR(["Result"])
  P -->|"async: awaited"| AR(["Result"])
```

## 5. The budget

One budget object is created for each probe and shared by every source that it reads (D16, plan section 7.5; `input/budget/`). It counts the bytes read, the working memory, the retained data, the retained payloads, the decompressed output, the work units, the companion requests and the sources opened, beside the caps on nesting depth, streams, diagnostics and per-stream header bytes. G3.3 confirmed the defaults from the toy format's measurements (`docs/design/limits.md`).

- **Limits are exact.** No counter is exceeded, by a block or by a byte, and every limit can be zero.
- **Charge before reserving.** A buffer whose size depends on the input is charged first and reserved, fallibly, only once the charge fits; its real capacity is read back and charged.
- **Growth is bounded by design.** A buffer is reserved once at a size that the input states, grows as a list of segments that never move, or charges the new allocation while the old one is still charged.
- **Optional memory gives way.** A cache's blocks beyond its first, and the text of a reason that waits for the stream inventory, give way to a buffer that an activity requires, so a larger cache never gives less than a smaller one under the same limit. Once a read of a source failed, its blocks give way one at a time, never one that holds a byte of the read that needs the room (section 3).
- **Some facts are always reportable.** A fixed-size record inside the completeness data, charged to no counter, keeps for each counter whether it was exhausted and which activity it stopped first, the first reason of each activity, and the counts of what was not kept, so an incomplete report always says why.

Exhausting a limit is not an error by itself: the probe stops the affected activity, records the counter, and returns what it has. The usage summary of every report and error gives what the budget counted (`api.md` section 6.14). The measured-peak tests run probes under an allocation-tracking allocator and hold the real peak of live heap memory within the charges plus a stated overhead.

## 6. Detection

Detection (`detect/`; `detection.md`, approved at G3.5) judges every rule of the inventory over the bytes that it holds, in passes (`detect/reading.rs`):

1. Each rule judges the bytes held from where its format starts, the input's first byte or the byte after a leading ID3v2 tag, and matches at one of four levels of confidence, rules its entry out, or waits for the length that decides it.
2. The ranges that the waiting rules lack are read through the source's own reader, within the limits; a forward-only source gives only its pinned prefix.
3. A pass that learns nothing ends detection. Each rule resumes where its last pass stopped, and a rule ruled out is never judged again, so the passes are linear in the bytes read.

The outcome is one of six: identified, family only, ambiguous, hint only, insufficient data, or unknown (`api.md` section 8). Each entry of the inventory, and each family, carries the sources of its rule in its data structure, and the crate does not compile with a rule that names none (plan section 5.5). For a probe, the candidates' validation checks (`detect/checks/`) then parse each probed format's leading structure, asking for no byte past one that decides it, and the ordered procedure (`detect/procedure.rs`) uses the first candidate that validates.

Detection and the codec readers use the same tables and formulas in `utilities/mpeg_audio` for MPEG sample and bit rates, Layer II mode restrictions, padding, frame lengths and the ADTS minimum, and in `utilities/ac3` for AC-3's syncframe sizes, the widths before `bsid` and the ranges of `bsid` (plan Phase 4, task 5), in `utilities/truehd` for TrueHD's `format_sync`, the check of an MLP sync and the nibbles that it combines (part 5b), and in `utilities/dts` for DTS's synchronization words and the sizes of its core frames and extension substreams (part 5c). Detection still needs a run of frames. A container that already supplies a boundary can pass a single header to the codec reader.

## 7. The codec header parsing contract

A codec's header can arrive as a configuration record, as length-prefixed units or as a self-framed byte stream; it can span several packets or sit at the start of a very large one (plan section 7.4, D17). So a container's walker does not parse headers itself:

- **The parser** is a pure function. It receives the codec, the representation of the bytes, the framing mode (packets that are never joined, or a byte stream joined in order), the context that the container knows, and the continuation value that it returned last. It returns an outcome, parsed, partially parsed by design or cut short, needs more bytes, no header present, or malformed, with how much of its input is finished.
- **The header assembler** of each stream (`codecs/assemble/`) holds at most the per-stream header limit, drops what the parser finished, keeps the continuation value, and calls the parser again only when the stated total arrived, a new byte arrived where none was stated, or the packet or stream ended. A packet larger than the limit is offered in pieces, and the rest of it is never read once the header is parsed. A packet that damage breaks off is offered as far as it goes, without an end, and the next one starts afresh, with only the units read whole that the codec lets stand for it.
- **One traversal feeds every stream.** The walker offers each packet that it reaches to its stream's assembler while that stream waits, so on a forward-only source a header that leaves the window was offered first.
- **The stream's header status** records how its search ended, with the reason where it fell short: the input's end, a limit by name, a range unavailable, or a source that failed.

For Opus, Vorbis, ALAC and PCM, and every later reader of one bounded record, audio or video, `codecs/reading/` adapts the record to this contract: `record.rs` holds the record and the stops of a read, and `fields.rs` the adapter and what a header gives the report, an `AudioHeader`, a `VideoHeader` or a `SubtitleHeader` through `MapHeader`, the audio header first, the video one from plan Phase 4, task 6, and the subtitle one from task 10, which also has the image header of an attached picture, `codecs/image/`, read through the adapter without a mapping of its own, since it gives an attachment's fields and no stream's; it moved out of `codecs/audio/` then, as the first video readers came to share it. The assembler retains the prefix while waiting for the next field. Once the only question is whether another byte follows, a stream parser releases completed bytes, keeps the fields in its fixed continuation and requests no specific total. It can finish at the limit on the next end signal, resume an optional suffix or reject surplus data. A short field leaves the previous fields available. When part of an optional suffix has already arrived, the parser still releases the mandatory prefix. It saves the prefix fields to resume the suffix and separately reports all complete fields for a possible cut. When a known packet length proves a surplus, the parser reports malformed syntax as soon as the decisive field arrives. Streams have no declared packet length. They keep all complete fields before a surplus byte. A short packet can still supply a prefix. Variable fields are ranges in the caller’s bounded input. The separate details builder copies a complete byte map or WAVE extension once under the retained-data limit. It needs only the dimensions of a verified Opus matrix. The AC-4 reader, whose decoder specific information can hold hundreds of presentations, keeps only what the selectable ones agree on and the byte where it stopped, `codecs/reading/span.rs`'s place of a record's bytes, and its details' builder reads the box again through that byte as a record of unknown length, so that it stops where the parser did, whatever the deliveries were (plan Phase 4, task 5, part 5d). The container supplies a sample entry’s format and separates any extension atoms. A record may also hold no header at all, as a VP8 interframe or a VP9 frame that refers to earlier frames does: the call ends the packet with `NoHeaderPresent`, keeping nothing of it, and the next packet is read from its first byte (plan Phase 4, task 6). VP8 and VP9 share one header, `codecs/video/vp_header.rs`, which reads a packet's frame by its codec's syntax or the `vpcC` box of an ISO sample entry, which both read alike. AV1's reader, `codecs/video/av1/`, walks a temporal unit's OBUs to its sequence header as the E-AC-3 and DTS walks do below, passing the OBUs before it over by their sizes; a packet that ends its search without one keeps no place in it, so that the next packet is read from its first byte, and the OBU syntax that detection reads too, its types and `leb128()`, lives in `utilities/av1/` (plan Phase 4, task 6, part 6b).

The E-AC-3 walk passes over each syncframe's audio, among the bytes that the assembler holds beyond the work allowance too, which a record counts as passed and never as examined. A packet resumes after the header whose audio it lacks, or at the next syncframe's start, by its packet offset; a call in packet mode that the allowance cut, and whose offset moved past bytes passed over, is followed at once by a call on the bytes after them, as a stream's is after the bytes it finished. A delivery that cuts a later header leaves either mode waiting at that syncframe's start, a packet by its offset there, so that more work never ends a walk that less work parsed. Bytes that a call read before it returns to a syncframe's start stay examined. A call that the allowance cut stops at the next syncframe's start only where it passed audio over, and a walked syncframe whose stated length overruns a packet's known end is malformed as soon as its fields establish that length, whatever cut the read.

Once the Opus stream counts establish the matrix extent, `HeaderParser::needs_only_length` tells the assembler that no more bytes will be examined. The parser can check all bytes held even when the work allowance is spent. The packet parser skips its paid prefix and the stream parser carries the remaining length. Both wait for every coefficient byte. H.264's record needs only the length of the bytes after it too, which it passes over and counts. A parser that holds bytes that an earlier call examined and that it passes over unexamined, as H.264's byte stream holds a parameter set while it searches for its end, and as H.264's walks hold a unit's header byte that they judged before a wait for the unit's bytes, the unit's kind kept in the continuation, states their count through `HeaderParser::held_examined`, and the assembler gives them beyond the allowance, after a packet's prefix, so that a set delivered a byte at a time needs no more work than one call (plan Phase 4, task 8, part 8a). In packet mode a new packet starts with the continuation that `HeaderParser::next_packet` gives, by default the last packet's, and H.264's walk starts afresh there, so that a parameter set that a packet's end cut holds no place in the next. For a malformed audio header, the mapping step collects warnings from the stored prefix without retaining a layout. Only the details and findings survive.

AAC and MPEG audio use the same record parser with a most-significant-bit-first reader. A short field requests its ending byte. At an optional AAC extension marker, both framing modes save the unused bits of the last byte. A stream releases the prefix. A packet keeps the prefix and saves the next byte's offset, even when its total length is unknown. The parser can skip those bytes on the next call without charging them twice. The assembler counts the available bytes and the saved bits before limiting examination. If an optional marker cannot fit, even a zero-work end signal can settle its absence. A later delivery can make the same bytes readable for the first time. The parser sees the buffered length even when the work limit restricts the slice. For PS this allows a twelve-bit availability check followed by an eleven-bit read. Only a matching identifier needs the flag. Once the first identifier matches, the parser saves its position and unused bits before reading the extension. After a cut inside the extension, a stream requests bytes relative to the released prefix and a packet requests them relative to its start. For ADTS, only a protected frame whose first two length bits are zero needs a separate check at byte five. All other frames request the complete length through byte six. Both frame readers stop before the frame payload.

The outer audio object type of an MPEG-4 configuration selects the codec and the typed details. Before that type is complete, the parser returns empty configuration details with an unknown codec. The assembler initializes the parser with the caller’s framing information so that ADTS identifies AAC even before a byte arrives. Framing alone does not count as a field. The ISO caller can finish the registry lookup within the enclosing support level and derive the codec string from the indication and outer type. A layer configuration keeps its common fields until a container can supply a frame. A partial-by-design result is final for this header.

```mermaid
flowchart LR
  W["Walker<br/>one traversal"] -->|"a piece of a packet,<br/>or of a byte stream"| A["Header assembler<br/>of the stream"]
  A -->|"bytes or length,<br/>context,<br/>continuation"| P["Codec header parser<br/>a pure function"]
  P -->|"outcome, consumption,<br/>continuation"| A
  A -->|"final outcome or<br/>a limit reached"| S["The stream's<br/>header status"]
  A -.->|"still waiting?"| W
```

## 8. Repository builds

Builds inside this repository carry a configuration flag, `cc_media_probe_repository`, set in the root `.cargo/config.toml` (plan section 7.1, option A of G1.2). It compiles what a published build leaves out: the toy format's walker and codec (`toy/`; `docs/design/toy-format.md`), which exercise the input layer, the budget, the recording and the header assembler before any real format; the tests inside `src/` that use the test kit; and the hidden entry points that integration tests and benchmarks reach (`repository_entry_points.rs`). Fuzz targets reach the private parsers through `fuzzing_entry_points/` under `cfg(fuzzing)` (D19). Code that only the toy format or fuzzing calls today is compiled for them alone until a format of the published build uses it, as the plan records for each module (section 7.2). The flag never widens the published API: from plan Phase 8, the tarball job builds the unpacked package outside the repository and makes the API comparison there (plan section 9.7).
