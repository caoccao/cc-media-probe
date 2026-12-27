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

//! DTS: core frames (ETSI TS 102 114 V1.6.1, section 5.4.2, `SYNC` and `FSIZE`), in the four forms that V1.2.1,
//! section 5.3, describes: 16-bit words in either byte order, and 14-bit words in either byte order, which store the
//! bitstream in the least significant 14 bits of each 16-bit word. A frame's `FSIZE` + 1 bytes of bitstream (V1.2.1,
//! section 5.4.1) take `ceil(8 × (FSIZE + 1) / 14)` 14-bit words, so the packed header gives where the next frame's
//! `SYNC` is, as the review of the proposal asked in place of the distance between the first two syncs. Extension
//! substreams (V1.6.1, section 7.5.2, table 7-2, `SYNCEXTSSH`, `nuExtSSFsize`) may follow core frames in 16-bit words
//! or stand alone.

use crate::detect::constants::audio::{
  DTS_CORE_FIELDS_BITS, DTS_FOURTEEN_BIG_HEADER_LENGTH, DTS_FOURTEEN_HEADER_LENGTH, DTS_FRAME_TYPE_BITS,
  DTS_HEADER_LENGTH, DTS_LONGEST_BITSTREAM, DTS_NORMAL_FRAME, DTS_SMALL_SUBSTREAM_HEADER_LENGTH,
  DTS_SUBSTREAM_HEADER_LENGTH, FOURTEEN_BITS, FOURTEEN_MASK, FRAME_RUN, WORD_LENGTH,
};
use crate::detect::evaluation::Evaluation;
use crate::detect::fields::Fields;
use crate::detect::run::{Shape, Unit, run};
use crate::detect::view::View;
use crate::utilities::dts::constants::{
  DTS_SIZE_BITS, DTS_SMALLEST_SIZE, DTS_SUBSTREAM_INDEX_BITS, DTS_SUBSTREAM_SYNCHRONIZATION, DTS_SYNCHRONIZATION,
  DTS_SYNCHRONIZATION_BITS, DTS_USER_BITS, LARGE_HEADER_BITS, LARGE_SIZE_BITS, SMALL_HEADER_BITS, SMALL_SIZE_BITS,
};

/// How a stream stores the bitstream.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
  /// 16-bit words, most significant byte first.
  Big,
  /// 16-bit words, least significant byte first.
  Little,
  /// 14-bit words in 16-bit words, most significant byte first.
  FourteenBig,
  /// 14-bit words in 16-bit words, least significant byte first.
  FourteenLittle,
}

impl Form {
  fn fourteen(self) -> bool {
    matches!(self, Form::FourteenBig | Form::FourteenLittle)
  }

  fn little_endian(self) -> bool {
    matches!(self, Form::Little | Form::FourteenLittle)
  }

  /// The stored bytes of a frame of `bytes` bytes of bitstream.
  fn stored(self, bytes: usize) -> Option<usize> {
    if !self.fourteen() {
      return Some(bytes);
    }
    let bits = bytes.checked_mul(usize::try_from(u8::BITS).ok()?)?;
    bits
      .div_ceil(usize::try_from(FOURTEEN_BITS).ok()?)
      .checked_mul(WORD_LENGTH)
  }

  /// The stored bytes that hold the first `bytes` bytes of the bitstream in a 16-bit form: where the least significant
  /// byte comes first, a word's second byte of bitstream is stored first, so that an odd count needs its word's other
  /// byte too, as the third review of the proposal asked, which read nine stored bytes of a substream's header ask for
  /// no more, though the bits of `nuExtSSFsize` that the ninth byte of bitstream holds are stored in the tenth.
  fn stored_header(self, bytes: usize) -> usize {
    if self.little_endian() {
      bytes.next_multiple_of(WORD_LENGTH)
    } else {
      bytes
    }
  }

  /// The stored bytes of a frame's header up to `FSIZE`, whose odd last byte counts too.
  fn header(self) -> usize {
    match self {
      Form::Big | Form::Little => DTS_HEADER_LENGTH,
      Form::FourteenBig => DTS_FOURTEEN_BIG_HEADER_LENGTH,
      Form::FourteenLittle => DTS_FOURTEEN_HEADER_LENGTH,
    }
  }
}

