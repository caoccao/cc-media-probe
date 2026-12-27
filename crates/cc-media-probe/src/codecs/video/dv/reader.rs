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

//! `iec-61834-2.md` sections 2 to 7, SMPTE ST 314 sections 4.2 to 4.6 and RFC 6469 section 2.1: the reader of a DV
//! frame's first DIF sequence. The header block, the VAUX blocks and the audio blocks are read in place, each ID
//! checked for its section, the first DIF sequence, the first channel and its block number; the subcode and video
//! blocks are passed over unread, as are the packs of the VAUX blocks where `TF2` marks them invalid and those of the
//! audio blocks where `TF1` does, which leave their fields absent (the maintainer's choice at the review of revision
//! 206 of plan Phase 4, task 7). The header block names the system: consumer DV, whose frame is the 10 or 12 DIF
//! sequences of one channel, or the SMPTE formats, whose frame is those of one or two channels as the video source pack
//! names 4:1:1 or 4:2:2, or either where the walk reads none, which a packet's length shows at the header block where
//! `TF2` is set; any other is of a system that this version does not read, at the header block or at the video source
//! pack, where the walk stops (the maintainer's choice at plan Phase 4, task 7; the review of revision 207). The first video source, video source control and audio source
//! packs are read, each found by its header among the sequence's packs in consumer DV, since the sources give no
//! place to its packs, and at its place in the SMPTE formats, packs 39 and 40 of the VAUX blocks and pack 3 of the
//! audio blocks (SMPTE ST 314 sections 4.5.2 and 4.6.2.3; the review of revision 208). A packet must hold the frame
//! exactly, so one of another length is malformed where the system shows the
//! frame's size; a stream, or a packet whose length comes late, waits there for the frame, or a byte past it in a
//! packet, or its end, so that every delivery stops where the whole does (plan section 7.4).
//!
//! The walk passes the bytes between the blocks that it reads over without examining them, in a stream piece by piece,
//! and a call whose allowance cut its bytes, and which passed bytes over, stops at the next block that it reads, so that
//! the work units pay for the bytes read alone (plan section 7.4, "Work units"; the review of revision 206 of plan
//! Phase 4, task 7). A block that a delivery cuts is read again from its first byte, a stream releasing the bytes
//! before it.

use super::constants::{
  APPLICATION_MASK, AUDIO_DATA, AUDIO_MODE_MASK, AUDIO_SECTION, AUDIO_SOURCE, BEFORE_AUDIO, BIT_FIVE, BIT_FOUR,
  BIT_SIX, BLOCK_DATA, BLOCK_LENGTH, CHANNEL_BIT, CHANNEL_MODE_SHIFT, FRAME_SIZE_MASK, HEADER_DATA, HEADER_PASSED,
  HEADER_SECTION, HIGH_BIT, IDENTIFIER_LENGTH, LAST_AUDIO_BLOCK, PACK_LENGTH, SAMPLING_SHIFT, SECTION_SHIFT,
  SEQUENCE_LENGTH, SEQUENCE_SHIFT, SEQUENCES_525, SEQUENCES_625, SIGNAL_TYPE_MASK, SMPTE_AUDIO_SOURCE,
  SMPTE_VIDEO_CONTROL, SMPTE_VIDEO_SOURCE, THREE_BIT_MASK, TWO_CHANNELS, VAUX_BLOCKS, VAUX_OFFSET, VAUX_PACKS,
  VAUX_RESERVED, VAUX_SECTION, VIDEO_RUN, VIDEO_SOURCE, VIDEO_SOURCE_CONTROL,
};
use super::parser::{DvHeader, Stage};
use crate::codecs::reading::{Record, Stop};
use crate::details::dv::DvValues;
use crate::details::dv::constants::{CONSUMER, FOUR_ONE_ONE, FOUR_TWO_TWO, SMPTE};

impl DvHeader {
  /// The header block, from the frame's first byte, and the frame that it claims.
  pub(super) fn header(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    identified(record, HEADER_SECTION, 0)?;
    let [sequence, track, audio, video, subcode] = record.reader.array::<HEADER_DATA>()?; // bytes 3 to 7
    let values = &mut self.values;
    let twelve = sequence & HIGH_BIT != 0; // DSF
    values.sequence_flag = Some(twelve);
    values.track_application_identifier = Some(track & APPLICATION_MASK); // APT
    values.audio_application_identifier = Some(audio & APPLICATION_MASK); // AP1
    values.video_application_identifier = Some(video & APPLICATION_MASK); // AP2
    values.subcode_application_identifier = Some(subcode & APPLICATION_MASK); // AP3
    values.audio_transmitting_flag = Some(audio & HIGH_BIT != 0); // TF1
    values.video_transmitting_flag = Some(video & HIGH_BIT != 0); // TF2
    values.subcode_transmitting_flag = Some(subcode & HIGH_BIT != 0); // TF3
    let channel = channel(twelve);
    match track & APPLICATION_MASK {
      CONSUMER => claim(record, channel)?,
      SMPTE => {
        if record.beyond(channel) {
          return Err(Stop::Malformed);
        }
        record.hold_any(channel)?;
        if values.video_transmitting_flag == Some(true) {
          // The walk reads no video source pack, so the frame is one channel's or two channels' already (the review
          // of revision 207).
          either(record, channel)?;
        }
      }
      _ => return Err(Stop::Version),
    }
    self.blocks = 1;
    self.pass(HEADER_PASSED, record.resume_offset());
    Ok(())
  }

