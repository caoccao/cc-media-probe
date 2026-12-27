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
//! One bounded record that a codec's parser reads (plan section 7.4), with its enclosing boundary when known, and
//! the stops of a read. The assembler keeps the prefix through the next field, never joining two packets. A stream
//! can drop a suffix as it passes over it unread. Variable fields are offsets into the caller's bounded record, copied
//! only when building details.

use super::span::Place;
use crate::utilities::{ByteReader, ReadError};

/// A stop while reading the next field.
pub(crate) enum Stop {
  Short(usize),
  /// Wait until the assembler holds this total from the start of the call, before reading on from the place of the
  /// wait: the bytes given after that place decide nothing, so that a later call given them again reads on
  /// (`Record::hold`; the review of revision 200 of plan Phase 4, task 6, part 6a).
  Hold(usize),
  /// A stream can release everything read. A packet can save the offset and resume there.
  /// Wait for another byte or a boundary. Bit fields may carry a partially used byte.
  Resume(Option<usize>),
  Malformed,
  Version,
  /// Well-formed data that holds no header, such as a frame that refers to earlier frames: a later packet may hold one
  /// (plan section 7.4, "Outcome").
  Absent,
}

impl From<ReadError> for Stop {
  fn from(error: ReadError) -> Self {
    match error {
      ReadError::Short { needed } => Self::Short(needed),
      ReadError::Invalid => Self::Malformed,
    }
  }
}

/// One record with its enclosing boundary when known.
pub(crate) struct Record<'bytes> {
  pub(crate) reader: ByteReader<'bytes>,
  length: Option<usize>,
  available: usize,
  buffered: usize,
  pub(super) stream: bool,
  pub(super) skipped: usize,
  /// The bytes passed over beyond this call's own, among those that the assembler holds after them.
  passed: usize,
  /// The bytes examined before a return to an earlier place, which this call examined although it no longer holds
  /// them (plan section 7.4, "Work units").
  pub(super) rewound: usize,
  /// Where a hold stopped the call before it returned to an earlier place to wait there, from its first byte.
  pub(super) waited: Option<usize>,
  /// Whether the call is the last that a limit or another end gives before it ends the stream (`Context::last`).
  last: bool,
}

impl<'bytes> Record<'bytes> {
  /// The record of `bytes` as a call at `place` reads it, from its first byte: a reader whose details are lists builds
  /// them by reading again the bytes that it parsed.
  pub(crate) fn again(bytes: &'bytes [u8], place: Place) -> Self {
    Self {
      reader: ByteReader::new(bytes.get(..place.available).unwrap_or(bytes)),
      length: place.length,
      available: place.available,
      buffered: place.buffered,
      stream: place.stream,
      skipped: 0,
      passed: 0,
      rewound: 0,
      waited: None,
      last: place.last,
    }
  }

  /// Position of the next byte after resuming. A stream releases the bytes already used.
  pub(crate) fn resume_offset(&self) -> usize {
    if self.stream { 0 } else { self.position() }
  }

  /// The place of the next byte, past the bytes passed over beyond this call's own.
  pub(crate) fn position(&self) -> usize {
    self.reader.position().saturating_add(self.passed)
  }

  /// Returns to `place`, earlier in this call's bytes, to wait there for `total` bytes from the start of this call,
  /// which the structure that starts there needs, a stream releasing the bytes before it, so that the next call reads
  /// that structure from its first byte with what the allowance then leaves: the bytes read since stay examined, so
  /// that the work units pay for the fields they gave, though a later call reads them again. No byte was passed over
  /// since `place`.
  pub(crate) fn wait_at(&mut self, place: ByteReader<'bytes>, total: usize) -> Stop {
    let released = if self.stream { place.position() } else { 0 };
    let read = self.reader.position().saturating_sub(place.position());
    self.rewound = self.rewound.saturating_add(read);
    self.reader = place;
    Stop::Resume(Some(total.saturating_sub(released)))
  }

