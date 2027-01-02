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

//! ETSI TS 102 114 V1.6.1, sections 5.4.2, 7.5.2 and 7.5.3, annex E section E.2.2.3. A frame gives its core frame
//! header and the header of its first extension substream with each audio presentation and asset; `ddts` gives its
//! own fields. A cut retains the completed fields; the information text, the remapping coefficients, the dynamic range
//! and the mixing metadata are read without being kept (the maintainer's choices at plan Phase 4, task 5, part 5c).

use super::{DtsAsset, DtsPresentation};
#[cfg(feature = "serde")]
use crate::details::detail_value::DecimalIdentifier;
use crate::details::header::header_details;

header_details! {
  /// The configuration that a DTS frame states in its core frame header and in the header of its first extension
  /// substream, or the DTS specific box `ddts` (ETSI TS 102 114 V1.6.1, sections 5.4.2, 7.5.2 and 7.5.3, annex E
  /// section E.2.2.3). Each field is kept as stored.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, DtsDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&DtsDetails> {
  ///     match details {
  ///         CodecDetails::Dts(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  DtsDetails, DtsValues {
    /// The core's `FTYPE`: 1 for a normal frame, 0 for a termination frame (table 5-2).
    frame_type: u8,
    /// The core's `SHORT`, the samples by which a termination frame falls short, 31 for a normal frame (table 5-3).
    deficit_sample_count: u8,
    /// The core's `CPF`: whether `HCRC` follows.
    crc_present: bool,
    /// The core's `NBLKS`: one less than the blocks of 32 samples in the frame.
    sample_blocks: u8,
    /// The core's `FSIZE`: one less than the frame's bytes.
    frame_size: u16,
    /// The core's `AMODE`, the audio channel arrangement (table 5-4).
    channel_arrangement: u8,
    /// The core's `SFREQ`, the code of the core's sampling frequency (table 5-5).
    sample_frequency: u8,
    /// The core's `RATE`, the code of the targeted transmission rate (table 5-7).
    transmission_rate: u8,
    /// The core's `FixedBit`, which is set to 0.
    fixed_bit: u8,
    /// The core's `DYNF`: whether dynamic range coefficients are embedded.
    dynamic_range: bool,
    /// The core's `TIMEF`: whether time stamps are embedded.
    time_stamp: bool,
    /// The core's `AUXF`: whether auxiliary data follow the core audio data.
    auxiliary_data: bool,
    /// The core's `HDCD`: whether the source was mastered in HDCD.
    high_definition_compatible_digital: bool,
    /// The core's `EXT_AUDIO_ID`, the type of the extension audio where `EXT_AUDIO` is 1 (table 5-11).
    extension_audio_descriptor: u8,
    /// The core's `EXT_AUDIO`: whether extension audio follows the core audio data.
    extended_coding: bool,
    /// The core's `ASPF`: whether `DSYNC` ends each subsubframe rather than each subframe (table 5-13).
    audio_synchronization_word_insertion: bool,
    /// The core's `LFF`, the low frequency effects channel and its interpolation (table 5-14).
    low_frequency_effects: u8,
    /// The core's `HFLAG`: whether the frame uses the predictor history of the previous frame.
    predictor_history: bool,
    /// The core's `HCRC`, present where `CPF` is 1, which no decoder tests.
    header_crc: u16,
    /// The core's `FILTS`: whether the interpolation filter bank reconstructs perfectly (table 5-15).
    multirate_interpolator: bool,
    /// The core's `VERNUM`, the encoder's software revision (table 5-16).
    encoder_software_revision: u8,
    /// The core's `CHIST`, the copy history.
    copy_history: u8,
    /// The core's `PCMR`, the code of the source's PCM resolution (table 5-17).
    source_pcm_resolution: u8,
    /// The core's `SUMF`: whether the front pair is sum-difference encoded.
    front_sum_difference: bool,
    /// The core's `SUMS`: whether the surround pair is sum-difference encoded.
    surround_sum_difference: bool,
    /// The core's `DIALNORM`, or `UNSPEC` where `VERNUM` is neither 6 nor 7 (table 5-20).
    dialog_normalization: u8,
    /// `nExtSSIndex`, the index of the frame's first extension substream, an identifier.
    extension_substream_index: u8 => DecimalIdentifier,
    /// `bHeaderSizeType`: whether the header's sizes take 12 and 20 bits rather than 8 and 16.
    long_header_size: bool,
    /// `nuExtSSHeaderSize`, as stored: one less than the bytes of the extension substream's header.
    extension_header_size_minus_one: u16,
    /// `nuExtSSFsize`, as stored: one less than the bytes of the extension substream.
    extension_substream_size_minus_one: u32,
    /// `bStaticFieldsPresent`: whether the header states the fields that are static over the stream.
    static_fields_present: bool,
    /// `nuRefClockCode`, the reference clock (table 7-3).
    reference_clock_code: u8,
    /// The code of `nuExSSFrameDurationCode`: the frame lasts (code + 1) × 512 periods of the reference clock.
    frame_duration_code: u8,
    /// `nuNumAudioPresnt`, as stored: one less than the audio presentations.
    presentation_count_minus_one: u8,
    /// `nuNumAssets`, as stored: one less than the audio assets.
    asset_count_minus_one: u8,
    /// `bMixMetadataEnbl`: whether an asset is encoded for mixing or replacement.
    mixing_metadata_enabled: bool,
    /// The box's `DTSSamplingFrequency`, the highest sampling frequency in the stream, in hertz.
    sampling_frequency: u32,
    /// The box's `maxBitrate`, the peak bit rate in bits per second, 0 where unknown.
    maximum_bit_rate: u32,
    /// The box's `avgBitrate`, the average bit rate in bits per second.
    average_bit_rate: u32,
    /// The box's `pcmSampleDepth`, the bit depth of the rendered audio.
    pcm_sample_depth: u8,
    /// The box's `FrameDuration`, the code of the samples of an access unit: 512 × 2 to its power.
    frame_duration: u8,
    /// The box's `StreamConstruction`, the core and extensions of the stream (table E-2).
    stream_construction: u8,
    /// The box's `CoreLFEPresent`: whether the core has a low frequency effects channel.
    core_low_frequency_effects: bool,
    /// The box's `CoreLayout`, the core's channel layout (table E-3).
    core_layout: u8,
    /// The box's `CoreSize`, the bytes of a core substream's access unit.
    core_size: u16,
    /// The box's `StereoDownmix`: whether a stereo downmix is embedded.
    stereo_downmix: bool,
    /// The box's `RepresentationType` (table E-4).
    representation_type: u8,
    /// The box's `ChannelLayout`, the channels of the stream by bit (table E-5).
    channel_layout: u16,
    /// The box's `MultiAssetFlag`: whether the stream holds more than one asset.
    multiple_assets: bool,
    /// The box's `LBRDurationMod`: whether a low bit-rate frame lasts half as long again.
    low_bit_rate_duration_modifier: bool,
    /// The box's `ReservedBoxPresent`: whether a `ReservedBox` follows.
    reserved_box_present: bool,
    /// The box's `Reserved`, which is set to 0.
    reserved: u8,
  }
  lists {
    /// The audio presentations of the frame's first extension substream, in order, one where its static fields are
    /// absent. Empty where none was read.
    presentations: DtsPresentation,
    /// The audio assets of the frame's first extension substream, in order. Empty where none was read.
    assets: DtsAsset,
  }
  fits = DtsDetails::fits;
}

#[cfg(feature = "serde")]
impl DtsDetails {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl DtsDetails {
  fn shape(&self) -> crate::details::Shape {
    let presentations: Vec<_> = self.presentations().iter().map(DtsPresentation::values).collect();
    let assets: Vec<_> = self.assets().iter().map(DtsAsset::values).collect();
    super::validation::shape(&self.kept.values, &presentations, &assets)
  }
}
