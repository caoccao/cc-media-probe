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

//! `Inflater`, one inflate of a zlib stream through a window that its header sizes, and `Step` with `Inflation`,
//! what each step took and gave. A zlib stream states its window in `CINFO`, at most 32 KiB, and a compliant
//! decompressor checks `CMF`, `FLG` and `ADLER32` and refuses a preset dictionary that its format does not use (RFC
//! 1950 sections 2.2 and 2.3), which `miniz_oxide`'s core inflater does. The two bytes of the header are checked
//! before the window is reserved, so a header that no stream starts with costs no memory, as the review of plan
//! Phase 3, task 14, asked, which read a header whose check failed end a walk at the working memory that its window
//! asked for.
//!
//! The window holds the output, written in turn around it, so a match can copy from the bytes before; a match beyond
//! the window that the header stated does not inflate, and neither does one before the start of the output, which
//! "cannot refer past the beginning of the output stream" (RFC 1951 section 3.2.3): until the output first fills the
//! window, the inflater reads the window as a buffer that does not wrap, where `miniz_oxide` refuses such a
//! distance, as that review asked, which read a match copy the window's first zeros, bytes that the stream never
//! wrote; from then on every distance within the window names bytes of the output.
//!
//! Each step writes at most the output that the decompressed output still allows, so an inflate that would pass it
//! stops at the limit exactly, and output that remains then names the limit (plan section 7.5). Where no output is
//! allowed, `miniz_oxide` says that output remains both where its state holds output to write and where it took
//! every byte of the input and only needs more, as its source states ("Make sure `HasMoreOutput` overrides
//! `NeedsMoreInput` if the output buffer is full"). Such a step asks it again, with no input and none to follow,
//! where it says that output remains only where its state holds output to write, a literal or a match decoded or a
//! stored block whose bytes are not all written, and that it cannot go on where it needs input, which it never
//! overrides; the question takes no byte and moves nothing, as `miniz_oxide` stops at the input's end without a
//! change of its state. Output that remains names the limit, and a stream that needs input asks for the next bytes,
//! so a stream of empty blocks that ends at the limit exactly takes the input that it needs, as the first review of
//! that task asked, and nothing is decompressed beyond the limit, as the maintainer chose at its second review, which
//! read a step that took the last byte of its input with output to write ask for more: that left the limit unnamed
//! where the input ended there, and read a piece that the walk did not need, beyond the read limit, where a stored
//! block's header ended a piece.
//!
//! A build for fuzzing, `cfg(fuzzing)`, which cargo-fuzz sets for every crate, has `miniz_oxide` skip the check of
//! the Adler-32, "so that random input from fuzzer would not be rejected early", as the crate's source says: there a
//! stream whose checksum differs inflates, so that a fuzzer reaches what the stream holds, while every other build
//! refuses it.

use std::ops::Range;

use miniz_oxide::inflate::TINFLStatus;
use miniz_oxide::inflate::core::inflate_flags::{
  TINFL_FLAG_HAS_MORE_INPUT, TINFL_FLAG_PARSE_ZLIB_HEADER, TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
};
use miniz_oxide::inflate::core::{DecompressorOxide, decompress_with_limit};

use super::constants::{
  COMPRESSION_INFORMATION_SHIFT, COMPRESSION_METHOD_MASK, DEFLATE_METHOD, HEADER_CHECK_DIVISOR, HEADER_LENGTH,
  MAXIMUM_COMPRESSION_INFORMATION, ONE_STATE, PRESET_DICTIONARY_FLAG, WINDOW_LOGARITHM_OFFSET,
};
use crate::Limit;
use crate::input::{Budget, Room};

/// What a step of an inflate gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Inflation {
  /// The step took every byte of its input and needs the bytes that follow.
  NeedsInput,
  /// The window is full, or the step wrote all the output that the limit or the caller allowed it: the caller reads
  /// the output and steps again with the input that the step did not take.
  HasOutput,
  /// The zlib stream ended with the input that the step took, its Adler-32 checked; a byte after it is no part of
  /// it.
  Done,
  /// The bytes are no zlib stream of DEFLATE data, their Adler-32 differs, or the input ended before the stream: they
  /// do not inflate.
  Malformed,
  /// Output remains that the decompressed output's limit does not allow, which the step marked exhausted.
  Limited,
}

