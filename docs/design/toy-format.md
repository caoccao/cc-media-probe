# The toy format

| | |
|---|---|
| **Status** | Written for plan Phase 3, task 5, on 2026-11-29, from the draft in sections 2 and 3 of the I/O spike's README, which G3.1 accepted on 2026-11-27 as the start of this task. The maintainer chose this document as its place the same day. Revised the same day after the review of task 5: detection by the first element's code, the stream inventory, each reason in the order recorded, the codec's three rules of section 3, a list truncated at its end, and the reserved names. Revised again the same day after its second review: what a codec call established beside its continuation, a unit of a fixed length decided by its kind byte and each byte of its length field, the range that the input ends inside, a companion cut inside its identifier, and an input that ends before the first element. Revised a third time the same day after its third review: a fixed length field asked for one byte at a time, a title whose text cannot be read kept without a value, a title reference's target checked again as read, the count rule's exception for the decoding flag, and a payload packet while parameters are pending. Revised for plan Phase 3, task 6, on 2026-11-29, which connects every input of the public API: a first element beyond a forward-only input's pinned prefix and a title reference behind its window, as the maintainer chose that day, the errors of a source that fails and of a walk stopped before the inventory, and the report's source entry and usage. Revised again the same day after the review of task 6: the least length that decides from the offset's bytes that are there, a first code that crosses the pinned prefix judged by its bytes inside, a length beyond the exact range kept in the toy format's details, the sections that the caller skipped, what a header establishes when the read of its body fails, the byte of a failure, and where a walk stopped before its inventory. Revised again the same day after the second review of task 6: no length asked of a forward-only input beyond its pinned prefix, where detection with too few bytes stopped, and the size that the reads observed kept beside a failing length query and beyond the cache's blocks. Revised for plan Phase 3, task 7, on 2026-11-29, with the budget: a read that a limit refuses, a buffer that the walk requires and that does not fit, and what the retained data cannot hold, in sections 2.4, 4 and 5, and the report's charges in section 6. Revised again the same day after the review of task 7: a thing that the walk's storage cannot hold counted beside the working memory, as the maintainer chose, each reason before its diagnostic, where a refused read stopped, a failed query of the length, and the known length settling a skipped range, in sections 2.4 and 5. Revised on 2026-11-30 after the review of G3.3: a duplicate declaration's diagnostic without its stream where the report could not keep the list of streams, in section 5. Revised again the same day after the second review of plan Phase 3, task 9: the size's diagnostic true where a limit leaves the length out of the details, in section 5, and no charge for a reason before the stream inventory, in section 6. |
| **Library** | `crates/cc-media-probe/src/toy/`, compiled only in repository builds and for fuzzing, with the hidden `Format::Toy`, `Codec::Toy` and `FormatDetails::Toy` (plan section 7.2). |
| **Test kit** | The builder `cc_media_probe_testkit::builder::toy::ToyFile`, and the fixtures in `crates/cc-media-probe-testkit/fixtures/toy/` (`test-kit.md` sections 3 and 5). |

The toy format is a tiny container format with a codec of its own, defined by this project. No published build reads it, and no tool writes it. It exists so that the input layer, the budget and the header assembler have a format to be measured and tested with, in plan Phase 3 and in every later phase. So it has each structure that those need, and nothing else: streams in both framing modes, packets, a codec header of two units in two representations, nested lists, a reference backward, a companion file, and bytes that no element owns.

## Contents