/// The bitstream that a header's stored bytes hold, with the mask of its bits that were read, in a buffer of fixed
/// length: a header's ten stored bytes at most hold ten bytes of bitstream in 16-bit words and nine in 14-bit words.
struct Bitstream {
  bytes: [u8; DTS_LONGEST_BITSTREAM],
  known: [u8; DTS_LONGEST_BITSTREAM],
  length: usize,
}

impl Bitstream {
  /// Appends a byte of bitstream with the mask of its bits that were read.
  fn push(&mut self, byte: u8, known: u8) {
    if let (Some(slot), Some(mask)) = (self.bytes.get_mut(self.length), self.known.get_mut(self.length)) {
      (*slot, *mask) = (byte, known);
      self.length = self.length.saturating_add(1);
    }
  }

  /// The fields of the bitstream held.
  fn fields(&self) -> Fields<'_> {
    let bytes = self.bytes.get(..self.length).unwrap_or_default();
    Fields::masked(bytes, self.known.get(..self.length).unwrap_or_default())
  }
}

/// The bitstream that `stored` holds, with the mask of its bits that were read: each word of which one byte was read
/// gives that byte's bits and leaves the other's unknown, so that an odd byte at the end of the bytes read is judged
/// too (the review of the proposal, which read a whole frame followed by a byte that no sync starts with at `Low`).
fn bitstream(stored: &[u8], form: Form) -> Bitstream {
  let mut bitstream = Bitstream {
    bytes: [0; DTS_LONGEST_BITSTREAM],
    known: [0; DTS_LONGEST_BITSTREAM],
    length: 0,
  };
  let words = stored.chunks(WORD_LENGTH).map(|word| {
    let first = word.first().copied().unwrap_or_default();
    let second = word.get(1).copied();
    let read = u8::MAX;
    let lacked = u8::MIN;
    let (high, low, known) = if form.little_endian() {
      (
        second.unwrap_or_default(),
        first,
        [if second.is_some() { read } else { lacked }, read],
      )
    } else {
      (
        first,
        second.unwrap_or_default(),
        [read, if second.is_some() { read } else { lacked }],
      )
    };
    (u16::from_be_bytes([high, low]), u16::from_be_bytes(known))
  });
  if !form.fourteen() {
    for (word, known) in words {
      for (byte, mask) in word.to_be_bytes().into_iter().zip(known.to_be_bytes()) {
        bitstream.push(byte, mask);
      }
    }
    return bitstream;
  }
  let mut buffer = 0_u32;
  let mut mask = 0_u32;
  let mut count = 0_u32;
  let byte_of = |value: u32, shift: u32| {
    u8::try_from(value.checked_shr(shift).unwrap_or_default() & u32::from(u8::MAX)).unwrap_or_default()
  };
  for (word, known) in words {
    buffer = buffer.checked_shl(FOURTEEN_BITS).unwrap_or_default() | u32::from(word & FOURTEEN_MASK);
    mask = mask.checked_shl(FOURTEEN_BITS).unwrap_or_default() | u32::from(known & FOURTEEN_MASK);
    count = count.saturating_add(FOURTEEN_BITS);
    while count >= u8::BITS {
      count = count.saturating_sub(u8::BITS);
      bitstream.push(byte_of(buffer, count), byte_of(mask, count));
    }
    let kept = 1_u32.checked_shl(count).unwrap_or_default().saturating_sub(1);
    buffer &= kept;
    mask &= kept;
  }
  if count > 0 {
    let shift = u8::BITS.saturating_sub(count);
    let bits = |value: u32| byte_of(value.checked_shl(shift).unwrap_or_default(), 0);
    bitstream.push(bits(buffer), bits(mask));
  }
  bitstream
}

