/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! MPEG audio frames (`iso-iec-11172-3.md`, sections 2 to 5; `iso-iec-13818-3.md`, the 72 of a low-sampling-frequency
//! Layer III frame), ADTS frames (`iso-iec-13818-7.md`, section 2) and the ADIF header (`iso-iec-13818-7.md`,
//! section 3) (`docs/design/detection.md` sections 3 and 6): runs of frames whose headers agree, each found where the
//! last one's length ends, as the description says ("check a compatible header at the predicted boundary"), and the
//! ADIF header, a certain signature.

use crate::detect::constants::audio::{
  ADIF_FIXED_BITS, ADIF_MAGIC, ADTS_BLOCK_CHECK_LENGTH, ADTS_BLOCK_POSITION_LENGTH, ADTS_BLOCKS_BITS,
  ADTS_CHANNEL_BITS, ADTS_FIXED_HEADER_LENGTH, ADTS_FLAG_BITS, ADTS_FULLNESS_BITS, ADTS_LAYER_BITS, ADTS_LENGTH_BITS,
  ADTS_PROFILE_BITS, ADTS_PROTECTED_HEADER_LENGTH, ADTS_RATE_BITS, ADTS_RESERVED_PROFILE, ADTS_SYNCHRONIZATION,
  ADTS_SYNCHRONIZATION_BITS, COPYRIGHT_IDENTIFIER_BITS, FRAME_RUN, LARGEST_ADTS_RATE_INDEX, LAYER_BITS, LAYER_ONE,
  LAYER_ONE_FACTOR, LAYER_ONE_SLOT, LAYER_RESERVED, LAYER_THREE, LAYER_TWO, LAYER_TWO_MONO_RATES,
  LAYER_TWO_STEREO_RATES, LOW_RATE_LAYER_THREE_FACTOR, MODE_BITS, MPEG_AUDIO_HEADER_LENGTH, MPEG_AUDIO_SYNCHRONIZATION,
  MPEG_AUDIO_SYNCHRONIZATION_BITS, MPEG_ONE, MPEG_TWO, MPEG_TWO_ADTS, MPEG_TWO_RESERVED_RATE_INDEX,
  ONE_BYTE_SLOT_FACTOR, RATE_BITS, RATE_FREE, RATE_INVALID, RATES_PER_KILOBIT, RESERVED_EMPHASIS, SAMPLE_RATE_BITS,
  SAMPLE_RATE_RESERVED, SINGLE_CHANNEL, SMALLEST_RATE_INDEX, TRAILING_BITS, VERSION_BITS,
};
use crate::detect::constants::tables::{
  MPEG_AUDIO_BIT_RATES, MPEG_AUDIO_SAMPLE_RATES, MPEG_ONE_LAYER_ONE, MPEG_ONE_LAYER_THREE, MPEG_ONE_LAYER_TWO,
  MPEG_TWO_LAYER_ONE, MPEG_TWO_LAYERS_TWO_AND_THREE,
};
use crate::detect::evaluation::Evaluation;
use crate::detect::fields::Fields;
use crate::detect::level::Level;
use crate::detect::run::{Shape, Unit, run};
use crate::detect::view::View;

/// The fields that consecutive MPEG audio frames share.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Shared {
  version: u32,
  layer: u32,
  rate: u32,
}

/// The fields of a header that the frames share, as far as they were read.
#[derive(Clone, Copy, Default)]
struct Known {
  version: Option<u32>,
  layer: Option<u32>,
  rate: Option<u32>,
}

/// The values that a field can take: the one read, or else each of `all`.
fn values(read: Option<u32>, all: impl Iterator<Item = u32>) -> impl Iterator<Item = u32> {
  read.into_iter().chain(all.filter(move |_| read.is_none()))
}

