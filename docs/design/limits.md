# Limits: the budget and the default of each counter

| | |
|---|---|
| **Status** | Approved at G3.3 on 2026-11-30 for revision 93 at `769c2eb`, and kept as the budget's design document. Written as the gate's proposal on 2026-11-29 in plan Phase 3, task 7, at revision 92 of the plan, with the budget that the task built, and revised the same day at revision 93 after the maintainer's review of the task, which found thirteen issues. The maintainer made four choices before the task, the same day: a stated charge for each kind of entry, the counters without a consumer joining the budget with their first one, the measurements in a disposable spike beside a permanent test of the measured peak, and this document. At the review the maintainer chose to count an item that the working memory keeps from being stored (section 3). At the gate the maintainer approved every default of section 8, the retained data kept at 16 MiB; the spike was deleted with the record of the gate, and the gate's review found one issue for G3.6, a diagnostic that named a stream of a list that the allocator refused, fixed the same day (section 3). The maintainer's second review of plan Phase 3, task 9, the same day, found a reason before the stream inventory charged for a report that the probe never returns, fixed then (section 3). Revised for plan Phase 3, task 14, on 2026-12-01, with the inflater: the decompressed output that it charges and its state and window (sections 2 and 4). Revised the same day after the maintainer's review of that task, which found nine issues: the reasons of streams beyond the first of each cause stored apart in the working memory, the reasons of a list of streams that the report cannot keep forgotten and counted, as the maintainer chose then (section 3); the inflater's header checked before its window, and a stream that ends at the limit exactly (sections 2 and 4); and the measured peak's files of compressed elements (section 6). Revised the same day after the maintainer's second review of that task, which found twelve issues: an inflate at its limit that asks the decompressor again with no input, as the maintainer chose then (section 2); the reason of a stream recorded once by its caller and one before the stream inventory against its part alone, as the maintainer chose then, the toy's ending before the inventory without the `zlib` feature, and the measured figures of the first review corrected (section 3); and what the probes of the compressed files hold (section 6). Revised the same day after the maintainer's third review of that task, which found six issues: the decompressed output named among the counters that the toy charges (section 1); a work unit for each compressed declaration and an inflate's input read in pieces of at most the output allowed, as the maintainer chose then (section 2); a reason of a stream before the inventory that keeps its stream until a record of a walk stopped there, as the maintainer chose then, a reason of a further stream that the retained data refuses counted without a segment, and one compared with none of those stored (section 3). Revised the same day after the maintainer's approval of revision 114, which found one issue: the reasons of further streams before the inventory stored apart too, and listed or counted once the walk reaches it (section 3). Revised the same day after the maintainer's review of revision 115, which found eight issues, two of them here: the reasons of further streams that the report omits giving up their segments at the stream inventory, and the texts that wait apart taken back through a cursor (sections 3, 4 and 9). |
| **Decides** | The default of every counter of plan section 7.5, at G3.3 (D16). |
| **Evidence** | The spike `spikes/limits/`, which measured the toy walker and was deleted at G3.3, in the repository's history at `769c2eb`, and the library's tests of the budget (section 7). |
| **Plan** | Sections [7.5](../plans/plan-init-project.md#75-budgets-and-limits) and [9.4](../plans/plan-init-project.md#94-resource-gates), and Phase 3, tasks 7 and 8. |

## Contents

1. [What G3.3 decides](#1-what-g33-decides)
2. [What charges each counter](#2-what-charges-each-counter)
3. [Retained data](#3-retained-data)
4. [Working memory](#4-working-memory)
5. [The read allowance and the end of the input](#5-the-read-allowance-and-the-end-of-the-input)
6. [The measured peak](#6-the-measured-peak)
7. [Measurements of the toy walker](#7-measurements-of-the-toy-walker)
8. [The proposed defaults](#8-the-proposed-defaults)
9. [Choices made without asking](#9-choices-made-without-asking)

## 1. What G3.3 decides

G3.3 confirms the default of every counter in plan section 7.5 from measurements on the toy format. It did so on 2026-11-30, with every default as section 8 proposes it. G8.1 reviews them against three real container families, and G10.1 sets the transport-stream scan windows. Once a default has shipped, a later release raises it only in a minor release and lowers it only to fix a security problem (`stability.md` section 4.3).

At G3.3 the toy format exercised the seven counters that its walk charged: the bytes read, the working memory, the retained data, the work units, the nesting depth, the streams and the diagnostics. Task 14 added the decompressed output, which the toy walker's compressed declarations charge since 2026-12-01, as the third review of that task found this section still listing it among the others. The others have no consumer before a later task (section 2). Their defaults are approved too; what waits for the task that first charges each is its measurement, which tests the approved default and does not reopen the gate, as the review of plan Phase 3, task 9, asked this section to say instead of two answers.

## 2. What charges each counter

As the maintainer chose before task 7, a counter's charge joins the budget with its first consumer, since warnings are denied and code that nothing calls fails the build. A counter without one reports 0 in the usage until then.

| Counter | Charged now by | First consumer of the rest |
|---|---|---|
| Bytes read | Every read of every input, clamped to the allowance before it is issued (section 5) | Each companion, Phase 14, task 1 |
| Working memory | The block cache's blocks, the window's prefix, ring and chunk, the walk's growing tables, and the inflater's state and window (section 4) | The header assemblers, task 16 |
| Per-stream header bytes | Nothing | The header assembler, task 16 |
| Retained data | The primary input's path and every entry that a toy report keeps (section 3) | Each phase's own entries |
| Retained payloads | Nothing | The first format that keeps attachment data |
| Decompressed output | Every byte that an inflate writes, held to the limit before it is written (below) | Each format that inflates, Phases 5 and 6 |
| Work units | One for each element of a toy file, and one for each declaration of compressed declarations, as the maintainer chose at the third review of task 14 | Each format's walker and codec parser |
| Nesting depth | The stack of open lists | Each format's walker |
| Streams | The stream declarations kept | Each format |
| Diagnostics | The diagnostics kept | Each format |
| Companion requests, sources opened | Nothing | Companion lookup, Phase 14, task 1 |

The decompressed output joined the budget with the inflater of task 14, on 2026-12-01, whose first caller is the toy walker's compressed declarations (`docs/design/toy-format.md` section 2.4). Each step of an inflate writes at most the output that the limit still allows, which `miniz_oxide`'s `decompress_with_limit` takes as its `out_max`, so no inflate passes the limit by a byte. Where the limit leaves no room and output remains, the step writes nothing, the counter is exhausted, and the activity that needed the output falls short with the limit named; a stream that ends with no more output completes, so an allowance of exactly the output present completes it. Where no output is allowed, `miniz_oxide` says that output remains both where its state holds output to write and where it took every byte of its input and only needs more, as its source states. Such a step asks it again, with no input and none to follow: it then says that output remains only where its state holds output to write, a literal or a match decoded or a stored block whose bytes are not all written, and that it cannot go on where it needs input, which it never overrides, and the question takes no byte and changes nothing of its state. Output that remains meets the limit, and a stream that needs input asks for the next bytes, so nothing is decompressed beyond the limit, as the maintainer chose at the second review of task 14. The walker reads an inflate's input in pieces of at most the output that the limit still allows, and at least the bytes that the inflater needs next, so that the bytes read past the limit are fewer than the output that it allowed, and none where it allows none, as the maintainer chose at the third review of task 14, which read a piece of 255 bytes, read where 7 told that output remained, take the read limit's last bytes from the title after the element. The review of task 14 read a stream of empty stored blocks over two pieces, which ended at the limit exactly, name the limit; its second review read a step that took the last byte of its input with output to write ask for more, which left the limit unnamed where the input ended there and, where a stored block's header ended a piece, read the next piece past the read limit and lost the title after it.

## 3. Retained data

**A stated charge for each kind of entry.** A report's entries are charged at a stated charge of their kind, beside the capacity of each string and byte buffer that they own, as the maintainer chose before task 7. The golden tests compare the retained data as semantic, on three platforms and two compilers, while the Rust Reference says of the default representation that "type layout can be changed with each compilation". A charge of `size_of` would therefore differ between builds. Each stated charge is at least the size of its type on a 64-bit target with `serde`, which makes some types larger, rounded up to a multiple of 64 bytes. A test of the library checks both, so the limit still bounds the memory that the report holds. A phase that grows a type past its charge raises the charge, and the retained data of every report that keeps it changes with it.

| Entry | Size on a 64-bit target | Stated charge |
|---|---|---|
| `Stream` | 3,304 bytes with `serde`, 3,240 without | 3,328 |
| `RawCodecIdentifier` | 48 | 64 |
| `TagSet` | 192 | 192 |
| `Tag` | 256 | 256 |
| `ExternalReference` | 168 | 192 |
| `Diagnostic` | 128 | 128 |
| `PartReason`, a reason of the report's list | 152 | 192 |
| `ExactValue` | 168 | 192 |
| `ExactInput` | 48 | 64 |
| `UndecodedText`, a text that the probe could not decode, since plan Phase 3, task 12, beside the locator that its format pairs it with: the toy format's `ToyUndecodedTitle`, with the offset of its element, is 104 bytes since the review of that task | 72 | 128 |

**Strings at their length.** Every string that a report keeps is held at exactly its length, so that its capacity is its length: hexadecimal and decimal text are reserved at their lengths, a companion's location is built in place, and a title's text is decoded twice, once to measure it and once to write it, so that it is reserved at its decoded length (plan Phase 3, task 12); bytes that do not decode are kept at their own length with their undecoded text's charge. The primary input's path is charged at its strings' lengths, as before (plan section 7.5, "Paths"). Its entry is part of the report's fixed-size base, as the record is, and is not charged.

**When a charge is taken.** The walk charges what the report will keep when it keeps it, so the limit stops the part that the thing belongs to at the moment the walk finds it:

- a stream that the limit cannot hold is counted as a declaration not kept, and discovery falls short;
- a title is not kept, and the tags fall short;
- an expected companion is counted as a reference not kept, and the companions fall short;
- a diagnostic is counted as not stored, and no part is stopped;
- a reason is counted as omitted from the report's list, while the record keeps each part's first reason, and the limit that refused it, the retained data or the working memory where the allocator refused its text, is marked exhausted as the omission becomes final, as the third review of task 13 asked, which read a record built without the report count a reason beside no limit exhausted. A reason is charged at its entry and at the length of its detail, which the record's first reason drops, and a cause is recorded against a part once whatever its detail, as the review of task 13 asked. The text is copied only once its charge fits, so a reason that the list cannot keep holds none, and the list takes over each text that it keeps rather than a copy, as the second review of task 13 asked, which read a text of 256 KiB recorded against three parts held three times beside no charge, 787,072 bytes, and 524,440 bytes more allocated at the peak of building the list. Each stream's reason is a cause of its own, so the recorder's own list, which holds each part's causes, a number that no input moves, keeps only the first reason of each cause; the reasons of further streams are stored apart, before the stream inventory as past it (below), in segments of the working memory (section 4), each with its place among the others, so that the report's list keeps the order recorded, and one whose segment does not fit is counted as omitted, with the working memory exhausted and the walk going on, as the maintainer chose at the review of task 14, which measured the reasons of 256 streams held uncharged beside the report's list, a peak 71,160 bytes above the charged memory and 5,624 beyond the measured peak's overhead (section 6). A reason so counted is no longer known, so a walk records each stream's reason once, as the stream's header state takes it, as the maintainer chose at the second review of task 14, which read the streams 0, 1 and 1 recorded under no working memory count two reasons omitted. A reason of a further stream is therefore compared with none of those stored, which the third review of task 14 measured at 81 milliseconds for 4,096 streams against 6 for 1,024; and one that the retained data cannot list is counted at once, without a segment, beside the retained data alone, as that review asked, which read it mark the working memory exhausted too;
- a path is left out of its entry, and no part is stopped. The path is measured before its portable form is built, so a path that the limit cannot hold is never built, and the form moves into the one entry that the probe's ending builds.

An error before the stream inventory keeps only the fixed-size record, which holds each part's first reason, so its reasons are neither charged nor counted: the review of task 7 read 576 bytes charged for three reasons that no list kept, and, without retained data, the limit exhausted and the three counted. A reason recorded before the inventory is not charged even for a while: the second review of task 9 found the reason of a file cut inside its first element's header charged before the error's diagnostic, which a limit of 191 bytes kept and one of 192 left out. It waits uncharged, and a walk that goes on to reach the inventory charges it then, in the order recorded, as the review of task 13 asked, which read such a reason left out of the report beside its first reason and no reason counted; in the toy walk only the end of the input, a limit, a failing source or, without the `zlib` feature, a first element of compressed declarations, whose disabled feature ends the probe with the error of kind `FeatureDisabled` (`docs/design/toy-format.md` section 5), records a reason before the inventory, each of which ends it, as the second review of task 14 found this list lacking the last. A reason that names a stream before the inventory keeps its stream, as the maintainer chose at the third review of task 14. The first of each part and cause stays in the recorder's own list, and the others wait apart in segments of the working memory, as past the inventory, each with its text waiting as the first's does, as the maintainer's approval of plan revision 114 asked, which read two streams' reasons of one cause recorded before the inventory leave the second out of a report that listed both streams, beside no reason counted, which reading refuses. A walk that goes on to reach the inventory lists each with its stream within the retained data, in the order recorded, those stored apart at their places, and counts each that a limit refused, among them one whose segment the working memory could not hold, beside the working memory. Those that the list omits give up their segments then, and those that it keeps move toward the store's start, so that the store holds what it would hold had each been recorded past the inventory, as the review of plan revision 115 asked, which read two reasons that the report omitted hold 12,384 bytes of a working memory of 13,000, which a buffer of 2,048 bytes that the walk required then needed. A list of streams that the report cannot keep forgets them. The record of a walk stopped before the inventory names no stream, since its observations hold none, and that walk frees the reasons stored apart and counts none, its error keeping the fixed-size record alone; once it ended, it stores no further stream's reason. The second review of that task read the error of a walk stopped there name a stream that its observations lack, and the third a report keep such a reason, recorded without its stream, beside a refused list of streams and headers complete, both of which reading refuses. The cause that ended a walk is kept apart from its reasons, and the error of a walk stopped before the inventory names it. The cause holds no detail, as an error keeps its reason at a fixed size (plan section 7.5). The text of a reason that waits is held in the walk's working memory, which the walk's reaching the inventory hands over to the retained data, checked first, and which a walk that ends before the inventory frees as it ends, holding none of the reasons recorded then or after, since its error keeps no list, as the third review of task 13 asked, which read a stop that held a text of 900 bytes for each of three parts leave a diagnostic of its error out of a working memory of 3,000 bytes. The second review of task 13 asked for the text to be held so, which read the error of a walk stopped before the inventory carry a text of 256 KiB beside a retained data of 0. A text that waits is optional memory (plan section 7.5, "Optional memory gives way"), as the fourth review of task 13 asked. A text that does not fit takes back the sources' optional blocks first, as a buffer that the walk requires does, so that a larger cache never keeps less: that review read a cache of two blocks of 64 bytes leave out a text of 9 bytes under a working memory of 128 bytes, which a cache of one block kept. A text that does not fit even then is left out, with the limit exhausted and no part stopped, as a path is, and the reason waits without it; it never takes the place of a text that waits already. And a buffer that the walk requires, its own or one that a read requires, takes back the texts that wait once the sources gave back their blocks, the one recorded last first, whichever list holds its reason, and only as many as it needs, each left out so with the working memory exhausted (section 4), the reasons stored apart passed once through a cursor, as the review of plan revision 115 asked, which read 4,097 texts taken back in 4.4 milliseconds against 0.4 for 1,025 in the debug build: that review read a reason that the walk went on after, whose text of 900 bytes stood for each of three parts, leave a diagnostic out of a working memory of 3,000 bytes and end the walk, where an empty detail went on.

**The walk's storage.** What the walk keeps for the report is held on the way in its own segments of working memory (section 4). Where a segment does not fit, the walk ends with the working memory named, and the item that it would have held is counted as the retained data's limit would count it: a stream as a declaration not kept, a diagnostic as not stored, a companion as a reference not kept, and a title is not kept, as the maintainer chose at the review of task 7, which read a stream, a diagnostic and a companion read whole and dropped uncounted. The strict reader accepts the working memory beside each omitted count where it accepts the retained data (`api.md` section 5.3; `json-output.md` section 7.2). A companion that the set of identifiers cannot grow to hold was looked up first, so it is new and counted, and the companions keep the reason that lookup is not enabled. Where the walk records why a part falls short and a diagnostic of it, it records the reason first, so that a diagnostic that does not fit never takes the place of the cause that the walk observed.

The report is built at the end, and each text hands over its allocation rather than being copied (plan section 7.5, "Changing owner"). Each of the report's lists is reserved fallibly at exactly the number of its entries, since the walk's lists know theirs, with room beyond them that the allocator hands out charged to the retained data. A list collected from an iterator would reserve room for four entries at the least, and the review of task 7 measured 608 bytes of storage held for one reason charged at 192. A list that the allocator refuses is not kept: its entries' charges are returned, they are counted as above, and the part that they belong to falls short with the working memory named, as plan section 7.5 asks of a reservation refused after its charge fit. A diagnostic names a stream only where its outcome holds it, as every stream index must (`json-output.md` section 10): where the list of streams is refused, a diagnostic of one of them keeps its source and its offset without the stream. G3.3's review found a duplicate declaration's diagnostic naming the stream 0 of such a report, which the strict reader refused. A reason of one of them cannot stay without its stream, since a report of no streams has complete headers, which no reason of the headers may stand beside, so it is forgotten, its charge returned with its text, and counted among the omitted reasons, beside the limit that refused the list, as the maintainer chose at the review of task 14, which read the reason of the stream 0 of such a report; a limit that such a reason paired with a part stands against the part of the next reason that names it, or against none. An error's observations hold no stream, so their diagnostics name none. The recorder releases the reasons of streams that it stored apart once the report's list took them, so the walk's storage is released after the completeness is built.

**The cross-check.** The golden tests recompute every case's retained data from the report's public accessors with their own copy of the stated charges, and fail where it differs from the usage (plan section 9.4). A change to a charge that the copy does not share fails there.

## 4. Working memory

Every buffer of the probe is charged before it is reserved, and its real capacity is read back, as the standard library promises only a capacity of at least what was asked: `with_capacity` "is allowed to allocate for more elements than `capacity`". The three growth cases of plan section 7.5 cover each growing buffer:

| Buffer | Case | Required or optional |
|---|---|---|
| A cache block of 64 KiB | Size known first | The first required, the rest optional |
| The window's pinned prefix of 64 KiB | Size known first, at detection's first read | Required |
| The window's ring of 1 MiB and its chunk of 64 KiB | Size known first, at the walk's first read past the prefix | Required, the ring freed where the chunk does not fit |
| The walk's lists of streams, titles, title elements, companions and diagnostics | Fixed-size segments of 64 items | Required |
| The stack of open lists and the cursor's skipped ranges | Contiguous, both capacities charged while one grows | Required |
| The set of companion identifiers | Contiguous, both tables charged while one grows | Required |
| The text of a reason that waits for the stream inventory | Size known first | Optional, after the cache's blocks: it takes them back where it does not fit, and a required buffer takes it back, the one recorded last first; a text left out marks the limit exhausted (section 3) |
| The inflater's state, 10,504 bytes on a 64-bit target, the one item of a list | Size known first | Required |
| The inflater's window, of the size that the zlib stream's header states: 2 to the power of `CINFO` plus 8, from 256 bytes to 32 KiB (RFC 1950 section 2.2) | Size known first, at the stream's two header bytes, which are checked before it is reserved, so that a header of no stream costs no memory, as the review of task 14 asked | Required |
| The recorder's reasons of streams beyond the first of each cause, before the stream inventory and past it | Fixed-size segments of 64 items | Neither: a reason whose segment does not fit is counted as omitted, once the walk reaches the inventory where it came before, the working memory exhausted, and the walk goes on; at the inventory, those that the report omits give up their segments, those that it keeps moving toward the start, and a segment left empty is released, the list of segments too once none is left (section 3) |

A diagnostic that the walk keeps names its offset and its stream, and the list that keeps it names the source of all its findings, as every format's walk keeps them since plan Phase 3, task 13 (`diagnostics::Findings`): 40 bytes on a 64-bit target, as the toy walker's own finding was. Task 13 had first given each finding its source, 8 bytes more, which made a segment of 64 findings 512 bytes larger and the peaks of three toy fixtures 512 bytes higher; its review read a toy probe complete under a working memory of 3,000 bytes turn partial, with its one diagnostic counted and not kept, and the maintainer chose a source for each list instead. A test of the library measures the finding, and another probes that file under that limit.

A contiguous buffer grows into a new one, reserved apart from the old and charged at its real capacity, and its items move over before the old one is freed. So a real capacity that the limit cannot hold is dropped with its charge and leaves the old buffer as it was: the review of task 7 found the old buffer grown in place before its capacity was checked, so a refused growth left room that no charge covered.

The cache's list of blocks is a fixed array of at most 8 slots inside the cache, so it is no allocation. A list reserved at the cache's capacity would charge a larger cache more than a smaller one, and the tests found that it then read less under the same limit. The ring holds the window, or a chunk where a chunk is larger, since the oldest bytes make room before a chunk joins it.

```mermaid
flowchart TD
  C["Charge the buffer's bytes"] --> F{"Within the working memory?"}
  F -->|yes| R["Reserve it, fallibly, and read back its capacity"]
  R --> A{"Did the allocator give it, within the limit?"}
  A -->|yes| K["Correct the charge to the capacity, keep the buffer"]
  A -->|"no: return the charge"| B
  F -->|no| B{"Which buffer?"}
  B -->|"a cache block beyond the first"| O["Take no block, mark nothing:<br/>reuse the block used least recently"]
  B -->|"a reason's text that waits<br/>for the stream inventory"| G{"Can a source give back optional blocks?"}
  B -->|"a required buffer"| H{"Can a source give back optional blocks?"}
  G -->|"yes: give them back, mark nothing"| C
  G -->|no| T["Leave the text out, mark the working memory<br/>exhausted, stop nothing: the reason waits without it"]
  H -->|"yes: give them back, mark nothing"| C
  H -->|no| W{"Does a reason's text wait<br/>for the stream inventory?"}
  W -->|"yes: give back the one recorded last,<br/>mark the working memory exhausted"| C
  W -->|no| E["Name the working memory,<br/>mark it exhausted, stop the activity"]
```

A buffer that the walk requires and that does not fit, once the sources gave back their optional blocks and the walk the texts that wait, ends the walk, with every part that the walk finds short for the working memory. A buffer that a read requires, which the source refuses before it reads, is asked for again once the walk gave back a text, so the read reads what the refused one would have. Each source returns every charge by the end of the probe, however it ends, which the tests check for each ending.

## 5. The read allowance and the end of the input

Every physical read is clamped to the remaining allowance before it is issued, and a read that the allowance clamps to nothing is not issued. The rule holds for bytes in memory, which count each copy, for the block cache's read of a block, and for the window's read of its prefix and its chunks. A read that the limit refuses gives the walker or detection the limit as its reason:

- detection gives insufficient data with the limit named, and a probe ends with `FormatNotDetermined` and the limit as detection's first stopped;
- the walk records the limit against every part that it finds, without a diagnostic, since nothing is damaged.

A refused read gives where reading stopped: the position that the input's read would have asked for, which the block cache aligns and the window makes at its next byte. With the first element at 100 and an allowance of 20, both readers stop at 20, inside the gap, which the error gives as its offset; the review of task 7 read 100 there.

The end of the input is observed, never assumed. Bytes in memory know their length, so a read at the end gives the end whatever the allowance. A seekable reader and a caller's source state their length: once the allowance is used up, the cache asks the length, once for the probe, and a read at or past it gives the end. A query that fails then fails the read, and the probe ends with `SourceFailed`, its cause and no byte offset (`api.md` section 4.4): the review of task 7 read `FormatNotDetermined` and `NoStreamInventory` there, without the cause, since detection and a walk that stops before its inventory never asked the length again. A length that the source knows already, stated or observed, settles where the input ended past the ranges that the walk skipped without a read, since every byte before it is there: the review read a list's truncation lost where the allowance ran out before the read of a skipped range's last byte. An input that states no length, a forward-only input or a caller's source of unknown length, needs one byte of allowance beyond its last byte to observe its end. Under a limit of exactly its length, the probe is cut short with the limit named, and its size is absent. The tests probe inputs of N − 1, N and N + 1 bytes under a limit of N: the case of N − 1 is complete, and the cases of N and N + 1 give the same report with the limit named (plan section 7.5, "End of input").

## 6. The measured peak

The test binary `measured_peak` runs toy probes under `peak_alloc`, the allocation-tracking allocator that G1.3 approved, without a test harness, whose threads would allocate beside its probes. It probes a crowded file and a file spread over many cache blocks, through bytes, a seekable reader and a forward-only reader, under the default limits and under tight ones. Since the review of task 14 it also probes two files of compressed elements, in every build, the library's own tests with and without the `zlib` feature among them: 256 streams whose packets are compressed, under both, and compressed declarations of 256 streams through a forward-only reader. Without the feature, the first holds a reason of each stream, which the review measured at a peak 71,160 bytes above the charged memory, 5,624 beyond the overhead, while the recorder held them uncharged; with it, the second holds the inflater's state and window. For each probe, the real peak of live heap memory stays within the peak working memory and the retained data that the usage gives, and within the limits together, plus a stated fixed overhead of 64 KiB. The overhead covers what a probe allocates outside the budget's account, each part bounded by a constant that no input or limit moves: the record and the list of reasons under construction, and the error's own box.

Each probe also states the work that it must have done: a report of the titles and the work units stated, or a record that names the limit that stopped it. An upper bound alone holds for a probe that does nothing, and the review of task 7 found every case passing with the toy format left out. The probes of the compressed files state what their reports hold too: with the feature, the streams and the output inflated, 256 streams and 1,792 bytes from the compressed declarations; without it, the reason of each stream's headers, 256 of them and 5 under the tight limits, and discovery's reason of the disabled feature for the compressed declarations, which it passes over unread. The second review of task 14 asked for these, which read the probes pass in both builds with the compressed packets declared plain and the compressed declarations replaced by an element of an unknown code.

In every probe of the crowded and the spread files the measured peak stayed below the charged peak and the retained data together, without the overhead, since the stated charges round sizes up and the two peaks do not coincide; so did the compressed files under the default limits, in both builds. The file of compressed packets under the tight limits passed them, within the overhead, by 1,216 bytes with the `zlib` feature and 1,016 without, what the record and the reasons that the recorder holds uncharged take where the retained data keeps little.

## 7. Measurements of the toy walker

The spike measured, in a release build with one codegen unit, on an Apple M4 Max at a load average of 21 to 28, on 2026-11-29, after the review of task 7. The median of five runs is given, with the usage and the real heap peak of one more run:

- **packets:** a stream and 1,999,999 packets;
- **unknown:** a stream and 1,999,999 elements of an unknown code;
- **titles:** 2,000,000 titles of one letter;
- **references:** 1,000,000 titles of one letter and 1,000,000 references to the last of them, which the review of task 7 asked for, since each reference looks the title up among every title element before it;
- **crowded:** 256 streams, 5,000 titles, companions and unknown elements, and a title at the default nesting limit;
- **spread:** a title, a packet of 1,000,000 bytes, a title and a reference to the first.

Under the default limits:

| File | Bytes | Input | Median time (ms) | ns per work unit | Bytes read | Peak working memory | Retained data | Work units | Heap peak | Exhausted |
| packets | 18000018 | bytes | 23.66 | 11.8 | 18000022 | 576 | 3401 | 2000000 | 3713 |  |
| packets | 18000018 | reader | 42.05 | 21.0 | 18000018 | 524864 | 3401 | 2000000 | 524864 |  |
| packets | 18000018 | stream | 41.21 | 20.6 | 18000018 | 1180224 | 3401 | 2000000 | 1180224 |  |
| unknown | 16000019 | bytes | 24.62 | 12.3 | 16000023 | 41920 | 215401 | 2000000 | 257057 | diagnostics |
| unknown | 16000019 | reader | 33.27 | 16.6 | 16000019 | 566208 | 215401 | 2000000 | 566208 | diagnostics |
| unknown | 16000019 | stream | 29.21 | 14.6 | 16000019 | 1221568 | 215401 | 2000000 | 1221568 | diagnostics |
| titles | 18000012 | bytes | 45.60 | 22.8 | 18000016 | 18331808 | 16777077 | 2000000 | 35109141 | retained_data |
| titles | 18000012 | reader | 60.79 | 30.4 | 18000012 | 18856096 | 16777077 | 2000000 | 35109141 | retained_data |
| titles | 18000012 | stream | 57.90 | 28.9 | 18000012 | 19511456 | 16777077 | 2000000 | 35109141 | retained_data |
| references | 25000012 | bytes | 62.08 | 31.0 | 34000016 | 9938592 | 16777077 | 2000000 | 26715925 | retained_data |
| references | 25000012 | reader | 79.36 | 39.7 | 25000012 | 10462880 | 16777077 | 2000000 | 26715925 | retained_data |
| references | 25000012 | stream | 76.12 | 38.1 | 25000012 | 11118240 | 16777077 | 2000000 | 26715925 | retained_data |
| crowded | 197156 | bytes | 0.96 | 62.4 | 197160 | 675200 | 3485380 | 15321 | 3937028 | diagnostics |
| crowded | 197156 | reader | 1.01 | 66.0 | 197156 | 871808 | 3485380 | 15321 | 3937028 | diagnostics |
| crowded | 197156 | stream | 1.01 | 65.9 | 197156 | 1854848 | 3485380 | 15321 | 3937028 | diagnostics |
| spread | 1000064 | bytes | 0.00 | 239.5 | 82 | 5056 | 1196 | 4 | 6092 |  |
| spread | 1000064 | reader | 0.00 | 646.0 | 82560 | 136128 | 1196 | 4 | 136145 |  |
| spread | 1000064 | stream | 0.03 | 7718.8 | 1000064 | 1184704 | 1196 | 4 | 1184721 |  |
| File | Bytes | Input | Median time (ms) | ns per work unit | Bytes read | Peak working memory | Retained data | Work units | Heap peak | Exhausted |

Without bounds on the bytes read, the memory, the work and the diagnostics, the packets and the spread file give the same usage, and the others hold more. A forward-only reader of the references loses the target behind its window, so each reference keeps a diagnostic that the bytes do not:

| File | Input | Median time (ms) | Peak working memory | Retained data | Heap peak |
|---|---|---|---|---|---|
| unknown | bytes | 82.18 | 80787008 | 424003189 | 504789933 |
| titles | bytes | 113.16 | 65573024 | 530000192 | 595573056 |
| references | bytes | 131.00 | 57179808 | 530000192 | 587179840 |
| references | stream | 151.18 | 96187552 | 732135776 | 827143552 |
| crowded | bytes | 1.02 | 799232 | 4333380 | 4948996 |

What they show:

- **The work units bound the time.** A work unit costs the toy walker 12 to 30 ns, up to 40 ns for a reference that looks its title up among a million title elements, and up to 66 ns where every element keeps something, so the default of 2,000,000 units ends a toy probe within about 80 ms here. A reference's lookup is two binary searches, of the record's segments and of the one segment that can hold the title, so its cost grows with the logarithm of the titles before it; the review of task 7 found a scan of the segments there, one unit of work for each reference whatever the titles before it, whose cost grew with the titles before each reference for one work unit. The file of references now measures the lookup. A codec parser that charged a unit for each byte it examines and cost 100 times as much would still end within 6 seconds, a tenth of the 60-second watchdog of plan section 9.4.
- **The bytes read bind before the work units only for large elements.** The 2,000,000 elements of 8 or 9 bytes read 16 to 18 MB, within the default of 64 MiB. A seekable reader reads only the blocks that the walk needs: 82,560 of the spread file's 1,000,064 bytes. A forward-only reader reads every byte up to the last element that the walk reaches.
- **The fixed working memory is 64 KiB to 1.1 MiB.** One cache block of 64 KiB serves a small file, and a file spread over several blocks takes up to 8, 512 KiB. The window holds its prefix, its ring and its chunk, 1,179,648 bytes, as soon as the walk reads past the prefix.
- **The walk's own record of title elements dominates its working memory.** It keeps the position of every title element, which a later reference must name, 8 bytes each, beside the retained titles. 2,000,000 titles reach 18.3 to 19.5 MB of working memory, within its default of 32 MiB, beside the 16 MiB of retained data that the titles fill. The heap peak of 35.1 MB holds both, so it exceeds the working memory's 32 MiB, 33,554,432 bytes, and stays within the two defaults together, 48 MiB, which is what the measured peak of section 6 bounds; the review of task 7 found the two figures conflated here. The record keeps growing after the retained data stops keeping titles, so the working memory, not the retained data, bounds it.
- **The stream entry dominates the retained data.** At 3,328 bytes, its stated charge, 4,096 streams, the default stream limit, retain 13.6 MB, 85% of the default 16 MiB. A toy stream number names at most 256 streams, so this is computed, not measured: a format whose streams also keep tags would reach the retained-data limit before the stream limit. A diagnostic costs about 210 bytes, so the default of 1,000 retains about 0.2 MB.
- **The nesting depth costs little.** The stack of 64 open lists holds 1 KiB, and the crowded file's peak working memory is under 1.9 MB through every input.

## 8. The proposed defaults

| Counter | Proposed default | The evidence | Proposal |
|---|---|---|---|
| Bytes read | 64 MiB | 2,000,000 small elements read 18 MB; a seekable reader reads only what the walk needs | Keep |
| Working memory | 32 MiB | Fixed costs of up to 1.1 MiB; the worst toy case at the defaults, 2,000,000 titles, 19.5 MB | Keep; G8.1 adds the header assemblers of many streams |
| Per-stream header bytes | 1 MiB | None before task 16 | Keep as proposed, or decide at task 16 |
| Retained data | 16 MiB | 4,096 bare streams retain 13.6 MB; the crowded file 3.5 MB | See below |
| Retained payloads | 64 MiB | None before the first format that keeps attachment data | Keep as proposed |
| Decompressed output | 16 MiB | None before task 14 | Keep as proposed |
| Work units | 2,000,000 | 12 to 66 ns a unit, about 80 ms for a toy probe | Keep |
| Nesting depth | 64 | 1 KiB of stack at the limit | Keep |
| Streams | 4,096 | 3.4 KB of retained data each | Keep, with the retained data below |
| Diagnostics | 1,000 | About 210 bytes each, 0.2 MB at the limit | Keep |
| Companion requests | 256 | None before Phase 14 | Keep as proposed |
| Sources opened | 64 | None before Phase 14 | Keep as proposed |

**Approved at G3.3** on 2026-11-30: every default as proposed, the retained data kept at 16 MiB, and the per-stream header bytes at 1 MiB now rather than at task 16. The five counters without a consumer are measured when their first one lands, which tests the approved default and does not reopen the gate (section 1).

**The retained data.** The stream entry is large, since a stream holds its video, audio and subtitle information inline whatever its kind. Three answers were open for G3.3, which kept 16 MiB:

- **Keep 16 MiB.** The limits work together: a file of 4,096 streams with tags meets the retained-data limit first, and the report names that limit.
- **Raise it to 32 MiB.** The stream limit then binds first for streams with a few tags each.
- **Shrink the stream entry.** Box the information of each kind, an internal change behind the accessors, so that a stream costs about 1 KiB. That is a change to the model, outside G3.3.

## 9. Choices made without asking

Each was open at G3.3, whose approval named the defaults, and is open at G3.6:

- the budget passed to every read of the internal source, as the I/O spike's was, rather than held by the source;
- the walk charging what the report will keep when it keeps it, rather than at the report's build;
- the stated charges rounded up to a multiple of 64 bytes;
- a buffer that the walk requires and that does not fit ending the walk, with every part that it finds short;
- the input's stated length asked once the allowance is used up, rather than before detection, so that the order of a caller's calls changes only under a limit;
- the window's ring reserved at the window or a chunk, whichever is larger, rather than at both together;
- the cache's list of blocks as a fixed array of 8 slots inside the cache;
- segments of 64 items, and contiguous buffers that start at 4 items and double;
- the set of companion identifiers as the I/O spike's open-addressing table of 16-byte keys;
- the measured peak's fixed overhead of 64 KiB, as the I/O spike's;
- the files of the spike, and a work unit's time measured on a busy machine, as the I/O spike's were;
- after the review of task 7: a refused read's position, the input's own read, as a failed read's is; a length that the source knows settling a skipped range without a read, with no query asked for it; the reasons' retained data marked exhausted only once a report keeps their list; an error's reasons neither charged nor counted; a report's list that the allocator refuses not kept, its entries counted and their part short with the working memory named; each reason recorded before its diagnostic, a bad body's and the nesting limit's too; a path measured from the path itself, its display string with U+FFFD for what is not valid; and the spike's file of references and its end on a file that the builder refuses;
- after G3.3's review: a diagnostic whose stream its outcome does not hold kept without the stream, in a report whose list of streams the allocator refused and in an error's observations, rather than left out; and the unit tests' refusal of each kind of list through the budget, behind `cfg(test)`, since no allocator refuses a list of a report's size;
- after the review of revision 115: the reasons of further streams that the report keeps moved toward the store's start at the inventory, so that no segment holds an omitted reason, rather than only the segments that hold omitted reasons alone released; the list of segments released too once no reason is left in it; and the cursor of the texts that wait set back to the store's start at the inventory, at a release and where the store forgets its reasons, since no text waits then;
- after the approval of revision 114: a further stream's reason before the inventory stored in its segment before its text is held, so that a text never takes the place of its reason; and the texts that wait apart looked for from the last one that may hold one, so that taking them back one at a time looks at each once;
- after the third review of task 14: an inflate's first piece of at least the zlib header's 2 bytes and every later one of at least 1, the least that the inflater can take; and a declaration's work unit charged before the declaration is acted on, as an element's is once its header is read;
- after the second review of task 14: the evidence of the compressed files' probes, the streams, the output inflated, the reasons that name a stream and those of the disabled feature, with 5 streams kept under the tight limits;
- after the review of task 14: a reason of a further stream whose segment does not fit counted as omitted with the walk going on, rather than ending the walk as a required buffer does, since the record keeps the first reason of its cause; a limit that a forgotten reason paired with a part paired again with the part of the next reason that names it, or with none; and the walk's storage released after the completeness is built rather than before, so that the reasons stored apart reach the report's list.