/// What a step of an inflate took and gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Step {
  /// The bytes of the input that the step took.
  pub(crate) consumed: usize,
  /// What the step gave.
  pub(crate) inflation: Inflation,
}

/// One inflate of a zlib stream: the decompressor's state and the window, buffers that its caller requires, both
/// charged to the working memory, and where the last step's output lies in the window.
pub(crate) struct Inflater {
  /// The decompressor's state, the one item of a list, so that its 10 KiB lie in the working memory rather than in
  /// the walk's future.
  state: Vec<DecompressorOxide>,
  /// The window, of the size that the stream's header states, a power of two.
  window: Vec<u8>,
  /// Where the last step's output lies in the window.
  output: Range<usize>,
  /// Whether the output filled the window once, so that every byte of it is output that a match can name.
  filled: bool,
}

impl Inflater {
  /// Whether a zlib stream can start with `method_and_information`, its `CMF`: `CM` 8, "deflate", and `CINFO` at
  /// most 7 (RFC 1950 section 2.2), so that a first byte that rules a stream out shows a bad body before `FLG` is
  /// read, as the second review of plan Phase 3, task 14, asked.
  pub(crate) fn starts_stream(method_and_information: u8) -> bool {
    // CMF: CM in bits 0 to 3, CINFO in bits 4 to 7 (RFC 1950 section 2.2)
    let information = method_and_information
      .checked_shr(COMPRESSION_INFORMATION_SHIFT)
      .unwrap_or_default();
    method_and_information & COMPRESSION_METHOD_MASK == DEFLATE_METHOD && information <= MAXIMUM_COMPRESSION_INFORMATION
  }

  /// The size of the window that a zlib stream whose header, `CMF` and `FLG`, is `header` states: 2 to the power of
  /// `CINFO` plus 8, where `CM` is 8, "deflate", `CINFO` at most 7, `FCHECK` makes `CMF * 256 + FLG` a multiple of 31
  /// and `FDICT` names no preset dictionary (RFC 1950 sections 2.2 and 2.3); none for any other header, with which no
  /// stream of this version of RFC 1950 that a decompressor without a dictionary reads starts.
  pub(crate) fn window_size(header: [u8; HEADER_LENGTH]) -> Option<usize> {
    let [method_and_information, flags] = header;
    // CMF: CINFO in bits 4 to 7; FLG: FCHECK in bits 0 to 4, FDICT in bit 5 (RFC 1950 section 2.2)
    let information = method_and_information
      .checked_shr(COMPRESSION_INFORMATION_SHIFT)
      .unwrap_or_default();
    let checked = u16::from_be_bytes(header).is_multiple_of(HEADER_CHECK_DIVISOR);
    let dictionary = flags & PRESET_DICTIONARY_FLAG != 0;
    let logarithm = information.saturating_add(WINDOW_LOGARITHM_OFFSET);
    (Inflater::starts_stream(method_and_information) && checked && !dictionary)
      .then(|| 1_usize.checked_shl(u32::from(logarithm)))
      .flatten()
  }

  /// An inflater with a window of `window_size` bytes, which `window_size` gave: the decompressor's state and the
  /// window are buffers that the caller requires, each charged to the working memory before it is reserved, where
  /// `room` gives back its optional memory first; one that still does not fit names the working memory, which is
  /// marked exhausted, and leaves nothing charged (plan section 7.5, "Optional memory gives way").
  pub(crate) fn new(budget: &mut Budget, room: &mut dyn Room, window_size: usize) -> Result<Inflater, Limit> {
    let mut state: Vec<DecompressorOxide> =
      budget.require(Some(&mut *room), |budget| budget.try_allocate(ONE_STATE))?;
    let mut window: Vec<u8> = match budget.require(Some(room), |budget| budget.try_allocate(window_size)) {
      Ok(window) => window,
      Err(limit) => {
        budget.free(state);
        return Err(limit);
      }
    };
    state.push(DecompressorOxide::new());
    window.resize(window_size, 0);
    Ok(Inflater {
      state,
      window,
      output: 0..0,
      filled: false,
    })
  }