  /// Waits at `place` as `wait_at` does, where this call passed over the first `passed` bytes after `place` with
  /// `skip`, since an earlier call examined them: returning before them undoes their skip rather than counting them as
  /// read again, so that a scan that a call resumes and then waits at its start pays for each byte once, however the
  /// bytes came (H.264's byte stream, the review of revision 214 of plan Phase 4, task 8).
  pub(crate) fn wait_after_skip(&mut self, place: ByteReader<'bytes>, passed: usize, total: usize) -> Stop {
    let stop = self.wait_at(place, total);
    self.skipped = self.skipped.saturating_sub(passed);
    self.rewound = self.rewound.saturating_sub(passed);
    stop
  }

  /// Waits at `place` as `wait_at` does for the `total` of a hold, `Stop::Hold`, that stopped the call where it is:
  /// the bytes given after this place decided nothing, so the call reports it as the place of its wait, and a later
  /// call given no more bytes than this one still reads on once the bytes held reach the total, as after a hold that
  /// waits where it stopped (plan section 7.4, "Bound on repeated work"; the review of revision 202 of plan Phase 4,
  /// task 6, part 6b).
  pub(crate) fn hold_at(&mut self, place: ByteReader<'bytes>, total: usize) -> Stop {
    self.hold_after_skip(place, 0, total)
  }

  /// Holds at `place` as `hold_at` does, where this call passed over the first `passed` bytes after `place` with
  /// `skip`, since an earlier call examined them, as `wait_after_skip` waits: an H.264 unit's header byte that an
  /// earlier call judged (the review of revision 218 of plan Phase 4, task 8).
  pub(crate) fn hold_after_skip(&mut self, place: ByteReader<'bytes>, passed: usize, total: usize) -> Stop {
    self.waited = Some(self.position());
    self.wait_after_skip(place, passed, total)
  }

