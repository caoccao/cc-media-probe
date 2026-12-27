/*
* Copyright (c) 2026-2027. caoccao.com Sam Cao
* All rights reserved.

* Licensed under the Apache License, Version 2.0 (the "License");
* you may not use this file except in compliance with the License.
* You may obtain a copy of the License at

* http://www.apache.org/licenses/LICENSE-2.0

* Unless required by applicable law or agreed to in writing, software
* distributed under the License is distributed on an "AS IS" BASIS,
* WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
* See the License for the specific language governing permissions and
* limitations under the License.
*/

//! The walker's compressed declarations, `ZDCL` (`docs/design/toy-format.md` sections 2.3 and 2.4), with the `zlib`
//! feature: each declaration acted on as a `STRM`'s at the element's offset, a body that does not inflate, the
//! decompressed output, the input's end, a limit and a failure inside the body, and the inflater's working memory.
#![cfg(feature = "zlib")]

use std::io;

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFraming};
use cc_media_probe_testkit::builder::{adler32, zlib_stored, zlib_stored_with_window};
use miniz_oxide::deflate::compress_to_vec_zlib;

use super::super::{DeclaredStream, FindingKind, Walk, walk_file};
use super::support::{damaged, file, findings, firsts, reasons, streams, titles, truncated, walked, walked_under};
use crate::completeness::{Part, Reason};
use crate::input::tests::{Scripted, run};
use crate::{Limit, Limits, Prober};

/// The working memory of the inflater's state.
const STATE: u64 = 10_504;

/// A declaration of the toy codec's stream `number` in packet mode.
fn declaration(number: u8) -> ToyElement {
  ToyElement::toy_stream(number, ToyFraming::Packet)
}

/// The stream of the toy codec that the walk keeps for `number`.
fn toy(number: u8) -> DeclaredStream {
  DeclaredStream {
    number,
    codec: *b"TCOD",
  }
}

/// The bytes of `count` declarations of the toy codec in packet mode, numbered from 0 and around again after 255.
fn inflated(count: u32) -> Vec<u8> {
  (0..count)
    .flat_map(|index| [u8::try_from(index % 256).unwrap(), 0, 0, b'T', b'C', b'O', b'D'])
    .collect()
}

#[test]
fn declares_each_stream_of_compressed_declarations_at_the_element_s_offset_and_releases_the_inflater() {
  let mut walk = walked(vec![
    ToyElement::compressed_declarations(&[declaration(1), declaration(2), declaration(1)]),
    declaration(3),
    ToyElement::title("After"),
  ]);
  assert_eq!(streams(&walk), [toy(1), toy(2), toy(3)]);
  assert_eq!(findings(&walk), [(FindingKind::DuplicateStream, 12)]);
  assert_eq!(titles(&walk), [Some("After")]);
  assert_eq!(firsts(&walk), [None, None, None]);
  let usage = walk.budget.usage();
  assert_eq!(usage.decompressed_output(), 21);
  assert!(usage.peak_working_memory() > STATE + 32_768);
  assert!(walk.budget.working_memory() < STATE);
  walk.release();
  assert_eq!(walk.budget.working_memory(), 0);
}

#[test]
fn inflates_declarations_across_pieces_of_the_body_steps_and_turns_of_a_small_window() {
  let data = inflated(300);
  let bodies = [
    compress_to_vec_zlib(&data, 9),
    zlib_stored(&data),
    zlib_stored_with_window(&data, 0),
  ];
  for body in bodies {
    let walk = walked(vec![ToyElement::new(*b"ZDCL", &body)]);
    let kept = streams(&walk);
    assert_eq!(kept.len(), 256);
    assert_eq!((kept[0], kept[255]), (toy(0), toy(255)));
    assert_eq!(findings(&walk).len(), 44);
    assert_eq!(walk.budget.usage().decompressed_output(), 2_100);
    assert_eq!(firsts(&walk), [None, None, None]);
  }
}