  /// Inflates `input`, which more bytes of the stream follow where `more` says so, into the window after the last
  /// step's output, or at its start where that output filled it, from which on the window wraps, and counts the
  /// output against the decompressed output, which it never passes: where the limit leaves no room and the
  /// decompressor, asked again with no input, still holds output to write, the step marks the limit exhausted. The
  /// step writes at most `most` bytes, at least 1, so that a caller that may want no more after them is not charged
  /// for output beyond.
  pub(crate) fn step(&mut self, budget: &mut Budget, input: &[u8], more: bool, most: usize) -> Step {
    let start = if self.output.end == self.window.len() {
      self.filled = true;
      0
    } else {
      self.output.end
    };
    let allowed = budget.output_allowance(self.window.len().saturating_sub(start).min(most));
    let mut flags = TINFL_FLAG_PARSE_ZLIB_HEADER;
    if more {
      flags |= TINFL_FLAG_HAS_MORE_INPUT;
    }
    if !self.filled {
      flags |= TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
    }
    let window = &mut self.window;
    let inflated = self.state.first_mut().map(|state| {
      let (status, consumed, produced) = decompress_with_limit(state, input, window, start, allowed, flags);
      if status != TINFLStatus::HasMoreOutput || produced > 0 {
        return (status, consumed, produced);
      }
      // asked again with no input and none to follow, the decompressor says that output remains only where its
      // state holds output to write, and that it cannot go on where it needs input
      let without_more = flags & !TINFL_FLAG_HAS_MORE_INPUT;
      let (remains, ..) = decompress_with_limit(state, &[], window, start, allowed, without_more);
      (remains, consumed, produced)
    });
    let (status, consumed, produced) = inflated.unwrap_or((TINFLStatus::Failed, 0, 0));
    budget.count_output(produced);
    self.output = start..start.saturating_add(produced);
    let inflation = match status {
      TINFLStatus::Done => Inflation::Done,
      TINFLStatus::NeedsMoreInput => Inflation::NeedsInput,
      TINFLStatus::FailedCannotMakeProgress if more => Inflation::NeedsInput,
      TINFLStatus::HasMoreOutput if produced == 0 => {
        budget.exhaust(&Limit::DecompressedOutput);
        Inflation::Limited
      }
      TINFLStatus::HasMoreOutput => Inflation::HasOutput,
      _ => Inflation::Malformed,
    };
    Step { consumed, inflation }
  }

  /// The output of the last step.
  pub(crate) fn output(&self) -> &[u8] {
    self.window.get(self.output.clone()).unwrap_or_default()
  }

  /// Releases the decompressor's state and the window, with their charges.
  pub(crate) fn release(self, budget: &mut Budget) {
    budget.free(self.state);
    budget.free(self.window);
  }
}

#[cfg(test)]
mod tests {
  use cc_media_probe_testkit::builder::{adler32, zlib_stored, zlib_stored_with_window};
  use miniz_oxide::deflate::compress_to_vec_zlib;

  use super::{Inflater, Inflation, Step};
  use crate::input::{Budget, NoOptionalMemory, Room};
  use crate::{Limit, Limits};

  /// The working memory of the decompressor's state.
  const STATE: u64 = 10_504;

  /// What an inflate of `stream` fed in pieces of `piece` bytes gave: its output and its last step. A header that
  /// states no window has the largest, so that the decompressor's own check of it shows.
  fn inflated(budget: &mut Budget, stream: &[u8], piece: usize) -> (Vec<u8>, Inflation) {
    let window = Inflater::window_size([stream[0], stream[1]]).unwrap_or(32_768);
    let mut inflater = Inflater::new(budget, &mut NoOptionalMemory, window).unwrap();
    let (mut output, mut taken) = (Vec::new(), 0_usize);
    let last = loop {
      let end = taken.saturating_add(piece).min(stream.len());
      let Step { consumed, inflation } = inflater.step(budget, &stream[taken..end], end < stream.len(), usize::MAX);
      taken = taken.saturating_add(consumed);
      output.extend_from_slice(inflater.output());
      match inflation {
        Inflation::NeedsInput | Inflation::HasOutput => {}
        last => break last,
      }
    };
    inflater.release(budget);
    (output, last)
  }