  /// Read bit fields from the start, charging just the bytes loaded, including a partial final byte.
  pub(crate) fn bits(
    &mut self,
    remainder: crate::utilities::BitRemainder,
    read: impl FnOnce(&mut super::bits::Bits<'_>) -> Result<(), Stop>,
  ) -> Result<(), Stop> {
    let start = self.reader.position();
    let remaining = self.length.map(|length| length.saturating_sub(start));
    let buffered = self.buffered.saturating_sub(start);
    let mut fields = super::bits::Bits::new(self.reader.clone().rest(), buffered, remaining, remainder);
    let result = read(&mut fields);
    self.reader.skip(fields.loaded())?;
    // A bit reader started in a suffix counts from its own first byte. The assembler
    // subtracts the released prefix from a total relative to the whole delivery.
    match result {
      Err(Stop::Short(needed)) => Err(Stop::Short(start.saturating_add(needed))),
      other => other,
    }
  }

  /// Compare a signature as it arrives, stopping at its first differing byte.
  pub(crate) fn require(&mut self, signature: &[u8]) -> Result<(), Stop> {
    for &expected in signature {
      if self.reader.byte()? != expected {
        return Err(Stop::Malformed);
      }
    }
    Ok(())
  }

  /// A record with an optional suffix needs either one byte of it or proof of its absence.
  pub(crate) fn has_more(&self) -> Result<bool, Stop> {
    let position = self.position();
    if self.available > position {
      Ok(true)
    } else if let Some(length) = self.length {
      Ok(length > position)
    } else {
      Err(Stop::Resume(None))
    }
  }

  /// Whether the assembler holds bytes after this call's own, which the call's allowance cut.
  pub(crate) fn is_cut(&self) -> bool {
    self.buffered > self.available
  }

  /// Whether no later call reads on after this call's bytes: the allowance cut the call, or it is the last call, which
  /// whatever ends the stream gives on the bytes held, so that a parser judges what they establish there as the end of
  /// the data would (plan section 7.4, "Bound on repeated work"; the maintainer's choice at the review of revision 237
  /// of plan Phase 4, task 8; the review of revision 238).
  pub(crate) fn is_limited(&self) -> bool {
    self.is_cut() || self.last
  }

  /// A packet extent can prove a surplus before reading the body (plan section 7.4), by its known length or by the
  /// bytes that it holds, whatever the allowance. A stream has no declared length. It keeps all complete fields up to
  /// the extra byte in `exact_end`.
  pub(crate) fn at_most(&self, remaining: usize) -> Result<(), Stop> {
    if self.packet_least().is_some_and(|least| least > remaining) {
      Err(Stop::Malformed)
    } else {
      Ok(())
    }
  }

  /// The bytes from the next one to a packet's known end, none for a stream, which keeps every field before its end
  /// whatever the deliveries were (plan section 7.4).
  pub(crate) fn packet_room(&self) -> Option<usize> {
    let length = self.length.filter(|_| !self.stream)?;
    Some(length.saturating_sub(self.reader.position()))
  }

  /// The bytes from the next one that a packet holds at least: those to its known end, or those that the assembler
  /// holds, which a call counts without examining them, so that they show a surplus after a structure that must end the
  /// packet whatever the allowance (plan section 7.4; the fifth review of plan Phase 4, task 5, part 5c). None for a
  /// stream.
  pub(crate) fn packet_least(&self) -> Option<usize> {
    let end = self.length.unwrap_or(self.buffered);
    (!self.stream).then(|| end.saturating_sub(self.reader.position()))
  }

  /// The record's known end, a packet's or that of a stream that ended, from the start of this call; none while it is
  /// unknown. A structure whose decoding depends on where its bytes end, such as FFV1's range-coded configuration record
  /// (RFC 9043 section 3.8.1.1.1), waits for it.
  pub(crate) fn known_end(&self) -> Option<usize> {
    self.length
  }

  /// Whether the record is a stream, which releases what it passed over, rather than a packet.
  pub(crate) fn is_stream(&self) -> bool {
    self.stream
  }

  /// Whether the record's known end, a packet's or that of a stream that ended, comes before `total` bytes from the
  /// start of this call, so that a structure that claims them overruns the record.
  pub(crate) fn beyond(&self, total: usize) -> bool {
    self.length.is_some_and(|length| total > length)
  }

  /// Waits, in a stream whose end is still unknown, until the assembler holds `total` bytes from the start of this
  /// call, which a structure claims: the stream's end, which only its last call knows, could show the structure
  /// malformed before any field within it, so none is read before then, whatever the deliveries (plan section 7.4).
  pub(crate) fn hold(&self, total: usize) -> Result<(), Stop> {
    if self.stream { self.hold_any(total) } else { Ok(()) }
  }

  /// Waits as `hold` does in a packet whose length is still unknown too, as a compressed packet's is until its last
  /// delivery: a structure whose bytes no field reaches, such as a VP8 frame's first partition, gives no field after
  /// its claim until the record holds them or shows its end, which a packet's known length shows at the claim (the
  /// review of revision 199 of plan Phase 4, task 6, part 6a). In the last call, after which no byte comes, nothing
  /// waits: the walk reads the bytes held as those of a record that goes on, so that no such wait hides a fault that
  /// they show from whatever ends the stream (plan section 7.4, "Bound on repeated work"; the review of revision 253 of
  /// plan Phase 4, task 9).
  pub(crate) fn hold_any(&self, total: usize) -> Result<(), Stop> {
    if self.length.is_none() && !self.last && total > self.buffered {
      Err(Stop::Hold(total))
    } else {
      Ok(())
    }
  }

  /// The bytes from the next one to the record's end of a text, or of boxes, that states no length of its own, and
  /// whether they are all of it. Nothing of them is read before the record holds its end, so that however its bytes
  /// come the reader examines each once and gives the same: a record that is cut gives none of them. The last call
  /// alone reads the bytes held, so that a fault that they show ends the search (plan section 7.4, "Bound on repeated
  /// work"). An empty record holds nothing to read (WebVTT's header text was the first; plan Phase 4, task 10).
  pub(crate) fn text(&mut self) -> Result<(&'bytes [u8], bool), Stop> {
    if self.length == Some(0) {
      return Err(Stop::Short(1));
    }
    let end = self.length.unwrap_or(self.buffered.saturating_add(1));
    if end > self.buffered && !self.last {
      return Err(Stop::Hold(end));
    }
    let count = end.min(self.available).saturating_sub(self.reader.position());
    let whole = self.length.is_some_and(|length| length <= self.available);
    Ok((self.reader.take(count)?, whole))
  }

  /// The wait of a reader that `text` gave a part of its record, for the rest of it.
  pub(crate) fn more(&self) -> Stop {
    Stop::Short(self.after_all())
  }

  /// A total that no byte of the record held reaches: its known end, or the byte after those that this call was given.
  pub(crate) fn after_all(&self) -> usize {
    self.length.unwrap_or_default().max(self.available.saturating_add(1))
  }

  /// Require the fields to fill their enclosing record.
  pub(crate) fn exact_end(&self) -> Result<(), Stop> {
    if self.has_more()? { Err(Stop::Malformed) } else { Ok(()) }
  }

  /// The ending of the bytes after a header whose packet must hold it exactly, which a packet's known length, or a
  /// surplus that `at_most` finds, shows before the header's first field: a packet that the bytes after the header
  /// show malformed keeps no field either, `bare` taking the place of `values`, so that neither the deliveries nor the
  /// work allowed change what it keeps (plan section 7.4, the maintainer's choice at the third review of plan Phase 4,
  /// task 5, part 5b). A stream keeps every field before its end.
  pub(crate) fn settle_packet<Values>(
    &self,
    result: Result<(), Stop>,
    values: &mut Values,
    bare: Values,
  ) -> Result<(), Stop> {
    if !self.stream && matches!(result, Err(Stop::Malformed)) {
      *values = bare;
    }
    result
  }

  /// Pass over fixed padding or an opaque suffix without charging it as examined data.
  pub(crate) fn skip(&mut self, count: usize) -> Result<(), Stop> {
    self.reader.skip(count)?;
    self.skipped = self.skipped.saturating_add(count);
    Ok(())
  }

  /// Passes over `remaining` bytes of a walk as `skip_suffix` does, and says whether it passed any: a packet that does
  /// not hold them yet waits for them where the walk is, which a walk's `needs_only_length` gives the bytes held whole
  /// (plan section 7.4; the walks of AV1, DTS, AC-3, TrueHD, DV and Motion JPEG share it, R36).
  pub(crate) fn pass(&mut self, remaining: &mut usize) -> Result<bool, Stop> {
    let before = self.position();
    match self.skip_suffix(remaining) {
      Err(Stop::Short(total)) => Err(Stop::Resume(Some(total))),
      result => result.map(|()| self.position() > before),
    }
  }

  /// Pass over an unread suffix of `remaining` bytes, which need no examination: this call's bytes, then those that the
  /// assembler holds after them, which the work units need not pay for (plan section 7.4). In a stream, drop the prefix
  /// and the bytes passed over on each call, so that only the remaining length and the fields already read survive. A
  /// packet stays indivisible: its suffix is passed over whole or not at all.
  pub(crate) fn skip_suffix(&mut self, remaining: &mut usize) -> Result<(), Stop> {
    let held = self.buffered.saturating_sub(self.position());
    if !self.stream && held < *remaining {
      return Err(Stop::Short(self.position().saturating_add(*remaining)));
    }
    let within = (*remaining).min(self.available.saturating_sub(self.reader.position()));
    self.skip(within)?;
    let beyond = remaining.saturating_sub(within).min(held.saturating_sub(within));
    self.passed = self.passed.saturating_add(beyond);
    *remaining = remaining.saturating_sub(within).saturating_sub(beyond);
    if *remaining == 0 {
      Ok(())
    } else {
      Err(Stop::Resume(Some(1)))
    }
  }
}