  /// The walk from its place over the bytes that it passes and the blocks that it reads, to the last audio block.
  pub(super) fn walk(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let mut passed = false;
    loop {
      match self.stage {
        Stage::Passing => {
          let passing = record.pass(&mut self.remaining);
          self.resume = record.resume_offset();
          passed = passing? || passed;
          self.stage = Stage::Between;
        }
        Stage::Between => {
          if passed && record.is_cut() {
            return Err(Stop::Resume(None));
          }
          self.block(record)?;
        }
        Stage::Start | Stage::Done | Stage::Stopped => return Ok(()),
      }
    }
  }

  /// Passes `count` bytes over from the walk's place, where a packet resumes at `resume`.
  fn pass(&mut self, count: usize, resume: usize) {
    (self.stage, self.remaining, self.resume) = (Stage::Passing, count, resume);
  }

  /// The next block that the walk reads, a VAUX block or an audio block, read again from its first byte after a wait.
  fn block(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let start = record.reader.clone();
    let read = if self.blocks <= VAUX_BLOCKS {
      self.vaux(record)
    } else {
      self.audio(record)
    };
    let passing = match read {
      Ok(passing) => passing,
      Err(Stop::Short(total)) => return Err(record.wait_at(start, total)),
      Err(Stop::Hold(total)) => return Err(record.hold_at(start, total)),
      Err(stop) => return Err(stop),
    };
    self.blocks = self.blocks.saturating_add(1);
    match passing {
      Some(count) => self.pass(count, record.resume_offset()),
      None => self.end(Stage::Done),
    }
    Ok(())
  }

  /// A VAUX block, its packs read unless `TF2` marks them invalid, and the bytes to pass over after it. An SMPTE
  /// format's video source pack decides its frame at its place, where the walk reads it (the review of revision 208).
  fn vaux(&mut self, record: &mut Record<'_>) -> Result<Option<usize>, Stop> {
    let number = self.blocks.saturating_sub(1);
    // The frame's bytes before this call's first: none in packet mode, which offers the packet from its start, and
    // those before this block that a stream released.
    let block = VAUX_OFFSET.saturating_add(BLOCK_LENGTH.saturating_mul(usize::from(number)));
    let base = block.saturating_sub(record.position());
    identified(record, VAUX_SECTION, number)?;
    if self.values.video_transmitting_flag == Some(true) {
      return Ok(Some(BLOCK_DATA));
    }
    let smpte = self.values.track_application_identifier == Some(SMPTE);
    let first = usize::from(number).saturating_mul(VAUX_PACKS);
    for index in 0..VAUX_PACKS {
      let pack = record.reader.array::<PACK_LENGTH>()?; // PC0 to PC4
      let place = first.saturating_add(index);
      video_pack(&mut self.values, pack, place, smpte);
      if smpte && place == SMPTE_VIDEO_SOURCE {
        smpte_frame(&self.values, record, base)?;
      }
    }
    Ok(Some(VAUX_RESERVED))
  }

  /// An audio block, its pack read unless `TF1` marks it invalid, and the bytes to pass over after it, none after the
  /// last.
  fn audio(&mut self, record: &mut Record<'_>) -> Result<Option<usize>, Stop> {
    let number = self.blocks.saturating_sub(BEFORE_AUDIO);
    let values = &mut self.values;
    let smpte = values.track_application_identifier == Some(SMPTE);
    identified(record, AUDIO_SECTION, number)?;
    let rest = if values.audio_transmitting_flag == Some(true) {
      BLOCK_DATA
    } else {
      let pack = record.reader.array::<PACK_LENGTH>()?; // PC0 to PC4
      audio_pack(values, pack, number, smpte);
      AUDIO_DATA
    };
    Ok((number < LAST_AUDIO_BLOCK).then(|| rest.saturating_add(VIDEO_RUN)))
  }
}

/// The bytes of a channel of a frame of the 625/50 system, `twelve` DIF sequences, or of the 525/60 system.
fn channel(twelve: bool) -> usize {
  SEQUENCE_LENGTH.saturating_mul(if twelve { SEQUENCES_625 } else { SEQUENCES_525 })
}

/// Reads a DIF block's ID, which must name `section`, the first DIF sequence, the first channel and block `number`.
fn identified(record: &mut Record<'_>, section: u8, number: u8) -> Result<(), Stop> {
  let [first, second, block] = record.reader.array::<IDENTIFIER_LENGTH>()?; // SCT, Dseq, FSC, DBN
  let matches = first >> SECTION_SHIFT == section && second >> SEQUENCE_SHIFT == 0 && second & CHANNEL_BIT == 0;
  if matches && block == number {
    Ok(())
  } else {
    Err(Stop::Malformed)
  }
}