1. [Conventions](#1-conventions)
2. [The toy format](#2-the-toy-format)
3. [The toy codec](#3-the-toy-codec)
4. [Detection](#4-detection)
5. [What a report holds](#5-what-a-report-holds)
6. [Where it lives](#6-where-it-lives)

## 1. Conventions

- Every integer is unsigned and big-endian.
- An offset is absolute, counted in bytes from the file's first byte.
- A code is four bytes, written here as ASCII text, such as `STRM`.
- A length counts the bytes of a body, without the header in front of it.

## 2. The toy format

### 2.1 The file header

```text
File header, 12 bytes
  offset  length  field
  0       6       signature "CCToy" and a zero byte
  6       1       version, 1
  7       1       flags, 0: none is defined
  8       4       offset of the first element, at least 12; the bytes between are padding
```

A file of another signature or version, or whose first element's offset is below 12, is no toy file. A reader ignores the flags.

### 2.2 Elements

```text
Element
  0       4       code, four bytes
  4       4       length of the body
  8       n       body
```

The first element starts at the header's offset, and each element is followed by the next one, up to the end of the file. The elements of a list's body follow one another in the same way, up to the end of the list.

### 2.3 The codes

| Code | Body | Meaning |
|---|---|---|
| `STRM` | 7 bytes: stream number, framing (0 packet mode, 1 stream mode), representation (0 units with one-byte lengths, 1 units with two-byte lengths), codec code | Declares a stream. The codec code `TCOD` is the toy codec of section 3; any other codec is one that the toy format does not know. Another framing or representation, or another length of the body, is a bad body |
| `PACK` | Stream number, then the payload | A packet of that stream: in packet mode one packet, in stream mode the next bytes of its stream. A body without its stream number is a bad body |
| `TITL` | UTF-8 text, at most 255 bytes | A title of the file. A longer body is a bad body |
| `TREF` | 8 bytes: the offset of an earlier `TITL` element | The title that it names, once more. Another length of the body is a bad body |
| `LIST` | Elements | A list, whose elements are read as the file's are |
| `CMPN` | An identifier: 1 to 16 lowercase ASCII letters and digits, and none of the device names that Windows reserves in every folder: `con`, `prn`, `aux`, `nul`, `com1` to `com9` and `lpt1` to `lpt9` | A companion file that the file expects, `<identifier>.toyc` in the file's folder. A body of more than 255 bytes is a bad body |

Any other code is an element that this version does not know.

### 2.4 Walking a file

A walk reads the elements in file order, with an explicit stack of the lists that it is inside, never by recursion (plan section 7.6).

```mermaid
flowchart TD
  P["Next position"] --> L{"Inside a list that ends<br/>here or too soon for a header?"}
  L -->|yes| X["Leave the list"] --> P
  L -->|no| H{"Header read whole?"}
  H -->|no, the input ended| E["End: clean at the byte after<br/>the last one, truncated otherwise"]
  H -->|yes| W{"A work unit left?"}
  W -->|no| S["Stop: the work units ran out"]
  W -->|yes| O{"Body within<br/>its list?"}
  O -->|no| Y["Leave the list, damaged"] --> P
  O -->|yes| C["Act on its code, then<br/>go past its body"] --> P
```

- **A work unit per element.** An element costs one work unit once its header is read, so an allowance of exactly the elements present completes the walk.
- **The budget.** Every read is clamped to the read allowance before it is issued, and a read that the allowance or the working memory refuses ends the walk with that limit recorded against every part that the walk finds, without a diagnostic, since nothing is damaged. A buffer that the walk requires and that does not fit, once the cache gave back its optional blocks and the walk the texts of its reasons that wait for the stream inventory, the one recorded last first, ends the walk the same way with the working memory named; a buffer that a read requires is asked for again once the walk gave back such a text (`docs/design/limits.md` section 4). What the report will keep is charged to the retained data when the walk keeps it: a stream, a title or a companion that the limit cannot hold is not kept, and its part falls short with the limit named, a diagnostic is counted as not stored, and a reason as omitted from the report's list (plan section 7.5; `docs/design/limits.md` sections 3 and 4). A thing that the walk read whole but whose own storage does not fit, a segment of the walk's list or a list of the report, is counted the same way, beside the working memory, as the maintainer chose at the review of task 7, and a companion counted so still records that lookup is not enabled. Where the walk finds why a part falls short and a diagnostic of it, it records the reason first, so that a diagnostic whose storage does not fit never takes the place of the cause. A read that a limit refuses gives where reading stopped, the input's own read, which a gap before the first element can hold. A query of the input's length that fails, which the block cache asks once the allowance is used up, ends the probe with `SourceFailed`, its cause and no offset (`api.md` section 4.4), as the review of task 7 found.
- **Lists.** A list is entered while the stack is below the nesting limit, and a deeper one is skipped whole. An element whose body runs beyond its list ends the list, whose rest is skipped, and so does a rest too short for an element's header, before any read of it. An element whose body would end beyond the largest offset ends the walk's list, or the walk, the same way.
- **The end of the input.** The input ends cleanly at an element's position only where the byte before it exists. The end inside an element's header or body truncates that element, and the end inside a list truncates the innermost list that holds it too. The walk keeps each range that it moved past since it last read a header: the body of the element just handled, which it may have skipped, and each list's rest that it skipped. Where a read finds nothing, the first of those ranges whose last byte is not there, which only a read tells where the input did not deliver it, is the one that the input ends inside: an element's body truncates the element with the innermost list that holds it, even a list that the walk left at its end before the next read, and a list's rest truncates that list alone. So an element read whole is never truncated by the rest of the list around it, as the second review of task 5 found. Where every range is there, the input ends exactly at the position. A length that the source knows already, stated or observed, settles each range without a read: one that ends within it is there, and the first that ends beyond it is the one that the input ends inside, so a read allowance used up before those reads hides no truncation, as the review of task 7 found.
- **References.** A `TREF` names a title only where the walk read a `TITL` element at that offset, in the same file, before the reference, and that element's body ends before the reference starts. Anything else, title-shaped bytes inside another element's body among them, is a bad body, and nothing is read for it. The target's header is read again for the reference and checked as read, since a source can change between two reads: a header that no longer holds a `TITL` of at most 255 bytes ending before the reference is a bad body too, never a text cut to fit, as the third review of task 5 found.
- **Streams.** A stream number is declared once; a second declaration of it is ignored. A packet of a stream that no declaration names is passed over. Declarations beyond the stream limit are counted, not kept.
- **Companions.** Each identifier is expected once, in the order found. A companion's own `CMPN` elements are not followed: only the probed file names companions. A companion is a toy file walked the same way, once companion lookup ships (plan Phase 14, task 1).
- **A forward-only input** keeps detection's bytes for the walk, and a range behind its window, such as a `TREF`'s target, is unavailable: the walk goes on with the next element (D9; plan Phase 3, task 6).

## 3. The toy codec

### 3.1 Units

The codec `TCOD` carries units: a kind byte, a length field and the body. The stream declaration states its representation, which is how long the length field is: one byte, or two bytes, which holds a parameters unit of more than 127 parameters. A route of the codec's fuzz target names the representations `one_byte_lengths` and `two_byte_lengths` (`test-kit.md` section 6.1).

| Kind | Body | Meaning |
|---|---|---|
| 0 | Any | Payload, without a header |
| 1 | 6 bytes: width, height (16 bits each), parameter count, flags | The setup. A count of 0 completes the header; flag bit 0 says that the parameters cannot be read without decoding, a final partial state, whatever the count. Otherwise the count's parameters must fit a unit of the representation: at most 127 with one-byte lengths |
| 2 | The count's number of 16-bit parameters | The parameters, whose length only the setup tells: the second unit needs a fact of the first, which the continuation value keeps |

The header is a setup and, unless its count is 0 or its flag is set, the parameters unit that follows it. Any other kind, parameters before a setup, a second setup while its parameters are pending, a setup whose length is not 6, a setup without the decoding flag whose count's parameters the representation's length field cannot state, or parameters of another length than the setup's count gives are malformed. A setup with the flag is partially parsed by design whatever its count, since its parameters are never read, so 200 parameters with one-byte lengths and flag bit 0 set give `partially_parsed_by_design`, as the third review of task 5 asked the rule to say. The parser decides each as soon as those bytes are there: the kind byte; for a setup and a parameters unit, whose length the syntax fixes, also the kind byte with the packet's known length and each byte of the length field, the first that differs from the length that the unit must state; or the setup. So no limit is named for bytes that were never needed, as the second review of task 5 asked. For the same reason the parser asks for such a field one byte at a time, the smallest total that it can make progress with (plan section 7.4): with two-byte lengths, a setup's kind byte alone asks for 2 bytes, since the high byte can already rule the unit out, and only then for 3, as the third review found. A payload's length is free, so it asks for the whole field.

The parser follows the contract of plan section 7.4 (D17). It is a pure function of the stream's framing mode and representation, the packet's known length, the bytes, the continuation value and whether the packet or stream has ended. Its outcomes are named as fixtures record them: `parsed`, `partially_parsed_by_design`, `needs_more_bytes`, `no_header_present` and `malformed`, as the fixture spike named them.

### 3.2 Packet mode

- A packet that starts with a payload unit has no header, which its kind byte alone tells, where no setup is pending: the outcome is `no_header_present`. After a setup whose parameters are pending, such a packet carries none of them, and the header goes on in a later packet: the outcome is `needs_more_bytes` without a total, the packet finished and the continuation keeping the setup, as the third review of task 5 asked the contract to say.
- At a unit boundary the parser asks for the kind byte alone, since a payload unit after a setup finishes the packet, and the header continues in a later packet.
- A unit cut by its packet's end is malformed.
- The container knows each packet's length, and the parser honors it before it asks for more bytes: a setup or a parameters unit whose header and fixed length cannot fit in the rest of the packet is malformed by its kind byte, so the rest of the packet is never needed, and a packet whose length ends at a unit boundary is finished there.
- A packet that is not finished is offered again from its start, so a call that leaves it unfinished hands back the continuation that it was given, and the packet's own units are read again from its bytes. A setup that the continuation already holds is then always a second setup. What the call established, a setup that it read among it, is given beside the continuation, so that the assembler reports a header partially parsed for lack of bytes when the packet's next piece never comes (plan section 7.4, "End of input, limits"), as the maintainer chose at the second review of task 5. Every other call establishes its continuation.

### 3.3 Stream mode

- Payload units are skipped and finished, and a setup is finished once read, so the assembler drops its bytes and keeps its fact.
- The end of a delivery is not the end of the stream; the end of the input is, and running out of bytes there is never malformed.

## 4. Detection

Detection reads the file header and the first element's code, four bytes, which must be one of the six of section 2.3. The rest of that element's header is the walk's to read, as the maintainer chose at the review of task 5 on 2026-11-29.

- A read cut short by the end of the input or by a limit gives insufficient data while its bytes can still begin a toy file, with the limit named where one refused the read, and "unknown" once they rule it out: another signature byte, another version, or bytes that none of the six codes begins with.
- A file of its header alone, or whose first element lies beyond its end, is insufficient data.
- A file whose input ends after the first element's code, inside its length, is a toy file: its walk stops before the stream inventory (section 5), so the probe's error names the toy format and the truncated input.
- A toy file is identified with the confidence 100. Insufficient data gives the least length that decides: the least first element that the bytes read allow, with its code. While the header is cut, that is the offset's bytes that are there, followed by zeros, and never inside the header: 16 bytes before the offset's first byte, and 65,540 once its first two bytes are `00 01`, as the review of task 6 found 16 given there. Once the header is whole, it is the first element's offset and its code. A forward-only input asks for no length beyond its pinned prefix, which no longer input can give it: there insufficient data has no length, as the second review of task 6 found 65,540 asked of it.
- On a forward-only input, detection reads only the prefix that stays pinned for the walk, 64 KiB (plan section 8.6). A code that crosses the prefix's end is judged by its bytes inside it, as a code that the input's end cuts is, so a first byte that no known code begins with rules the format out, as the review of task 6 asked. A first element whose code lies beyond the prefix, wholly or with bytes inside it that a known code can still begin, cannot be checked there, as the maintainer chose on 2026-11-29: `detect_stream` gives insufficient data without a reason and without a length, since no longer input decides, and `probe_stream` the error of kind `FormatNotDetermined` with the toy format as a candidate `not_checkable` at the confidence 50, its cause `range_unavailable`, which the record names as the first reason of detection (`api.md` section 5.1). A seekable input reads the code.
- Bytes that rule the format out end a probe with `UnknownFormat`, with the format hint where the prober has one, and too few bytes with `FormatNotDetermined` and the reason `truncated_input`. Too few bytes, and a first code that cannot be checked, name the primary input and where reading stopped: the input's end, the position of a read that gave nothing, or the start of the range beyond the pinned prefix, so `CCTo` stops at 4, as the second review of task 6 asked.

## 5. What a report holds

**The stream inventory** (R20; plan section 8.3) is the sequence of elements, whose declarations are discovered as the walk goes, as the maintainer chose at the review of task 5 on 2026-11-29. It is reached once the walk has read the first element's header whole and charged its work unit, as FLV reaches its inventory with the header of its first tag. A walk that stops before, because the work units ran out or the input ended before that header was whole, even where the first element would start, as on a source that shrank after detection read the element's code, gives no report: the probe ends with the error of kind `NoStreamInventory`, which names the toy format and the walk's reason, with its observations, the diagnostics and the primary input's entry, its usage and its record. It also names the primary input and where reading stopped, as the maintainer chose at the review of task 6: the input's end for an input that ended inside the header, 18 for a header at 12 that the input cuts after six bytes, and the element whose work unit the limit refused.

A source that fails ends the probe with the error of kind `SourceFailed`, which keeps the input's error as its cause and the byte that the input's failed read asked for (R19; `api.md` sections 5.1 and 10.1). The block cache reads a block's rest and the window the input's next byte, so the byte can lie before the one that the walk wanted, as the review of task 6 found: a first element at 100 of an input whose reads fail from 20 on fails at 20, through every input. What it carries depends on where the probe stood, as the maintainer chose on 2026-11-29: nothing beyond the usage and a record that names detection, for a failure before detection found the toy format; the toy format and the walk's observations, for one before the inventory; and the partial report, for one after it. Every part that the walk finds then falls short with the reason `source_failed`, which names the primary input, and the entry of the primary input is `failed`. A length that the source cannot give, asked once the walk is over, fails the probe the same way, with the partial report and no byte. A title element, a title reference or a companion whose header was read whole keeps what the header establishes when the read of its body fails, a title without a value or a companion without a name, as the input's end leaves it, before the failure is recorded, as the review of task 6 asked. Every walk that reached it gives a report, which can list zero streams when the walk stopped before a declaration or the file declares none.

A walk's report maps the toy format onto the library's model, with no type of its own beyond the hidden `Format::Toy`, `Codec::Toy` and `CodecNamespace::ToyCodecCode`, as the maintainer chose on 2026-11-29, and the hidden `FormatDetails::Toy`, whose `ToyDetails` hold only the three lists of every detail, as the maintainer chose at the review of task 6:

| Element | In the report |
|---|---|
| The file | `Format::Toy`; its size where the source states its length or a read observed it, which is within the exact range; the inventory class `declared`; the primary input's entry in the source table. A length beyond 2^53 − 1 leaves the size absent, with the diagnostic `toy.size_beyond_exact_range`, and the details of the kind `toy` keep it as an exact value of the field `size` with the input `length` where the retained data and the working memory allow (R24; `api.md` section 7; `json-output.md` section 8). The diagnostic says so in words true either way, as the maintainer chose at the second review of plan Phase 3, task 9, which found it promising a length that a limit had left out of the details |
| `STRM` | A stream, in the order of the declarations. Its native identifier is the stream number in decimal. A `TCOD` stream has `Codec::Toy`, the kind video, its video information with nothing stated until its header is parsed, and the raw identifier `toy_codec_code` `54434f44`, its four bytes in hexadecimal. Any other codec is `Codec::Unknown` with its own code as that raw identifier, the kind unknown and the header state `identified`, `unknown_codec` |
| `PACK` | Passed over, at its work unit. Until the header assembler of plan Phase 3, task 16, offers the packets, a `TCOD` stream's header state is `identified`, `pending_parser`, which is final |
| `TITL`, `TREF` | One tag set of the whole file, with a tag `title` for each title element that the walk acts on, named `TITL` as the format writes it, in walk order: a `TREF` adds the text of the title that it names once more. A title's text is UTF-8, decoded by the text layer of plan Phase 3, task 12, and a leading UTF-8 byte-order mark is no part of it: the walk reads one mark, and a second is U+FEFF, as the maintainer chose at the review of task 12. Bytes that are not UTF-8 give a tag `title` without a value, never a guess and never U+FFFD, as G3.4 decided on 2026-11-30: the details of the kind `toy` keep them in `undecoded_titles`, each with the offset of the element whose tag lacks the title, a `TREF` with its own, and its bytes as stored, an undecoded text of the encoding UTF-8, in walk order, as the maintainer chose at the review of task 12, and the warning `text.not_decoded` names the element, a `TREF` with its own, as the maintainer chose at task 12. The bytes are found not UTF-8 before the tag is charged, so the warning is kept or counted, and the bytes kept, whether or not the tag fits. No option of this version would decode them, so the tags are complete; where the retained data or the working memory cannot keep the bytes or the tag, the tags lack them, and the warning's message keeps the bytes "where the limits allow". A title whose text the walk cannot read, because the input cuts it, its read fails or its body is bad, and a `TREF` whose offset the input cuts or whose read fails, that names no title, or whose title has left a forward-only input's window (D9), is a tag `title` without a value: `tags_with_key` lists it and `tag` passes over it (`api.md` section 6.9), as the maintainer chose at the third review of task 5 and, for the window, on 2026-11-29. An element that overruns its list is never acted on and gives no tag. Where the caller skipped the tags, the walk passes over both codes without reading their bodies, so neither gives a tag, a diagnostic or a reason, as the maintainer chose at the review of task 6 |
| `LIST` | Walked; nothing of its own is reported |
| `CMPN` | An external reference `expected_companion`, with the identifier and `<identifier>.toyc` as its location, or neither for a body that fails the identifier's rule, that the input cuts or whose read fails, since the header already says that the file expects a companion |

The diagnostics, each at its element's offset in the primary input, but the size's, which has none:

| Code | Severity | When |
|---|---|---|
| `toy.unknown_element` | information | An element of a code that this version does not know, passed over |
| `toy.bad_body` | warning | A body that does not have its code's form (section 2.3), or a `TREF` that names no title the walk read before it |
| `toy.element_overruns_parent` | warning | An element whose body runs beyond its list or beyond the largest offset, or a list's rest too short for a header |
| `toy.nesting_too_deep` | warning | A list beyond the nesting limit, skipped whole |
| `toy.truncated_element` | warning | The element, or the list, inside which the input ends |
| `toy.duplicate_stream` | warning | A second declaration of a stream number, ignored; its stream is the first declaration's, where the report holds it, and none where the report's list of streams was refused |
| `toy.undeclared_stream` | warning | A packet of a stream that no declaration names |
| `toy.invalid_identifier` | warning | A companion whose identifier fails the rule of section 2.3 |
| `toy.range_unavailable` | warning | A `TREF` whose title has left a forward-only input's window, at the reference; the walk goes on with the next element |
| `toy.size_beyond_exact_range` | warning | An input whose length lies beyond 2^53 − 1, which the size leaves out and the details keep where the limits allow |
| `text.not_decoded` | warning | A `TITL`, or a `TREF` that names one, whose bytes are not UTF-8; the code that every format shares (`api.md` section 11.3), with a message of the toy format's that names UTF-8 |

Beyond the diagnostics limit, a diagnostic is counted and not kept, and the limit is exhausted without a part that it stopped.

The completeness. Detection and the headers are complete, the chapters, the attachments and the timing not applicable, since the format has none. A section that the caller skipped is `not_requested` instead and holds nothing (`api.md` section 4.3), as the review of task 6 asked: the tags, the chapters, and the attachments once both the attachments and the cover art are skipped. The walk finds the streams, the titles and the companions, so a walk that leaves bytes unread falls short in discovery, the tags and the companions at once, the tags only where they were requested. Each event records its reason against each of its parts that the same cause has not struck before, so the reasons are kept in the order recorded, and the record holds each part's first, as the review of task 5 asked. A cause repeats nothing, so the reasons are at most each part's causes, whatever the input, and none is omitted:

| Event | Reason | Parts |
|---|---|---|
| The input ends inside an element or a list | `truncated_input` | Discovery, tags, companions |
| The work units run out | `limit_exhausted`, work units | Discovery, tags, companions |
| A list beyond the nesting limit is skipped | `limit_exhausted`, nesting depth | Discovery, tags, companions |
| An element overruns its list, or the largest offset | `damaged_structure` | Discovery, tags, companions |
| A `STRM` has a bad body | `damaged_structure` | Discovery |
| A `TITL` or a `TREF` has a bad body | `damaged_structure` | Tags |
| A declaration beyond the stream limit | `limit_exhausted`, streams; the declaration counted as omitted | Discovery |
| A `TREF` whose title has left a forward-only input's window | `range_unavailable` | Tags |
| The input fails with an I/O error | `source_failed`, of the primary input | Discovery, tags, companions |
| The read limit or the working memory refuses a read | `limit_exhausted`, that limit | Discovery, tags, companions |
| A buffer that the walk requires does not fit | `limit_exhausted`, working memory; the stream, diagnostic or companion that it would have held counted as omitted | Discovery, tags, companions |
| A declaration that the retained data cannot hold | `limit_exhausted`, retained data; the declaration counted as omitted | Discovery |
| A title that the retained data cannot hold | `limit_exhausted`, retained data | Tags |
| An expected companion that the retained data cannot hold | `limit_exhausted`, retained data; the reference counted as omitted | Companions |
| The first `CMPN`, whatever its body | `companions_not_enabled` | Companions |

The companions are `not_enabled` as soon as the file expects one, since lookup ships in Phase 14, with the reason `companions_not_enabled` recorded where the walk found its first companion: a reason recorded before it stays the first reason of the companions, and a companion whose body the input cuts records it before `truncated_input`. Otherwise they are `cut_short` with the walk's reason when the walk fell short, and `not_applicable` when it read every element. The record pairs each limit with the first part that it stopped, discovery before the tags and the companions.

## 6. Where it lives

- **The library,** in `src/toy/`: the format's constants, headers and companion names; the codec's parser; detection; the walker, written once as `async` code over the internal source of `src/input/` (D8); the mapping onto the report; and the probe with its endings. What the walk records of its parts, its diagnostics and the endings are those that every format's walk shares, in `src/completeness/recording/`, `src/diagnostics/` and `src/error/`, with the sections that the caller asked for in `src/prober/`, as the maintainer chose at plan Phase 3, task 13: the toy format states only its own parts, the statuses of its sections and timing where nothing cut them short, and the kinds of its diagnostics with their codes and messages. `fuzzing_entry_points::toy` and `toy_codec` reach the walker and the parser over bytes in memory, the input encodings of `test-kit.md` section 6.2; the toy target's outcome is `report`, `no_stream_inventory`, or detection's. Every input of the public API reaches the walker through a prober with the toy format, which the repository-only `with_toy_format` and `fuzzing_entry_points::prober` give: `src/prober/inputs.rs` builds each input's internal source, the block cache or the forward-only window of `src/input/`, and `src/prober/procedure.rs` drives the probe, polled once for a blocking input and awaited for an async one.
- **The report's size.** Bytes in memory and a file know their length, a seekable reader's is a seek to its end, and a caller's source states it through `length()`. Where none is stated, as for a caller's source of unknown length and every forward-only input, the length is the position at which a read gave nothing after the byte before it was delivered, and none where no read observed the end so, as after a read that gave nothing beyond a gap (`api.md` section 4.4), as the review of task 6 found every such size left out. The block cache keeps where its furthest delivery ended apart from its blocks, so that the byte before the end stays known after its block was reused, and a length query that fails leaves the size that the reads observed in the partial report beside the query's error, as the second review of task 6 found.
- **The report's source entry and usage.** The primary input's entry has the bytes that the input delivered and, for a file that the library opened itself, its path; the usage counts those bytes and the path's charge to retained data, the strings that keep it (plan section 7.5). Bytes in memory count each copy that the walk makes, and a reader each byte that its block cache or window took in. The retained data charges each entry of the report at the stated charge of its kind beside its strings' lengths: a stream with its native identifier and its raw codec identifier, the tag set of the file with its first title, a title with its name as written and as bytes and its text, a companion's reference with its identifier and its location, a diagnostic with its code and its message, and a reason of the report's list (`docs/design/limits.md` section 3). A reason recorded before the stream inventory is charged nothing, since the walk then ends with an error, which keeps no list, as the second review of plan Phase 3, task 9, found such a reason crowding out the error's diagnostic. The peak working memory is that of the block cache's blocks, the window's prefix, ring and chunk, and the walk's own growing lists.
- **The test kit,** `builder::toy`: `ToyFile` and `ToyElement` compute every length and the first element's offset, and a title reference's offset from the label of its title, each with an override that writes a wrong value on purpose; `ToyElement::nested_lists` writes lists nested to any depth with a loop, and refuses a depth whose headers and innermost element no 32-bit length holds before it writes them; `toy_unit` and its helpers write the codec's units.
- **What later tasks add.** Task 6 of plan Phase 3 connected every input of the public API to the walker on 2026-11-29. Task 7 clamped the reads to the read limit and charged the working memory and the rest of the retained data the same day. Task 13 moved the recording of the parts and the diagnostics into the shared modules on 2026-12-01, the diagnostics naming the primary input, the one source that the walk reads, with the working memory and the reports as before, as the maintainer chose at the task's review; each event that ends the walk records its cause as the stop, which the error of a walk stopped before the stream inventory names. Task 16 offers the packets to the header assembler, so that a `TCOD` stream's header is parsed. Phase 14, task 1, requests the companions.
