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

//! ITU-T H.262, sections 6.2.2 to 6.2.2.5 and 6.3.1, with the description of ISO/IEC 11172-2: the reader of the
//! sequence header and of the extensions and user data after it, to the next start code that is neither. A sequence
//! extension at once after the header shows MPEG-2, and any other start code MPEG-1, as does a configuration's end; a
//! video sequence's end shows neither. After the sequence extension, the display and scalable extensions are read, each
//! once, the reserved extensions and the user data passed over to the next start code, as "the decoder shall discard
//! all subsequent data until the next start code" of a reserved one (section 6.3.1); a second sequence extension there
//! is malformed, as "each type of extension shall not occur more than once", and so is an extension that Table 6-2
//! defines for another place, as "the set of allowed extensions is different at each different point" (section 6.3.1;
//! the review of revision 207 of plan Phase 4, task 7). A picture or a group of pictures, or the record's end, ends the
//! header, and so does a sequence end in MPEG-1, while in MPEG-2 "there shall be at least one coded picture" before it
//! (section 6.3.1); any other start code is malformed there. A
//! structure that a delivery cuts is read again from its first byte after a wait, and the search between them keeps its
//! place, a stream releasing the bytes before either, so that a call reads no byte that an earlier call read but those
//! of the structure that it waits for (plan section 7.4, "Bound on repeated work"; the review of revision 206 of plan
//! Phase 4, task 7).

use super::constants::{
  DISPLAY_EXTENSION, EXTENSION, GROUP, LOWER_LAYER_SIZE_BITS, PICTURE, RESERVED_EXTENSIONS, SCALABLE_EXTENSION,
  SEQUENCE_END, SEQUENCE_EXTENSION, SPATIAL_SCALABILITY, SUBSAMPLING_FACTORS_BITS, TEMPORAL_MUX_BITS,
  TEMPORAL_SCALABILITY, USER_DATA,
};
use super::parser::{Extensions, Format, MpegVideoHeader, Stage, Version};
use super::scan::Scan;
use crate::codecs::reading::{Bits, Record, Stop};
use crate::details::mpeg_video::MpegVideoValues;
use crate::details::mpeg_video::constants::{
  BIT_RATE_EXTENSION_BITS, BIT_RATE_VALUE_BITS, BUFFER_SIZE_EXTENSION_BITS, BUFFER_SIZE_VALUE_BITS, CODE_BITS,
  CODE_POINT_BITS, DISPLAY_SIZE_BITS, FRAME_RATE_DENOMINATOR_BITS, IDENTIFIER_BITS, LAYER_BITS, MATRIX_BITS, PAIR_BITS,
  PROFILE_AND_LEVEL_BITS, SIZE_VALUE_BITS, VIDEO_FORMAT_BITS,
};
use crate::utilities::BitRemainder;

impl MpegVideoHeader {
  /// The structure whose start code the walk read, read again from its first byte after a wait, and the search for the
  /// start code after it.
  pub(super) fn structure(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let start = record.reader.clone();
    let (values, version) = (&mut self.values, &mut self.version);
    let read = self.read;
    let stage = self.stage;
    let mut identifier = None;
    let result = record.bits(BitRemainder::default(), |bits| match stage {
      Stage::Header => sequence_header(values, bits),
      Stage::SequenceExtension => sequence_extension(values, version, bits),
      _ => {
        identifier = later_extension(values, bits, read)?;
        Ok(())
      }
    });
    match result {
      Err(Stop::Short(total)) => return Err(record.wait_at(start, total)),
      result => result?,
    }
    self.read.display = self.read.display || identifier == Some(DISPLAY_EXTENSION);
    self.read.scalable = self.read.scalable || identifier == Some(SCALABLE_EXTENSION);
    // The sequence header, the sequence extension and the extensions read end with `next_start_code()`.
    self.aligned = stage != Stage::LaterExtension || identifier.is_some();
    (self.stage, self.scan, self.resume) = (Stage::Trailing, Scan::default(), record.resume_offset());
    Ok(())
  }