#[test]
fn passes_over_a_body_that_does_not_inflate_after_the_declarations_inflated_before() {
  let two = inflated(2);
  let mut checksum = zlib_stored(&two);
  *checksum.last_mut().unwrap() ^= 1;
  let mut trailing = zlib_stored(&two);
  trailing.push(0);
  let mut method = zlib_stored(&two);
  method[0] = 0x79;
  let cut_stream = zlib_stored(&two)[..20].to_vec();
  let mut cases = vec![
    (Vec::new(), 0),
    (method, 0),
    (trailing, 2),
    (cut_stream, 1),
    (zlib_stored(&two[..10]), 1),
  ];
  // a build for fuzzing has miniz_oxide skip the Adler-32, so that random input gets past it
  if !cfg!(fuzzing) {
    cases.push((checksum, 2));
  }
  for (body, kept) in cases {
    let walk = walked(vec![ToyElement::new(*b"ZDCL", &body), ToyElement::title("After")]);
    assert_eq!(streams(&walk).len(), kept, "{body:02x?}");
    assert_eq!(findings(&walk), [(FindingKind::BadBody, 12)], "{body:02x?}");
    assert_eq!(firsts(&walk), [Some(damaged()), None, None]);
    assert_eq!(titles(&walk), [Some("After")]);
  }
}

#[test]
fn stops_inflating_at_the_decompressed_output_exactly_and_goes_on_with_the_next_element() {
  let bytes = file(vec![
    ToyElement::compressed_declarations(&[declaration(1), declaration(2)]),
    ToyElement::compressed_declarations(&[declaration(3)]),
    ToyElement::compressed_declarations(&[]),
    ToyElement::title("After"),
  ]);
  let exact = walked_under(&bytes, &Limits::new().with_decompressed_output(21));
  assert_eq!(streams(&exact), [toy(1), toy(2), toy(3)]);
  assert_eq!(exact.budget.exhausted(), []);
  let short = walked_under(&bytes, &Limits::new().with_decompressed_output(7));
  assert_eq!(streams(&short), [toy(1)]);
  assert_eq!(short.budget.usage().decompressed_output(), 7);
  let limited = Reason::exhausted(Limit::DecompressedOutput);
  assert_eq!(reasons(&short), [(Part::Discovery, limited.clone())]);
  assert_eq!(firsts(&short), [Some(limited), None, None]);
  assert_eq!(short.budget.exhausted(), [Limit::DecompressedOutput]);
  assert_eq!(
    short.shortfalls.stopped(),
    [(Limit::DecompressedOutput, Part::Discovery)]
  );
  assert_eq!(titles(&short), [Some("After")]);
  assert_eq!(findings(&short), []);
}

#[test]
fn keeps_each_declaration_that_the_bytes_before_the_input_s_end_a_limit_or_a_failure_inside_the_body_complete() {
  let bytes = file(vec![ToyElement::new(*b"ZDCL", &zlib_stored(&inflated(100)))]);
  // the body starts at 20, so the 380 bytes before 400 hold the zlib header, the block's 5 bytes, 53 declarations
  // and 2 bytes of the next, which the second piece of 255 bytes from 275 began
  let ended = walked_under(&bytes[..400], &Limits::new());
  assert_eq!(streams(&ended).len(), 53);
  assert_eq!(ended.budget.usage().decompressed_output(), 373);
  assert_eq!(findings(&ended), [(FindingKind::TruncatedElement, 12)]);
  assert_eq!(
    firsts(&ended),
    [Some(truncated()), Some(truncated()), Some(truncated())]
  );
  // detection reads 16 bytes and the element's header 8, so 404 bytes read leave the same 380 of the body
  let limited = walked_under(&bytes, &Limits::new().with_bytes_read(404));
  assert_eq!(streams(&limited).len(), 53);
  assert_eq!(limited.budget.usage().decompressed_output(), 373);
  let read_limit = Some(Reason::exhausted(Limit::BytesRead));
  assert_eq!(firsts(&limited), [read_limit.clone(), read_limit.clone(), read_limit]);
  let mut source = Scripted::failing(&bytes, 400, io::ErrorKind::TimedOut);
  let mut failing = Walk::new(&Prober::new());
  let failure = run(walk_file(&mut source, &mut failing, 12)).0.unwrap_err();
  // reads of two bytes from the second piece's start at 275 fill 126 bytes of it, up to 401, whose read fails
  assert_eq!(
    (failure.position, failure.filled, failure.cause.kind()),
    (Some(401), 126, io::ErrorKind::TimedOut)
  );
  assert_eq!(streams(&failing).len(), 53);
  assert_eq!(failing.budget.usage().decompressed_output(), 374);
  failing.release();
  assert_eq!(failing.budget.working_memory(), 0);
}