  /// The bits of DEFLATE data, packed from each byte's least-significant bit on (RFC 1951 section 3.1.1).
  #[derive(Default)]
  struct Bits {
    bytes: Vec<u8>,
    used: usize,
  }

  impl Bits {
    /// Packs the `count` bits of `value`, its least-significant first, as a header or extra bits are.
    fn value(&mut self, value: u32, count: u32) -> &mut Bits {
      for bit in 0..count {
        if self.used.is_multiple_of(8) {
          self.bytes.push(0);
        }
        *self.bytes.last_mut().unwrap() |= u8::try_from((value >> bit) & 1).unwrap() << (self.used % 8);
        self.used = self.used.saturating_add(1);
      }
      self
    }

    /// Packs the Huffman code `code` of `length` bits, its most-significant first.
    fn code(&mut self, code: u32, length: u32) -> &mut Bits {
      for bit in (0..length).rev() {
        self.value((code >> bit) & 1, 1);
      }
      self
    }

    /// Packs a final block of fixed Huffman codes of the literal `literal` and a match of 3 bytes `distance` back,
    /// whose code and extra bits `distance_code` gives (RFC 1951 sections 3.2.5 and 3.2.6).
    fn literal_and_match(&mut self, literal: u8, distance_code: (u32, u32, u32)) -> &mut Bits {
      let (code, extra, extra_bits) = distance_code;
      // BFINAL 1, BTYPE 01; the literal's code 0x30 + value in 8 bits; the length 3, code 257, in 7 bits
      self.value(1, 1).value(1, 2);
      self.code(0x30 + u32::from(literal), 8).code(1, 7);
      // the distance code in 5 bits and its extra bits; the end of the block, code 256, in 7 bits
      self.code(code, 5).value(extra, extra_bits).code(0, 7)
    }
  }

  /// The zlib stream of `header`, `blocks` and the Adler-32 of `data`, what they inflate to.
  fn stream_of(header: [u8; 2], blocks: &[u8], data: &[u8]) -> Vec<u8> {
    [&header[..], blocks, &adler32(data).to_be_bytes()].concat()
  }

  /// Memory that a room gives back once.
  struct Optional(u64);

  impl Room for Optional {
    fn make_room(&mut self, budget: &mut Budget) -> bool {
      budget.release_memory(self.0);
      std::mem::take(&mut self.0) > 0
    }
  }

  #[test]
  fn states_the_window_of_a_header_of_deflate_an_information_of_at_most_7_its_check_and_no_dictionary() {
    assert_eq!(Inflater::window_size([0x78, 0x01]), Some(32_768));
    assert_eq!(Inflater::window_size([0x78, 0xda]), Some(32_768));
    assert_eq!(Inflater::window_size([0x08, 0x1d]), Some(256));
    assert_eq!(Inflater::window_size([0x48, 0x0d]), Some(4_096));
    // CINFO 8, beyond this version of RFC 1950, and CM 7 and 15, which it does not define, each with its check
    assert_eq!(Inflater::window_size([0x88, 0x1c]), None);
    assert_eq!(Inflater::window_size([0x77, 0x09]), None);
    assert_eq!(Inflater::window_size([0x7f, 0x07]), None);
    // FCHECK one off and thirty off, and FDICT with its check
    assert_eq!(Inflater::window_size([0x78, 0x02]), None);
    assert_eq!(Inflater::window_size([0x78, 0x00]), None);
    assert_eq!(Inflater::window_size([0x78, 0x20]), None);
    // the test kit writes every CINFO above 7 so that no window is stated, as the review of plan Phase 3, task 14,
    // asked, which read 16 written as 0
    for information in 8..=u8::MAX {
      let stream = zlib_stored_with_window(b"", information);
      assert_eq!(Inflater::window_size([stream[0], stream[1]]), None, "{information}");
    }
  }

