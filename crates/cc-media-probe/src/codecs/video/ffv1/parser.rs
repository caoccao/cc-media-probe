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

//! RFC 9043, sections 3.8.1.1.1, 4.3 and 4.4: the representations of FFV1 that a container hands over, and the header
//! state of the reader. A configuration record's range-coded bytes end where its parity begins, its known length less
//! 4 bytes, so its fields are decoded only once the record is held whole, its end known, and its CRC is checked over it
//! whole: a remainder other than 0 is malformed, the fields decoded kept (the maintainer's choice at plan Phase 4, task
//! 7). A frame's parameters follow its `keyframe`, decoded as its bytes come, those past its known end read as 0; a
//! frame that is not a key frame holds none, and a later packet is read.

use super::constants::{CHARGE, INITIAL_STATE, PARITY_LENGTH};
use super::range::{Bytes, RangeDecoder, Slice};
use crate::Limit;
use crate::codecs::reading::{Fields, MapHeader, Record, Stop};
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::ffv1::Ffv1Values;
use crate::input::Budget;
use crate::utilities::{Crc32, FFV1_CRC};

/// The representations of FFV1 (plan section 4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
  /// A frame of version 0 or 1 from its first byte: a Matroska block, an ISO sample or an AVI chunk.
  Frame,
  /// A version 3 configuration record: Matroska private data, an ISO `glbl` box's payload or the extra bytes of an AVI
  /// stream format (section 4.3.3).
  ConfigurationRecord,
}

/// What the reader of FFV1's parameters established.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Ffv1Header {
  /// The fields read.
  pub(crate) values: Ffv1Values,
}

/// The bytes of a frame, as the record holds them, 0 past its known end.
struct FrameBytes<'record, 'bytes> {
  record: &'record mut Record<'bytes>,
}

impl Bytes for FrameBytes<'_, '_> {
  fn next(&mut self) -> Result<u8, Stop> {
    if self.record.beyond(self.record.position().saturating_add(1)) {
      Ok(0)
    } else {
      Ok(self.record.reader.byte()?)
    }
  }
}

impl Fields for Ffv1Header {
  type Format = Format;
  const CHARGE: usize = CHARGE;

  fn read(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    // An empty record holds no byte to decode, as an empty packet of another codec holds no field, and an empty stream
    // is never read.
    if record.known_end() == Some(0) {
      return Err(Stop::Short(1));
    }
    let values = &mut self.values;
    match format {
      Format::ConfigurationRecord => configuration_record(values, record),
      Format::Frame => {
        let stream = record.is_stream();
        let mut decoder = RangeDecoder::new(FrameBytes { record })?;
        let mut state = INITIAL_STATE;
        if !decoder.binary(&mut state)? {
          // A stream of frames states no boundary between them, so one that is not a key frame leaves no later frame to
          // read, as a VP8 stream's interframe does.
          return Err(if stream { Stop::Malformed } else { Stop::Absent });
        }
        values.keyframe = Some(true); // keyframe
        super::parameters::parameters(values, &mut decoder, false)
      }
    }
  }
}

/// Decodes a configuration record once it is held whole, and checks its CRC.
fn configuration_record(values: &mut Ffv1Values, record: &mut Record<'_>) -> Result<(), Stop> {
  let Some(length) = record.known_end() else {
    return Err(Stop::Resume(None));
  };
  // A record too short for its parity is malformed before any byte is read (the review of revision 209 of plan Phase
  // 4, task 7).
  if length < PARITY_LENGTH {
    return Err(Stop::Malformed);
  }
  let bytes = record.reader.take(length)?;
  let Some((coded, parity)) = length
    .checked_sub(PARITY_LENGTH)
    .and_then(|split| bytes.split_at_checked(split))
  else {
    return Err(Stop::Malformed);
  };
  let mut checksum = Crc32::new(&FFV1_CRC);
  checksum.update(bytes);
  let damaged = checksum.value() != 0;
  let mut decoder = RangeDecoder::new(Slice { rest: coded })?;
  let result = super::parameters::parameters(values, &mut decoder, true);
  if result.is_ok() {
    let stored: [u8; PARITY_LENGTH] = parity.try_into().map_err(|_| Stop::Malformed)?;
    values.crc_parity = Some(u32::from_be_bytes(stored)); // configuration_record_crc_parity
  }
  match result {
    Ok(()) | Err(Stop::Version) if damaged => Err(Stop::Malformed),
    result => result,
  }
}

impl MapHeader for Ffv1Header {
  type Output = VideoHeader;

  fn map(&self, _: bool, findings: &mut Vec<CodecFinding>, budget: Option<&mut Budget>) -> Result<VideoHeader, Limit> {
    Ok(super::map::parameters(&self.values, findings, budget.is_some()))
  }
}