  /// The start code after the sequence header or a structure after it, which shows the codec after the header, begins
  /// an extension to read, is passed over with the user data or another extension's data, or ends the header.
  pub(super) fn trailing(&mut self, format: Format, record: &mut Record<'_>) -> Result<(), Stop> {
    let code = self.scanned(record, self.aligned)?;
    self.resume = record.resume_offset();
    let next = match (self.version, code) {
      // The sequence extension's identifier shows MPEG-2, once read.
      (None, Some(EXTENSION)) => Stage::SequenceExtension,
      (Some(Version::Mpeg2), Some(EXTENSION)) => Stage::LaterExtension,
      (version, code) => {
        // Any start code but an extension's after the header shows MPEG-1, as a configuration's end does, once the
        // syntax allows it there (the review of revision 208 of plan Phase 4, task 7).
        let shown = version.or(match (code, format) {
          (Some(_), _) | (None, Format::Configuration(_)) => Some(Version::Mpeg1),
          (None, Format::Sequence(_)) => None,
        });
        match code {
          Some(SEQUENCE_END) if shown == Some(Version::Mpeg2) => return Err(Stop::Malformed),
          Some(EXTENSION | USER_DATA) => {
            (self.version, self.aligned) = (shown, false);
            return Ok(());
          }
          None | Some(PICTURE | GROUP | SEQUENCE_END) => {
            self.version = shown;
            self.end(Stage::Done);
            return Ok(());
          }
          Some(_) => return Err(Stop::Malformed),
        }
      }
    };
    self.stage = next;
    Ok(())
  }
}

/// A marker bit, which "shall be set to '1'" (section 6.3.3).
fn marker(bits: &mut Bits<'_>) -> Result<(), Stop> {
  if bits.flag()? { Ok(()) } else { Err(Stop::Malformed) }
}

/// The zero bits of `next_start_code()` to the next byte boundary.
fn aligned(bits: &mut Bits<'_>) -> Result<(), Stop> {
  let padding = bits.remainder().unread();
  if padding > 0 && bits.read::<u8>(padding)? != 0 {
    return Err(Stop::Malformed);
  }
  Ok(())
}

/// `sequence_header()` after its start code (section 6.2.2.1), each field kept as it is read.
fn sequence_header(values: &mut MpegVideoValues, bits: &mut Bits<'_>) -> Result<(), Stop> {
  values.horizontal_size_value = Some(bits.read(SIZE_VALUE_BITS)?); // horizontal_size_value
  values.vertical_size_value = Some(bits.read(SIZE_VALUE_BITS)?); // vertical_size_value
  values.aspect_ratio_information = Some(bits.read(CODE_BITS)?); // aspect_ratio_information
  values.frame_rate_code = Some(bits.read(CODE_BITS)?); // frame_rate_code
  values.bit_rate_value = Some(bits.read(BIT_RATE_VALUE_BITS)?); // bit_rate_value
  marker(bits)?; // marker_bit
  values.video_buffering_verifier_buffer_size_value = Some(bits.read(BUFFER_SIZE_VALUE_BITS)?); // vbv_buffer_size_value
  values.constrained_parameters_flag = Some(bits.flag()?); // constrained_parameters_flag
  let intra = bits.flag()?; // load_intra_quantiser_matrix
  values.load_intra_quantizer_matrix = Some(intra);
  if intra {
    bits.skip(MATRIX_BITS)?; // intra_quantiser_matrix
  }
  let non_intra = bits.flag()?; // load_non_intra_quantiser_matrix
  values.load_non_intra_quantizer_matrix = Some(non_intra);
  if non_intra {
    bits.skip(MATRIX_BITS)?; // non_intra_quantiser_matrix
  }
  Ok(())
}

/// `sequence_extension()` after its start code (section 6.2.2.3), whose identifier must be the Sequence Extension ID,
/// which shows MPEG-2 (the review of revision 208 of plan Phase 4, task 7).
fn sequence_extension(
  values: &mut MpegVideoValues,
  version: &mut Option<Version>,
  bits: &mut Bits<'_>,
) -> Result<(), Stop> {
  if bits.read::<u8>(IDENTIFIER_BITS)? != SEQUENCE_EXTENSION {
    return Err(Stop::Malformed);
  }
  *version = Some(Version::Mpeg2);
  values.profile_and_level_indication = Some(bits.read(PROFILE_AND_LEVEL_BITS)?); // profile_and_level_indication
  values.progressive_sequence = Some(bits.flag()?); // progressive_sequence
  values.chroma_format = Some(bits.read(PAIR_BITS)?); // chroma_format
  values.horizontal_size_extension = Some(bits.read(PAIR_BITS)?); // horizontal_size_extension
  values.vertical_size_extension = Some(bits.read(PAIR_BITS)?); // vertical_size_extension
  values.bit_rate_extension = Some(bits.read(BIT_RATE_EXTENSION_BITS)?); // bit_rate_extension
  marker(bits)?; // marker_bit
  values.video_buffering_verifier_buffer_size_extension = Some(bits.read(BUFFER_SIZE_EXTENSION_BITS)?); // vbv_buffer_size_extension
  values.low_delay = Some(bits.flag()?); // low_delay
  values.frame_rate_extension_numerator = Some(bits.read(PAIR_BITS)?); // frame_rate_extension_n
  values.frame_rate_extension_denominator = Some(bits.read(FRAME_RATE_DENOMINATOR_BITS)?); // frame_rate_extension_d
  Ok(())
}