/// The core frame at `offset` in `form`: `SYNC`, the six bits of a normal frame, `FSIZE` from 95, and its stored
/// length; the least `FSIZE` from 95 that agrees with its bits read fixes the least frame.
fn core(view: &View, offset: usize, form: Form) -> Unit {
  let bitstream = bitstream(view.available(offset, form.header()), form);
  let mut fields = bitstream.fields();
  fields.expect(DTS_SYNCHRONIZATION_BITS, DTS_SYNCHRONIZATION);
  fields.expect(DTS_FRAME_TYPE_BITS, DTS_NORMAL_FRAME);
  fields.skip(DTS_CORE_FIELDS_BITS);
  let (size, _) = fields.least_from(DTS_SIZE_BITS, DTS_SMALLEST_SIZE);
  let stored = |size: u32| {
    usize::try_from(size)
      .ok()
      .and_then(|size| size.checked_add(1))
      .and_then(|bytes| form.stored(bytes))
  };
  let least = stored(size).unwrap_or(usize::MAX);
  fields
    .verdict()
    .unit(form.header(), least, || stored(size).map_or(Unit::Invalid, Unit::Valid))
}

/// The extension substream at `offset` in a 16-bit `form`: `SYNCEXTSSH`, and `nuExtSSFsize` + 1 bytes, which hold its
/// header of `nuExtSSHeaderSize` + 1 bytes, which holds the fields read; the least `nuExtSSFsize` that agrees with
/// its bits read and holds the header fixes the least substream.
fn substream(view: &View, offset: usize, form: Form) -> Unit {
  let bitstream = bitstream(view.available(offset, DTS_SUBSTREAM_HEADER_LENGTH), form);
  let mut fields = bitstream.fields();
  fields.expect(DTS_SYNCHRONIZATION_BITS, DTS_SUBSTREAM_SYNCHRONIZATION);
  fields.skip(DTS_USER_BITS.saturating_add(DTS_SUBSTREAM_INDEX_BITS));
  let large = fields.read(1).map(|large| large == 1);
  let (header_bits, size_bits, fields_length) = if large == Some(true) {
    (LARGE_HEADER_BITS, LARGE_SIZE_BITS, DTS_SUBSTREAM_HEADER_LENGTH)
  } else {
    (SMALL_HEADER_BITS, SMALL_SIZE_BITS, DTS_SMALL_SUBSTREAM_HEADER_LENGTH)
  };
  // The header holds the fields read, and the substream holds the header: the least `nuExtSSHeaderSize` that agrees
  // with its bits read bounds `nuExtSSFsize` as soon as they are read, as the review of the second part of plan Phase
  // 3, task 18, asked, which read `64 58 20 25 00 1F`, whose header is at least 249 bytes, ask for 9.
  let fewest = u32::try_from(fields_length.saturating_sub(1)).unwrap_or(u32::MAX);
  let (header_size, _) = fields.least_from(header_bits, fewest);
  let (size, whole) = fields.least_from(size_bits, header_size);
  let one_more = |value: u32| usize::try_from(value).ok()?.checked_add(1);
  let least = one_more(size).unwrap_or(usize::MAX);
  let size = whole.then_some(least);
  fields.verdict().unit(form.stored_header(fields_length), least, || {
    size.map_or(Unit::Invalid, Unit::Valid)
  })
}

/// DTS: the best of a run of frames in each form.
pub(crate) fn dts(view: &View) -> Evaluation {
  Evaluation::best([Form::Big, Form::Little, Form::FourteenBig, Form::FourteenLittle].map(|form| frames(view, form)))
}

/// A run of core frames in `form`, with extension substreams in 16-bit words.
fn frames(view: &View, form: Form) -> Evaluation {
  let smallest_core = form
    .stored(usize::try_from(DTS_SMALLEST_SIZE).unwrap_or_default().saturating_add(1))
    .unwrap_or(form.header());
  let smallest = if form.fourteen() {
    smallest_core
  } else {
    smallest_core.min(DTS_SMALL_SUBSTREAM_HEADER_LENGTH)
  };
  let shape = Shape::new(FRAME_RUN, smallest, form.header());
  run(view, 0, &shape, |view, offset, _| {
    let frame = core(view, offset, form);
    if form.fourteen() {
      frame
    } else {
      Unit::either(frame, substream(view, offset, form))
    }
  })
}