/// The second review of plan Phase 3, task 14, read a read limit left out of a walk that a declaration's storage
/// ended in the bytes read before it, which the walk now records after the working memory.
#[test]
fn ends_the_walk_at_the_working_memory_where_a_declaration_that_the_bytes_before_a_cut_complete_does_not_fit() {
  let bytes = file(vec![ToyElement::new(*b"ZDCL", &zlib_stored(&inflated(100)))]);
  // 455 bytes of the body hold the header, the block's 5 bytes and 64 declarations, one segment of streams; the 475
  // before 495 hold 66, whose 65th needs a second segment, in the piece that the cut or the read limit shortened
  let sixty_four = walked_under(&bytes[..475], &Limits::new());
  assert_eq!(streams(&sixty_four).len(), 64);
  let peak = sixty_four.budget.usage().peak_working_memory();
  let walk = walked_under(&bytes[..495], &Limits::new().with_working_memory(peak));
  assert_eq!(streams(&walk).len(), 64);
  assert_eq!(findings(&walk), [(FindingKind::TruncatedElement, 12)]);
  let memory = Reason::exhausted(Limit::WorkingMemory);
  let firsts_of_memory = [Some(memory.clone()), Some(memory.clone()), Some(memory.clone())];
  assert_eq!(firsts(&walk), firsts_of_memory);
  assert_eq!(walk.shortfalls.stopped_before_inventory(), None);
  let limits = Limits::new().with_working_memory(peak).with_bytes_read(499);
  let limited = walked_under(&bytes, &limits);
  assert_eq!(streams(&limited).len(), 64);
  let read_limit = Reason::exhausted(Limit::BytesRead);
  let expected: Vec<_> = [&memory, &read_limit]
    .into_iter()
    .flat_map(|reason| [Part::Discovery, Part::Tags, Part::Companions].map(|part| (part, reason.clone())))
    .collect();
  assert_eq!(reasons(&limited), expected);
  assert_eq!(firsts(&limited), firsts_of_memory);
  assert_eq!(
    limited.shortfalls.stopped(),
    [
      (Limit::WorkingMemory, Part::Discovery),
      (Limit::BytesRead, Part::Discovery)
    ]
  );
}

/// The second review of plan Phase 3, task 14, read a body cut after a first byte of another compression method give
/// only the input's end: that byte rules a zlib stream out before the second is read.
#[test]
fn records_a_bad_body_that_the_bytes_before_the_input_s_end_show_down_to_the_header_s_first_byte() {
  let mut method = zlib_stored(&inflated(100));
  method[0] = 0x79;
  let bytes = file(vec![ToyElement::new(*b"ZDCL", &method)]);
  let bad = walked_under(&bytes[..100], &Limits::new());
  let both = [(FindingKind::BadBody, 12), (FindingKind::TruncatedElement, 12)];
  assert_eq!(findings(&bad), both);
  assert_eq!(firsts(&bad), [Some(damaged()), Some(truncated()), Some(truncated())]);
  let one_byte = walked_under(&bytes[..21], &Limits::new());
  assert_eq!(findings(&one_byte), both);
  assert_eq!(
    one_byte.budget.usage().peak_working_memory(),
    walked_under(&bytes[..20], &Limits::new())
      .budget
      .usage()
      .peak_working_memory()
  );
  // a first byte that starts a stream waits for the second, which the input's end leaves out
  let stream = file(vec![ToyElement::new(*b"ZDCL", &zlib_stored(&inflated(100)))]);
  let first = walked_under(&stream[..21], &Limits::new());
  assert_eq!(findings(&first), [(FindingKind::TruncatedElement, 12)]);
}