/// An extension after the sequence extension (section 6.2.2.2.1), and its identifier where the reader read it: the
/// display or the scalable extension, read once each, as the extensions that the walk `read` show, or another, whose
/// data is passed over where Table 6-2 reserves its identifier; a second sequence extension, a second display or
/// scalable extension, or one that Table 6-2 defines for another place, is malformed (section 6.3.1).
fn later_extension(values: &mut MpegVideoValues, bits: &mut Bits<'_>, read: Extensions) -> Result<Option<u8>, Stop> {
  let identifier: u8 = bits.read(IDENTIFIER_BITS)?; // extension_start_code_identifier
  let refused = match identifier {
    DISPLAY_EXTENSION => read.display,
    SCALABLE_EXTENSION => read.scalable,
    _ if RESERVED_EXTENSIONS.contains(&identifier) => return Ok(None),
    _ => true,
  };
  if refused {
    return Err(Stop::Malformed);
  }
  if identifier == DISPLAY_EXTENSION {
    display_extension(values, bits)?;
  } else {
    scalable_extension(values, bits)?;
  }
  aligned(bits)?;
  Ok(Some(identifier))
}

/// `sequence_display_extension()` after its identifier (section 6.2.2.4).
fn display_extension(values: &mut MpegVideoValues, bits: &mut Bits<'_>) -> Result<(), Stop> {
  values.video_format = Some(bits.read(VIDEO_FORMAT_BITS)?); // video_format
  let described = bits.flag()?; // colour_description
  values.color_description = Some(described);
  if described {
    values.color_primaries = Some(bits.read(CODE_POINT_BITS)?); // colour_primaries
    values.transfer_characteristics = Some(bits.read(CODE_POINT_BITS)?); // transfer_characteristics
    values.matrix_coefficients = Some(bits.read(CODE_POINT_BITS)?); // matrix_coefficients
  }
  values.display_horizontal_size = Some(bits.read(DISPLAY_SIZE_BITS)?); // display_horizontal_size
  marker(bits)?; // marker_bit
  values.display_vertical_size = Some(bits.read(DISPLAY_SIZE_BITS)?); // display_vertical_size
  Ok(())
}

/// `sequence_scalable_extension()` after its identifier (section 6.2.2.5): its mode and layer kept, the fields of
/// spatial and temporal scalability passed over but spatial scalability's marker bit, which is checked (the review of
/// revision 206 of plan Phase 4, task 7).
fn scalable_extension(values: &mut MpegVideoValues, bits: &mut Bits<'_>) -> Result<(), Stop> {
  let mode = bits.read(PAIR_BITS)?; // scalable_mode
  values.scalable_mode = Some(mode);
  values.layer_identifier = Some(bits.read(LAYER_BITS)?); // layer_id
  if mode == SPATIAL_SCALABILITY {
    bits.skip(LOWER_LAYER_SIZE_BITS)?; // lower_layer_prediction_horizontal_size
    marker(bits)?; // marker_bit
    bits.skip(LOWER_LAYER_SIZE_BITS)?; // lower_layer_prediction_vertical_size
    bits.skip(SUBSAMPLING_FACTORS_BITS)?; // horizontal_subsampling_factor_m to vertical_subsampling_factor_n
  } else if mode == TEMPORAL_SCALABILITY {
    let multiplexed = bits.flag()?; // picture_mux_enable
    if multiplexed {
      bits.skip(1)?; // mux_to_progressive_sequence
    }
    bits.skip(TEMPORAL_MUX_BITS)?; // picture_mux_order, picture_mux_factor
  }
  Ok(())
}