/// The least frame that the fields read allow, each field lacked taken at the value that gives the least: the version,
/// the layer, the sample rate, the bit rate index and the padding.
fn least_frame(known: Known, index: Option<u32>, padding: Option<u32>) -> Option<usize> {
  let Known { version, layer, rate } = known;
  let mut least: Option<usize> = None;
  for version in values(version, [MPEG_ONE, MPEG_TWO].into_iter()) {
    for layer in values(layer, [LAYER_ONE, LAYER_TWO, LAYER_THREE].into_iter()) {
      for rate in values(rate, 0..SAMPLE_RATE_RESERVED) {
        for index in values(index, SMALLEST_RATE_INDEX..RATE_INVALID) {
          let length = frame_length(Shared { version, layer, rate }, index, padding.unwrap_or_default());
          least = least.into_iter().chain(length).min();
        }
      }
    }
  }
  least
}

/// MPEG audio: a run of frames whose version, layer and sample rate agree. A version of 0, the later "MPEG 2.5"
/// extension, is not one: no approved source gives its Layer III frame's duration. The fields read of a header fix
/// the least frame, its own and a later one's, as soon as they are read, as the fourth review of the proposal asked,
/// which read a tag and `FF FB`, MPEG-1 Layer III, whose least frame is 96 bytes, ask for 34.
pub(crate) fn mpeg_audio(view: &View) -> Evaluation {
  let smallest = least_frame(Known::default(), None, None).unwrap_or(MPEG_AUDIO_HEADER_LENGTH);
  let shape = Shape::new(FRAME_RUN, smallest, MPEG_AUDIO_HEADER_LENGTH);
  let mut first: Option<Shared> = None;
  run(view, 0, &shape, |view, offset, _| {
    let mut fields = Fields::at(view, offset, MPEG_AUDIO_HEADER_LENGTH);
    fields.expect(MPEG_AUDIO_SYNCHRONIZATION_BITS, MPEG_AUDIO_SYNCHRONIZATION);
    let version = fields.read_agreeing(VERSION_BITS, first.map(|first| first.version));
    fields.check(version.map(|version| version == MPEG_ONE || version == MPEG_TWO));
    let layer = fields.read_agreeing(LAYER_BITS, first.map(|first| first.layer));
    fields.check(layer.map(|layer| layer != LAYER_RESERVED));
    fields.skip(1);
    let bit_rate = fields.read(RATE_BITS);
    fields.check(bit_rate.map(|bit_rate| bit_rate != RATE_FREE && bit_rate != RATE_INVALID));
    let rate = fields.read_agreeing(SAMPLE_RATE_BITS, first.map(|first| first.rate));
    fields.check(rate.map(|rate| rate != SAMPLE_RATE_RESERVED));
    let padding = fields.read(1);
    fields.skip(1);
    let mode = fields.read(MODE_BITS);
    fields.skip(TRAILING_BITS);
    let emphasis = fields.read(MODE_BITS);
    fields.check(emphasis.map(|emphasis| emphasis != RESERVED_EMPHASIS));
    if let (Some(MPEG_ONE), Some(LAYER_TWO), Some(index), Some(mode)) = (version, layer, bit_rate, mode) {
      let kilobits = bit_rate_of(MPEG_ONE, LAYER_TWO, index);
      let refused = if mode == SINGLE_CHANNEL {
        LAYER_TWO_STEREO_RATES
      } else {
        LAYER_TWO_MONO_RATES
      };
      fields.check(kilobits.map(|kilobits| !refused.contains(&kilobits)));
    }
    // The fields read fix the least frame that a later one can be, which shares the first frame's version, layer and
    // sample rate, before the header is whole, as the third review of the proposal asked, which read a tag and three
    // bytes of a header under a limit ask for 455 where the least is 535; and the least that this frame can be.
    let known = Known {
      version: version.or(first.map(|first| first.version)),
      layer: layer.or(first.map(|first| first.layer)),
      rate: rate.or(first.map(|first| first.rate)),
    };
    if let Some(later) = least_frame(known, None, None) {
      shape.narrow(later);
    }
    let least = least_frame(known, bit_rate, padding).unwrap_or(MPEG_AUDIO_HEADER_LENGTH);
    fields.verdict().unit(MPEG_AUDIO_HEADER_LENGTH, least, || {
      let (Some(version), Some(layer), Some(rate), Some(index), Some(padding)) =
        (version, layer, rate, bit_rate, padding)
      else {
        return Unit::Invalid;
      };
      let shared = Shared { version, layer, rate };
      first.get_or_insert(shared);
      frame_length(shared, index, padding).map_or(Unit::Invalid, Unit::Valid)
    })
  })
}