/// The frame of `size` bytes from this call's first byte, which a packet must hold exactly: a record whose known end
/// comes before it, or a packet that holds more, is malformed, and a stream, or a packet whose length comes late, waits
/// for the frame, or for a byte past it in a packet, or for its end.
fn claim(record: &mut Record<'_>, size: usize) -> Result<(), Stop> {
  if record.beyond(size) {
    return Err(Stop::Malformed);
  }
  let reach = if record.is_stream() {
    size
  } else {
    size.saturating_add(1)
  };
  record.hold_any(reach)?;
  record.at_most(size.saturating_sub(record.position()))
}

/// The frame of an SMPTE format whose video source pack the walk did not read: one channel's of `channel` bytes, or two
/// channels', which a packet must hold exactly, so that one of another length is malformed, and one whose length comes
/// late waits for its end or for a byte past the larger; a stream, which holds the smaller, waits for nothing more (the
/// review of revision 206 of plan Phase 4, task 7). In the last call, where nothing waits, a frame whose end did not
/// show is malformed only where it holds that byte.
fn either(record: &Record<'_>, channel: usize) -> Result<(), Stop> {
  if record.is_stream() {
    return Ok(());
  }
  let double = channel.saturating_mul(TWO_CHANNELS);
  record.hold_any(double.saturating_add(1))?;
  match record.known_end() {
    Some(length) if length != channel && length != double => Err(Stop::Malformed),
    _ => record.at_most(double.saturating_sub(record.position())),
  }
}

/// The frame of an SMPTE format that its video source pack shows, one channel's for 4:1:1 or two channels' for 4:2:2, of
/// `base` bytes before this call's first; a source pack of another type is of a format that this version does not read,
/// where the walk stops, and none leaves either (the reviews of revisions 207 to 209).
fn smpte_frame(values: &DvValues, record: &mut Record<'_>, base: usize) -> Result<(), Stop> {
  let channel = channel(values.sequence_flag == Some(true));
  match values.video_signal_type {
    Some(FOUR_ONE_ONE) => claim(record, channel.saturating_sub(base)),
    Some(FOUR_TWO_TWO) => claim(record, channel.saturating_mul(TWO_CHANNELS).saturating_sub(base)),
    Some(_) => Err(Stop::Version),
    // No source pack at pack 39: one channel's frame or two channels' (the review of revision 209).
    None => either(record, channel),
  }
}

/// Keeps the fields of the first video source pack and of the first video source control pack: anywhere among the
/// packs of consumer DV, whose sources give no place to them, and at packs 39 and 40, `place`, in the SMPTE formats
/// (SMPTE ST 314 section 4.5.2; the review of revision 208).
fn video_pack(values: &mut DvValues, [header, _, second, third, _]: [u8; PACK_LENGTH], place: usize, smpte: bool) {
  let at = |fixed: usize| !smpte || place == fixed;
  if header == VIDEO_SOURCE && at(SMPTE_VIDEO_SOURCE) && values.video_signal_type.is_none() {
    values.fifty_field_system = Some(third & BIT_FIVE != 0); // 50/60
    values.video_signal_type = Some(third & SIGNAL_TYPE_MASK); // STYPE
  } else if header == VIDEO_SOURCE_CONTROL && at(SMPTE_VIDEO_CONTROL) && values.display_mode.is_none() {
    values.display_mode = Some(second & THREE_BIT_MASK); // DISP
    values.frame_field_flag = Some(third & HIGH_BIT != 0); // FF
    values.first_field_flag = Some(third & BIT_SIX != 0); // FS
    values.frame_change_flag = Some(third & BIT_FIVE != 0); // FC
    values.interlace_flag = Some(third & BIT_FOUR != 0); // IL
  }
}

/// Keeps the fields of the first audio source pack: anywhere among the audio blocks of consumer DV, and in audio block
/// 3, `number`, in the SMPTE formats (SMPTE ST 314 section 4.6.2.3; the review of revision 208).
fn audio_pack(
  values: &mut DvValues,
  [header, first, second, third, fourth]: [u8; PACK_LENGTH],
  number: u8,
  smpte: bool,
) {
  let placed = !smpte || number == SMPTE_AUDIO_SOURCE;
  if header != AUDIO_SOURCE || !placed || values.sampling_frequency.is_some() {
    return;
  }
  values.locked_mode_flag = Some(first & HIGH_BIT != 0); // LF
  values.audio_frame_size = Some(first & FRAME_SIZE_MASK); // AF SIZE
  values.channel_mode = Some(second >> CHANNEL_MODE_SHIFT); // CHN, or the consumer channel mode
  values.audio_mode = Some(second & AUDIO_MODE_MASK); // AUDIO MODE
  values.audio_fifty_field_system = Some(third & BIT_FIVE != 0); // 50/60
  values.audio_signal_type = Some(third & SIGNAL_TYPE_MASK); // STYPE
  values.sampling_frequency = Some((fourth >> SAMPLING_SHIFT) & THREE_BIT_MASK); // SMP
  values.quantization = Some(fourth & THREE_BIT_MASK); // QU
}