/// The second review of plan Phase 3, task 14, read a step that took the last byte of its input with output to write
/// ask for more: where the input ended after a stored block's header, the limit went unnamed, and where the header
/// ended the first piece of a whole body, the walk read a second piece, past the read limit, and lost the title after.
#[test]
fn names_the_decompressed_output_where_the_bytes_read_leave_output_to_write_and_reads_no_piece_more() {
  let bytes = file(vec![ToyElement::new(*b"ZDCL", &zlib_stored(&inflated(1)))]);
  // the body starts at 20: the zlib header and the block's 5 bytes end at 27, before its 7 bytes
  let cut = walked_under(&bytes[..27], &Limits::new().with_decompressed_output(0));
  let limited = Reason::exhausted(Limit::DecompressedOutput);
  assert_eq!(
    firsts(&cut),
    [Some(limited.clone()), Some(truncated()), Some(truncated())]
  );
  assert_eq!(findings(&cut), [(FindingKind::TruncatedElement, 12)]);
  // a block of 243 bytes and the next one's header fill the first piece of 255 bytes, after the zlib header
  let data = inflated(100);
  let (first, rest) = data.split_at(243);
  let mut body = vec![0x78, 0x01];
  for (last, block) in [(0, first), (1, rest)] {
    let length = u16::try_from(block.len()).unwrap();
    body.push(last);
    body.extend_from_slice(&length.to_le_bytes());
    body.extend_from_slice(&(!length).to_le_bytes());
    body.extend_from_slice(block);
  }
  body.extend_from_slice(&adler32(&data).to_be_bytes());
  let bytes = file(vec![ToyElement::new(*b"ZDCL", &body), ToyElement::title("After")]);
  // detection's 16 bytes, the element's header and the first piece, and 60 bytes for the title, not a second piece
  let limits = Limits::new()
    .with_decompressed_output(243)
    .with_bytes_read(16 + 8 + 255 + 60);
  let walk = walked_under(&bytes, &limits);
  assert_eq!(streams(&walk).len(), 34);
  assert_eq!(reasons(&walk), [(Part::Discovery, limited)]);
  assert_eq!(walk.budget.exhausted(), [Limit::DecompressedOutput]);
  assert_eq!(titles(&walk), [Some("After")]);
}

#[test]
fn takes_the_input_that_a_stream_of_empty_blocks_needs_at_the_decompressed_output_exactly() {
  // a stored block of one declaration, then 60 empty ones and an empty final one, over two pieces of the body
  let data = inflated(1);
  let mut body = vec![0x78, 0x01, 0x00, 0x07, 0x00, 0xf8, 0xff];
  body.extend_from_slice(&data);
  body.extend_from_slice(&[0x00, 0x00, 0x00, 0xff, 0xff].repeat(60));
  body.extend_from_slice(&[0x01, 0x00, 0x00, 0xff, 0xff]);
  body.extend_from_slice(&adler32(&data).to_be_bytes());
  let bytes = file(vec![ToyElement::new(*b"ZDCL", &body), ToyElement::title("After")]);
  let walk = walked_under(&bytes, &Limits::new().with_decompressed_output(7));
  assert_eq!(streams(&walk), [toy(0)]);
  assert_eq!((reasons(&walk), walk.budget.exhausted()), (vec![], vec![]));
  assert_eq!(titles(&walk), [Some("After")]);
}

#[test]
fn checks_the_whole_zlib_header_before_the_window_and_releases_the_inflater_before_a_bad_body() {
  let mut check = zlib_stored(&inflated(1));
  check[1] ^= 1;
  let cut_inside = zlib_stored(&inflated(2)[..10]);
  // a working memory that holds the walk without the inflater's state and its window of 32 KiB, and one that holds
  // them and the walk without the segment of the diagnostics
  for (body, limit) in [(check, 20_000), (cut_inside, 44_000)] {
    let bytes = file(vec![ToyElement::new(*b"ZDCL", &body), ToyElement::title("After")]);
    let walk = walked_under(&bytes, &Limits::new().with_working_memory(limit));
    assert_eq!(findings(&walk), [(FindingKind::BadBody, 12)], "{limit}");
    assert_eq!(firsts(&walk), [Some(damaged()), None, None], "{limit}");
    assert_eq!(titles(&walk), [Some("After")], "{limit}");
  }
}