/// The length of a frame of `shared` at the bit rate `index` with `padding`: `4 × (floor(12 × R / f) + p)` in Layer
/// I, `floor(144 × R / f) + p` in Layers II and III, and `floor(72 × R / f) + p` in MPEG-2 Layer III.
fn frame_length(shared: Shared, index: u32, padding: u32) -> Option<usize> {
  let kilobits = bit_rate_of(shared.version, shared.layer, index)?;
  let row = usize::from(shared.version == MPEG_TWO);
  let samples_per_second = *MPEG_AUDIO_SAMPLE_RATES
    .get(row)?
    .get(usize::try_from(shared.rate).ok()?)?;
  let bits_per_second = kilobits.checked_mul(RATES_PER_KILOBIT)?;
  let length = if shared.layer == LAYER_ONE {
    LAYER_ONE_FACTOR
      .checked_mul(bits_per_second)?
      .checked_div(samples_per_second)?
      .checked_add(padding)?
      .checked_mul(LAYER_ONE_SLOT)?
  } else {
    let factor = if shared.version == MPEG_TWO && shared.layer == LAYER_THREE {
      LOW_RATE_LAYER_THREE_FACTOR
    } else {
      ONE_BYTE_SLOT_FACTOR
    };
    factor
      .checked_mul(bits_per_second)?
      .checked_div(samples_per_second)?
      .checked_add(padding)?
  };
  usize::try_from(length).ok()
}

/// The bit rate in kilobits per second of `index`, from the column of `version` and `layer`.
fn bit_rate_of(version: u32, layer: u32, index: u32) -> Option<u32> {
  let column = match (version == MPEG_ONE, layer) {
    (true, LAYER_ONE) => MPEG_ONE_LAYER_ONE,
    (true, LAYER_TWO) => MPEG_ONE_LAYER_TWO,
    (true, _) => MPEG_ONE_LAYER_THREE,
    (false, LAYER_ONE) => MPEG_TWO_LAYER_ONE,
    (false, _) => MPEG_TWO_LAYERS_TWO_AND_THREE,
  };
  let row = usize::try_from(index).ok()?.checked_sub(1)?;
  MPEG_AUDIO_BIT_RATES.get(row)?.get(column).copied()
}

/// The fields of an ADTS header that consecutive frames share.
#[derive(Clone, Copy, PartialEq, Eq)]
struct AdtsShared {
  identifier: u32,
  profile: u32,
  rate: u32,
  channels: u32,
}

/// The least `frame_length` of a frame: the header, and in a protected frame its CRC, or with several raw data blocks
/// the position of each block after the first, a header CRC and a CRC of each block, each of two bytes (the
/// description's section 2, `multimedia-wiki-adts`, the 16-bit "CRC check", and `uspto-us-7039850`, the syntax of
/// `adts_header_error_check()`, whose `raw_data_block_position` has 16 bits).
fn least_adts_length(unprotected: u32, blocks: u32) -> usize {
  if unprotected == 1 {
    return ADTS_FIXED_HEADER_LENGTH;
  }
  if blocks == 0 {
    return ADTS_PROTECTED_HEADER_LENGTH;
  }
  let blocks = usize::try_from(blocks).unwrap_or_default();
  let positions = blocks.saturating_mul(ADTS_BLOCK_POSITION_LENGTH);
  let block_checks = blocks.saturating_add(1).saturating_mul(ADTS_BLOCK_CHECK_LENGTH);
  ADTS_PROTECTED_HEADER_LENGTH
    .saturating_add(positions)
    .saturating_add(block_checks)
}