  #[test]
  fn inflates_huffman_coded_data_through_its_window_and_counts_each_byte_of_output() {
    let data: Vec<u8> = (0..100_000_u32).map(|index| (index % 251) as u8).collect();
    let stream = compress_to_vec_zlib(&data, 6);
    let mut budget = Budget::new(&Limits::new());
    assert_eq!(inflated(&mut budget, &stream, 64), (data, Inflation::Done));
    let usage = budget.usage();
    assert_eq!(usage.decompressed_output(), 100_000);
    assert_eq!(usage.peak_working_memory(), STATE + 32_768);
    assert_eq!((budget.working_memory(), budget.exhausted()), (0, vec![]));
  }

  #[test]
  fn inflates_stored_blocks_through_a_window_smaller_than_the_output() {
    let data: Vec<u8> = (0..70_000_u32).map(|index| (index % 7) as u8).collect();
    let mut budget = Budget::new(&Limits::new());
    let stream = zlib_stored_with_window(&data, 0);
    assert_eq!(inflated(&mut budget, &stream, 1_000), (data.clone(), Inflation::Done));
    assert_eq!(budget.usage().peak_working_memory(), STATE + 256);
    assert_eq!(inflated(&mut budget, &zlib_stored(b""), 1), (vec![], Inflation::Done));
  }

  #[test]
  fn writes_exactly_the_output_that_the_decompressed_output_allows() {
    let data = vec![0_u8; 1_000];
    let stream = compress_to_vec_zlib(&data, 6);
    let mut exact = Budget::new(&Limits::new().with_decompressed_output(1_000));
    assert_eq!(inflated(&mut exact, &stream, 16), (data.clone(), Inflation::Done));
    assert_eq!(exact.exhausted(), []);
    let mut short = Budget::new(&Limits::new().with_decompressed_output(999));
    assert_eq!(
      inflated(&mut short, &stream, 16),
      (data[..999].to_vec(), Inflation::Limited)
    );
    assert_eq!(short.usage().decompressed_output(), 999);
    assert_eq!(short.exhausted(), [Limit::DecompressedOutput]);
    let mut none = Budget::new(&Limits::new().with_decompressed_output(0));
    assert_eq!(inflated(&mut none, &zlib_stored(b""), 16), (vec![], Inflation::Done));
    assert_eq!(inflated(&mut none, &stream, 16), (vec![], Inflation::Limited));
  }

  #[test]
  fn writes_at_most_the_output_that_the_caller_lets_one_step_give() {
    // 20,000 zeros inflate from a few dozen bytes: each step gives at most 4,096 bytes, and only the output given is
    // counted, so a caller that wants no more after a step was charged for no more.
    let data = vec![0_u8; 20_000];
    let stream = compress_to_vec_zlib(&data, 6);
    let mut budget = Budget::new(&Limits::new());
    let mut inflater = Inflater::new(&mut budget, &mut NoOptionalMemory, 32_768).unwrap();
    let step = inflater.step(&mut budget, &stream, false, 4_096);
    assert_eq!(step.inflation, Inflation::HasOutput);
    assert_eq!(inflater.output(), &data[..4_096]);
    assert_eq!(budget.usage().decompressed_output(), 4_096);
    let (mut output, mut last, mut taken) = (inflater.output().to_vec(), step, step.consumed);
    while last.inflation == Inflation::HasOutput {
      last = inflater.step(&mut budget, &stream[taken..], false, 4_096);
      taken += last.consumed;
      assert!(inflater.output().len() <= 4_096);
      output.extend_from_slice(inflater.output());
    }
    assert_eq!(last.inflation, Inflation::Done);
    assert!(output == data);
    inflater.release(&mut budget);
  }