#[test]
fn ends_the_walk_where_the_inflater_s_window_does_not_fit_and_inflates_through_a_smaller_one() {
  let data = inflated(2);
  let bytes = file(vec![
    declaration(9),
    ToyElement::new(*b"ZDCL", &zlib_stored(&data)),
    ToyElement::new(*b"ZDCL", &zlib_stored_with_window(&data, 0)),
  ]);
  let limits = Limits::new().with_working_memory(20_000);
  let large = walked_under(&bytes, &limits);
  assert_eq!(streams(&large), [toy(9)]);
  let memory = Some(Reason::exhausted(Limit::WorkingMemory));
  assert_eq!(firsts(&large), [memory.clone(), memory.clone(), memory]);
  let small = file(vec![
    declaration(9),
    ToyElement::new(*b"ZDCL", &zlib_stored_with_window(&data, 0)),
  ]);
  assert_eq!(streams(&walked_under(&small, &limits)), [toy(9), toy(0), toy(1)]);
}

#[test]
fn ends_the_walk_where_a_declaration_s_storage_does_not_fit_while_the_inflater_holds_its_buffers() {
  let bytes = file(vec![
    ToyElement::compressed_declarations(&[declaration(1), declaration(2)]),
    ToyElement::title("After"),
  ]);
  let peak = walked_under(&bytes, &Limits::new())
    .budget
    .usage()
    .peak_working_memory();
  let mut walk = walked_under(&bytes, &Limits::new().with_working_memory(peak - 1));
  assert_eq!(streams(&walk), []);
  assert_eq!(titles(&walk), []);
  let memory = Some(Reason::exhausted(Limit::WorkingMemory));
  assert_eq!(firsts(&walk), [memory.clone(), memory.clone(), memory]);
  assert_eq!(walk.shortfalls.omitted_declarations(), 1);
  walk.release();
  assert_eq!(walk.budget.working_memory(), 0);
}

/// The third review of plan Phase 3, task 14, read a piece of 255 bytes read where 7 told that output remained,
/// which took the read limit's last bytes from the title after the element: a piece holds at most the output that
/// the limit still allows, at least the bytes that the inflater needs next, so it reads a byte at a time where none
/// is allowed, and 7 where one declaration is.
#[test]
fn reads_no_more_of_a_body_than_the_output_that_the_limit_allows_and_keeps_the_title_after_it() {
  let bytes = file(vec![
    ToyElement::new(*b"ZDCL", &zlib_stored(&inflated(100))),
    ToyElement::title("After"),
  ]);
  // detection's 16 bytes and the element's header, the zlib header and the block's 5 bytes, and the title's 13
  for (output, read, kept) in [(0, 44, 0), (7, 51, 1)] {
    let limits = Limits::new().with_bytes_read(read).with_decompressed_output(output);
    let walk = walked_under(&bytes, &limits);
    assert_eq!(walk.budget.usage().bytes_read(), read, "{output}");
    assert_eq!(streams(&walk).len(), kept, "{output}");
    assert_eq!(titles(&walk), [Some("After")], "{output}");
    let limited = Reason::exhausted(Limit::DecompressedOutput);
    assert_eq!(reasons(&walk), [(Part::Discovery, limited)], "{output}");
  }
}

/// The third review of plan Phase 3, task 14, read 256 declarations cost nothing beside their element's work unit:
/// each costs one, and one that the work units refuse ends the walk with them named, after the declarations before.
#[test]
fn charges_a_work_unit_for_each_declaration_and_ends_the_walk_where_the_work_units_run_out() {
  let declarations: Vec<ToyElement> = (0..=255).map(declaration).collect();
  let bytes = file(vec![
    ToyElement::title("Before"),
    ToyElement::compressed_declarations(&declarations),
    ToyElement::title("After"),
  ]);
  let whole = walked_under(&bytes, &Limits::new());
  assert_eq!(streams(&whole).len(), 256);
  assert_eq!(whole.budget.usage().work_units(), 259);
  let exact = walked_under(&bytes, &Limits::new().with_work_units(259));
  assert_eq!((streams(&exact).len(), titles(&exact).len()), (256, 2));
  assert_eq!(exact.budget.exhausted(), []);
  let short = walked_under(&bytes, &Limits::new().with_work_units(4));
  assert_eq!(streams(&short), [toy(0), toy(1)]);
  assert_eq!(titles(&short), [Some("Before")]);
  let work = Some(Reason::exhausted(Limit::WorkUnits));
  assert_eq!(firsts(&short), [work.clone(), work.clone(), work]);
  assert_eq!(short.budget.exhausted(), [Limit::WorkUnits]);
}