/// ADTS: a run of frames whose identifier, profile, sample rate and channel configuration agree. For MPEG-2, the
/// profile 3 and the sample rate index 12 are reserved; for both, 13 and 14 are reserved and 15 forbidden.
pub(crate) fn adts(view: &View) -> Evaluation {
  let shape = Shape::new(FRAME_RUN, ADTS_FIXED_HEADER_LENGTH, ADTS_FIXED_HEADER_LENGTH);
  let mut first: Option<AdtsShared> = None;
  run(view, 0, &shape, |view, offset, _| {
    let mut fields = Fields::at(view, offset, ADTS_FIXED_HEADER_LENGTH);
    fields.expect(ADTS_SYNCHRONIZATION_BITS, ADTS_SYNCHRONIZATION);
    let identifier = fields.read_agreeing(1, first.map(|first| first.identifier));
    fields.expect(ADTS_LAYER_BITS, 0);
    let unprotected = fields.read(1);
    let profile = fields.read_agreeing(ADTS_PROFILE_BITS, first.map(|first| first.profile));
    let rate = fields.read_agreeing(ADTS_RATE_BITS, first.map(|first| first.rate));
    fields.skip(1);
    // The bits of `channel_configuration` lie in two bytes, the first of which is judged alone.
    let channels = fields.read_agreeing(ADTS_CHANNEL_BITS, first.map(|first| first.channels));
    fields.skip(ADTS_FLAG_BITS);
    // The length's bits read fix the least frame, with the least length that the header's fields read allow.
    let declared = fields.partial(ADTS_LENGTH_BITS);
    let length = declared.whole().then(|| declared.floor());
    fields.skip(ADTS_FULLNESS_BITS);
    let blocks = fields.read(ADTS_BLOCKS_BITS);
    let mpeg_two = identifier.map(|identifier| identifier == MPEG_TWO_ADTS);
    fields.check(rate.map(|rate| rate <= LARGEST_ADTS_RATE_INDEX));
    fields.check(
      mpeg_two
        .zip(profile)
        .map(|(two, profile)| !two || profile != ADTS_RESERVED_PROFILE),
    );
    fields.check(
      mpeg_two
        .zip(rate)
        .map(|(two, rate)| !two || rate != MPEG_TWO_RESERVED_RATE_INDEX),
    );
    // A frame whose blocks are not read yet has at least the least length of one raw data block.
    let least = unprotected.map(|unprotected| least_adts_length(unprotected, blocks.unwrap_or_default()));
    let fewest = u32::try_from(least.unwrap_or(ADTS_FIXED_HEADER_LENGTH)).unwrap_or(u32::MAX);
    let least_length = declared.least(fewest);
    fields.check(Some(least_length.is_some()));
    let least = least_length.map_or(usize::MAX, |least| usize::try_from(least).unwrap_or(usize::MAX));
    fields.verdict().unit(ADTS_FIXED_HEADER_LENGTH, least, || {
      let (Some(identifier), Some(profile), Some(rate), Some(channels), Some(length)) =
        (identifier, profile, rate, channels, length)
      else {
        return Unit::Invalid;
      };
      first.get_or_insert(AdtsShared {
        identifier,
        profile,
        rate,
        channels,
      });
      usize::try_from(length).map_or(Unit::Invalid, Unit::Valid)
    })
  })
}

/// ADIF: the magic `ADIF`, then the fixed fields of its header up to the number of program configuration elements,
/// with the copyright identifier where its flag is set; with the flag unread, the shorter header.
pub(crate) fn adif(view: &View) -> Evaluation {
  let flagged = view
    .available(ADIF_MAGIC.len(), 1)
    .first()
    .is_some_and(|flag| flag.leading_zeros() == 0);
  let copyright = if flagged { COPYRIGHT_IDENTIFIER_BITS } else { 0 };
  let bytes = usize::try_from(ADIF_FIXED_BITS.saturating_add(copyright).div_ceil(u8::BITS)).unwrap_or(usize::MAX);
  let whole = ADIF_MAGIC.len().saturating_add(bytes);
  match view.expect(0, ADIF_MAGIC) {
    Err(Evaluation::Pending(_)) => Evaluation::pending(view.absolute(whole)),
    Err(evaluation) => evaluation,
    Ok(()) if view.available(0, whole).len() < whole => Evaluation::pending(view.absolute(whole)),
    Ok(()) => Evaluation::Match(Level::Certain),
  }
}