  #[test]
  fn refuses_a_match_before_the_start_of_the_output_until_the_window_filled_once() {
    let mut budget = Budget::new(&Limits::new());
    // a literal, then 3 bytes 1 back, which the output holds, and 4 back, distance code 3, which it does not: the
    // stream carries the checksum of the three zeros that a decoder taking the window's first bytes for output
    // writes, so that only the distance refuses it
    let one_back = Bits::default().literal_and_match(b'A', (0, 0, 0)).bytes.clone();
    let stream = stream_of([0x78, 0x01], &one_back, b"AAAA");
    assert_eq!(inflated(&mut budget, &stream, 64), (b"AAAA".to_vec(), Inflation::Done));
    let four_back = Bits::default().literal_and_match(b'A', (3, 0, 0)).bytes.clone();
    let stream = stream_of([0x78, 0x01], &four_back, b"A\0\0\0");
    assert_eq!(inflated(&mut budget, &stream, 64).1, Inflation::Malformed);
    // a window of 256 bytes filled by a stored block, then a literal and 3 bytes 256 back, from the second byte on:
    // distance code 15 with 63 in 6 extra bits
    let data: Vec<u8> = (0..=255).collect();
    let mut blocks = Bits::default().value(0, 3).bytes.clone();
    blocks.extend_from_slice(&[0x00, 0x01, 0xff, 0xfe]);
    blocks.extend_from_slice(&data);
    blocks.extend_from_slice(&Bits::default().literal_and_match(b'A', (15, 63, 6)).bytes);
    let output = [&data[..], &[b'A', 1, 2, 3]].concat();
    let stream = stream_of([0x08, 0x1d], &blocks, &output);
    assert_eq!(inflated(&mut budget, &stream, 7), (output, Inflation::Done));
    assert_eq!(budget.working_memory(), 0);
  }

  /// Each step at the limit asks the decompressor again with no input, which changes nothing of its state, since the
  /// stream then inflates on to its end with its Adler-32 checked.
  #[test]
  fn asks_for_more_input_where_no_output_is_allowed_and_the_stream_needs_only_input() {
    // a stored block of 3 bytes, then 60 empty ones and an empty final one, each LEN 0 and NLEN 0xffff
    let mut stream = vec![0x78, 0x01, 0x00, 0x03, 0x00, 0xfc, 0xff, b't', b'o', b'y'];
    stream.extend_from_slice(&[0x00, 0x00, 0x00, 0xff, 0xff].repeat(60));
    stream.extend_from_slice(&[0x01, 0x00, 0x00, 0xff, 0xff]);
    stream.extend_from_slice(&adler32(b"toy").to_be_bytes());
    for piece in [1, 16, 255] {
      let mut exact = Budget::new(&Limits::new().with_decompressed_output(3));
      assert_eq!(inflated(&mut exact, &stream, piece), (b"toy".to_vec(), Inflation::Done));
      assert_eq!(exact.exhausted(), [], "{piece}");
      let mut short = Budget::new(&Limits::new().with_decompressed_output(2));
      assert_eq!(
        inflated(&mut short, &stream, piece),
        (b"to".to_vec(), Inflation::Limited)
      );
      let mut none = Budget::new(&Limits::new().with_decompressed_output(0));
      assert_eq!(inflated(&mut none, &zlib_stored(b""), piece), (vec![], Inflation::Done));
    }
  }

  /// The second review of plan Phase 3, task 14, read a step that took the last byte of its input with output to
  /// write ask for more: a stored block's header that ends the input, whose bytes follow, and a literal whose code
  /// ends it, 'A' in a block of fixed codes, whose 11 bits leave 5 of the second byte.
  #[test]
  fn names_the_limit_where_no_output_is_allowed_and_the_input_taken_leaves_output_to_write() {
    let stored = zlib_stored(b"toy");
    let literal = stream_of(
      [0x78, 0x01],
      &Bits::default().literal_and_match(b'A', (0, 0, 0)).bytes,
      b"AAAA",
    );
    for (stream, taken) in [(&stored, 7), (&literal, 4)] {
      let mut budget = Budget::new(&Limits::new().with_decompressed_output(0));
      let mut inflater = Inflater::new(&mut budget, &mut NoOptionalMemory, 32_768).unwrap();
      let step = inflater.step(&mut budget, &stream[..taken], true, usize::MAX);
      let limited = Step {
        consumed: taken,
        inflation: Inflation::Limited,
      };
      assert_eq!((step, inflater.output()), (limited, &[][..]), "{taken}");
      assert_eq!(budget.exhausted(), [Limit::DecompressedOutput]);
      // the input's last piece: output to write meets the limit, and a stream cut before its end does not inflate
      let mut last = Budget::new(&Limits::new().with_decompressed_output(0));
      let mut inflater = Inflater::new(&mut last, &mut NoOptionalMemory, 32_768).unwrap();
      assert_eq!(
        inflater.step(&mut last, &stream[..taken], false, usize::MAX).inflation,
        Inflation::Limited
      );
      let mut inflater = Inflater::new(&mut last, &mut NoOptionalMemory, 32_768).unwrap();
      assert_eq!(
        inflater.step(&mut last, &stream[..2], false, usize::MAX).inflation,
        Inflation::Malformed
      );
    }
  }

  #[test]
  fn refuses_a_stream_that_does_not_inflate_and_ends_where_the_stream_ends() {
    let stream = zlib_stored(b"toy data");
    let mut budget = Budget::new(&Limits::new());
    let mut checksum = stream.clone();
    *checksum.last_mut().unwrap() ^= 1;
    // a build for fuzzing has miniz_oxide skip the Adler-32, so that random input gets past it
    let mismatched = if cfg!(fuzzing) {
      Inflation::Done
    } else {
      Inflation::Malformed
    };
    assert_eq!(inflated(&mut budget, &checksum, 4).1, mismatched);
    let mut dictionary = stream.clone();
    // FDICT set, with an FCHECK of 0, since 0x7820 is a multiple of 31 (RFC 1950 section 2.2)
    dictionary[1] = 0x20;
    assert_eq!(inflated(&mut budget, &dictionary, 4).1, Inflation::Malformed);
    let mut check = stream.clone();
    check[1] ^= 1;
    assert_eq!(inflated(&mut budget, &check, 4).1, Inflation::Malformed);
    assert_eq!(
      inflated(&mut budget, &stream[..stream.len() - 1], 64).1,
      Inflation::Malformed
    );
    let mut trailing = stream.clone();
    trailing.extend_from_slice(b"rest");
    let window = Inflater::window_size([trailing[0], trailing[1]]).unwrap();
    let mut inflater = Inflater::new(&mut budget, &mut NoOptionalMemory, window).unwrap();
    let step = inflater.step(&mut budget, &trailing, false, usize::MAX);
    assert_eq!(
      step,
      Step {
        consumed: stream.len(),
        inflation: Inflation::Done
      }
    );
    assert_eq!(inflater.output(), b"toy data");
    inflater.release(&mut budget);
    assert_eq!(budget.working_memory(), 0);
  }

  #[test]
  fn takes_back_optional_memory_for_its_buffers_and_names_the_working_memory_where_they_still_do_not_fit() {
    let mut budget = Budget::new(&Limits::new().with_working_memory(STATE + 32_767));
    let refused = Inflater::new(&mut budget, &mut NoOptionalMemory, 32_768).err();
    assert_eq!((refused, budget.working_memory()), (Some(Limit::WorkingMemory), 0));
    assert_eq!(budget.exhausted(), [Limit::WorkingMemory]);
    let mut budget = Budget::new(&Limits::new().with_working_memory(STATE + 256));
    budget.try_charge_memory(100).unwrap();
    let inflater = Inflater::new(&mut budget, &mut Optional(100), 256).unwrap();
    assert_eq!((budget.working_memory(), budget.exhausted()), (STATE + 256, vec![]));
    inflater.release(&mut budget);
    let mut budget = Budget::new(&Limits::new().with_working_memory(STATE - 1));
    assert!(Inflater::new(&mut budget, &mut NoOptionalMemory, 256).is_err());
    assert_eq!(budget.working_memory(), 0);
  }
}
