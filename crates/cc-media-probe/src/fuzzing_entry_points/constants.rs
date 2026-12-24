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

//! The targets' names, the layout of their input encodings and the outcomes that their entry points name
//! (`docs/design/test-kit.md` sections 6.1, 6.2 and 6.3).

use super::target::Target;
use crate::codecs::audio::flac::Representation as FlacRepresentation;
use crate::codecs::audio::{aac, ac3, ac4, dts, truehd};
use crate::codecs::video::h264::{self, Binding};
use crate::codecs::video::h265;
use crate::codecs::video::h266;
use crate::codecs::video::mpeg_video::{Format as MpegVideo, Named};
use crate::codecs::video::{av1, dv, ffv1, motion_jpeg, prores, vp_header};
use crate::details::h264::Chroma;
use crate::toy::{ONE_BYTE_LENGTHS, TWO_BYTE_LENGTHS};

/// Every target, in the order of `docs/design/test-kit.md` section 6.2: the containers, the codecs, detection and the
/// full public probe, then the targets of the shared code.
pub const TARGETS: [Target; 29] = [
  Target::Toy,
  Target::ToyCodec,
  Target::FlacCodec,
  Target::Opus,
  Target::Vorbis,
  Target::Alac,
  Target::Pcm,
  Target::AacCodec,
  Target::MpegAudioCodec,
  Target::Ac3Codec,
  Target::TrueHdCodec,
  Target::DtsCodec,
  Target::Ac4Codec,
  Target::Vp8,
  Target::Vp9,
  Target::Av1Codec,
  Target::ProRes,
  Target::MotionJpeg,
  Target::MpegVideoCodec,
  Target::DvCodec,
  Target::Ffv1,
  Target::H264Codec,
  Target::H265Codec,
  Target::H266Codec,
  Target::Detection,
  Target::Probe,
  Target::Readers,
  Target::Values,
  Target::Id3v2Skip,
];
/// The name of the toy container's target, after its format (section 6.1).
pub const TOY: &str = "toy";
/// The name of the toy codec's target, after its codec, with `_codec` since the container's target has the name of
/// the format (section 6.1).
pub const TOY_CODEC: &str = "toy_codec";
/// The name of the FLAC codec's target, with `_codec` since the native FLAC file's target of plan Phase 9 has the name
/// of the format (section 6.1), as plan Phase 4, task 1, confirmed.
pub const FLAC_CODEC: &str = "flac_codec";
/// The Opus codec header.
pub const OPUS: &str = "opus";
/// The Vorbis codec header.
pub const VORBIS: &str = "vorbis";
/// The ALAC codec header.
pub const ALAC: &str = "alac";
/// The PCM codec header.
pub const PCM: &str = "pcm";
/// Phase 4 task 4. Reserve the raw-file target names for Phase 11.
pub const AAC_CODEC: &str = "aac_codec";
pub const MPEG_AUDIO_CODEC: &str = "mpeg_audio_codec";
pub const AUDIO_SPECIFIC_CONFIGURATION: u8 = 0;
pub const ADTS: u8 = 1;
pub const FRAME_HEADER: u8 = 0;
pub const AAC_FORMS: &[(&str, u8)] = &[
  ("audio_specific_configuration", AUDIO_SPECIFIC_CONFIGURATION),
  ("adts", ADTS),
];
pub const MPEG_AUDIO_FORMS: &[(&str, u8)] = &[("frame_header", FRAME_HEADER)];
/// Phase 4 task 5, part 5a. The raw-file target name `ac3` is reserved for Phase 11.
pub const AC3_CODEC: &str = "ac3_codec";
/// Syncframes of a track that the registry names AC-3.
pub const AC3_FRAMES: u8 = 0;
/// Syncframes of a track that the registry names E-AC-3.
pub const ENHANCED_AC3_FRAMES: u8 = 1;
/// The AC-3 specific box after its header.
pub const AC3_SPECIFIC_BOX: u8 = 2;
/// The E-AC-3 specific box after its header.
pub const ENHANCED_AC3_SPECIFIC_BOX: u8 = 3;
/// The representation of each code of the AAC codec's target.
pub(super) const AAC_ROUTES: &[(u8, aac::Format)] = &[
  (AUDIO_SPECIFIC_CONFIGURATION, aac::Format::AudioSpecificConfiguration),
  (ADTS, aac::Format::Adts),
];
/// The representations of the AC-3 codec's target.
pub const AC3_FORMS: &[(&str, u8)] = &[
  ("ac3_frames", AC3_FRAMES),
  ("enhanced_ac3_frames", ENHANCED_AC3_FRAMES),
  ("ac3_specific_box", AC3_SPECIFIC_BOX),
  ("enhanced_ac3_specific_box", ENHANCED_AC3_SPECIFIC_BOX),
];
/// The representation of each code of the AC-3 codec's target.
pub(super) const AC3_ROUTES: &[(u8, ac3::Format)] = &[
  (AC3_FRAMES, ac3::Format::Ac3Frames),
  (ENHANCED_AC3_FRAMES, ac3::Format::EnhancedFrames),
  (AC3_SPECIFIC_BOX, ac3::Format::Ac3Box),
  (ENHANCED_AC3_SPECIFIC_BOX, ac3::Format::EnhancedBox),
];
/// Phase 4 task 5, part 5b. The raw-file target name `truehd` is reserved for Phase 11.
pub const TRUEHD_CODEC: &str = "truehd_codec";
/// Access units of a TrueHD track.
pub const TRUEHD_ACCESS_UNITS: u8 = 0;
/// The MLP specific box after its header.
pub const MLP_SPECIFIC_BOX: u8 = 1;
/// The representations of the TrueHD codec's target.
pub const TRUEHD_FORMS: &[(&str, u8)] = &[
  ("truehd_access_units", TRUEHD_ACCESS_UNITS),
  ("mlp_specific_box", MLP_SPECIFIC_BOX),
];
/// The representation of each code of the TrueHD codec's target.
pub(super) const TRUEHD_ROUTES: &[(u8, truehd::Format)] = &[
  (TRUEHD_ACCESS_UNITS, truehd::Format::AccessUnits),
  (MLP_SPECIFIC_BOX, truehd::Format::ConfigurationBox),
];
/// Phase 4 task 5, part 5c. The raw-file target name `dts` is reserved for Phase 11.
pub const DTS_CODEC: &str = "dts_codec";
/// Frames of a DTS track.
pub const DTS_FRAMES: u8 = 0;
/// The DTS specific box after its header.
pub const DTS_SPECIFIC_BOX: u8 = 1;
/// The representations of the DTS codec's target.
pub const DTS_FORMS: &[(&str, u8)] = &[("dts_frames", DTS_FRAMES), ("dts_specific_box", DTS_SPECIFIC_BOX)];
/// The representation of each code of the DTS codec's target.
pub(super) const DTS_ROUTES: &[(u8, dts::Format)] = &[
  (DTS_FRAMES, dts::Format::Frames),
  (DTS_SPECIFIC_BOX, dts::Format::ConfigurationBox),
];
/// Phase 4 task 5, part 5d. The raw-file target name `ac4` is reserved for the AC-4 sync frames of Phase 10.
pub const AC4_CODEC: &str = "ac4_codec";
/// The AC-4 specific box after its header.
pub const AC4_SPECIFIC_BOX: u8 = 0;
/// The representations of the AC-4 codec's target.
pub const AC4_FORMS: &[(&str, u8)] = &[("ac4_specific_box", AC4_SPECIFIC_BOX)];
/// The representation of each code of the AC-4 codec's target.
pub(super) const AC4_ROUTES: &[(u8, ac4::Format)] = &[(AC4_SPECIFIC_BOX, ac4::Format::ConfigurationBox)];
/// The text that begins every AC-4 codecs parameter, and its length, with three bytes of two hexadecimal digits after
/// it (TS 103 190-2 section E.13).
pub(super) const AC4_CODEC_STRING: (&str, usize) = ("ac-4.", 13);
/// Phase 4 task 6, part 6a: no format has the name, so the target takes it, as Opus's does.
pub const VP8: &str = "vp8";
/// Phase 4 task 6, part 6a.
pub const VP9: &str = "vp9";
/// A packet that starts with a frame, which the VP8 and VP9 codecs' targets take in packets only.
pub const VP_FRAME: u8 = 0;
/// The VP codec configuration box `vpcC` after its header, from its full box's version.
pub const VP_CODEC_CONFIGURATION_BOX: u8 = 1;
/// The representations of the VP8 codec's target.
pub const VP8_FORMS: &[(&str, u8)] = &[
  ("vp8_frame", VP_FRAME),
  ("vp_codec_configuration_box", VP_CODEC_CONFIGURATION_BOX),
];
/// The representations of the VP9 codec's target.
pub const VP9_FORMS: &[(&str, u8)] = &[
  ("vp9_frame", VP_FRAME),
  ("vp_codec_configuration_box", VP_CODEC_CONFIGURATION_BOX),
];
/// The representation of each code of the VP8 and VP9 codecs' targets.
pub(super) const VP_ROUTES: &[(u8, vp_header::Format)] = &[
  (VP_FRAME, vp_header::Format::Frame),
  (VP_CODEC_CONFIGURATION_BOX, vp_header::Format::ConfigurationBox),
];
/// The length of every VP codecs parameter: the sample entry code, then eight fields of a period and two digits
/// (VP Codec ISO Media File Format Binding v1.0, "Codecs Parameter String").
pub(super) const VP_CODEC_STRING_LENGTH: usize = 28;
/// The periods of every VP codecs parameter, one before each of its eight fields.
pub(super) const VP_CODEC_STRING_SEPARATORS: usize = 8;
/// Phase 4 task 6, part 6b: with `_codec`, since the raw AV1 file's target of plan Phase 12 has the name of the format
/// (section 6.1).
pub const AV1_CODEC: &str = "av1_codec";
/// A packet or a stream of temporal units of low-overhead OBUs.
pub const AV1_TEMPORAL_UNITS: u8 = 0;
/// The AV1 codec configuration record, an `av1C` box after its header.
pub const AV1_CONFIGURATION_RECORD: u8 = 1;
/// The representations of the AV1 codec's target.
pub const AV1_FORMS: &[(&str, u8)] = &[
  ("av1_temporal_units", AV1_TEMPORAL_UNITS),
  ("av1_codec_configuration_record", AV1_CONFIGURATION_RECORD),
];
/// The representation of each code of the AV1 codec's target.
pub(super) const AV1_ROUTES: &[(u8, av1::Format)] = &[
  (AV1_TEMPORAL_UNITS, av1::Format::TemporalUnits),
  (AV1_CONFIGURATION_RECORD, av1::Format::ConfigurationRecord),
];
/// The sample entry code that begins every AV1 codecs parameter (`aom-av1-isobmff` 5).
pub(super) const AV1_CODEC_STRING_ENTRY: &str = "av01";
/// The elements of an AV1 codecs parameter between its periods: the sample entry code with the four mandatory fields,
/// or with all ten (`aom-av1-isobmff` 5).
pub(super) const AV1_CODEC_STRING_ELEMENTS: &[usize] = &[4, 10];
/// Phase 4 task 7: no format has the name, so the target takes it, as VP8's does.
pub const PRORES: &str = "prores";
/// A ProRes frame from `frame_size`, as an ISO sample holds it.
pub const PRORES_FRAME: u8 = 0;
/// A ProRes frame from `frame_header_size`, as a Matroska block holds it.
pub const PRORES_BLOCK: u8 = 1;
/// The representations of the ProRes codec's target.
pub const PRORES_FORMS: &[(&str, u8)] = &[("prores_frame", PRORES_FRAME), ("prores_block", PRORES_BLOCK)];
/// The representation of each code of the ProRes codec's target.
pub(super) const PRORES_ROUTES: &[(u8, prores::Format)] = &[
  (PRORES_FRAME, prores::Format::Frame),
  (PRORES_BLOCK, prores::Format::Block),
];
/// Phase 4 task 7: no format has the name, so the target takes it.
pub const MOTION_JPEG: &str = "motion_jpeg";
/// A JPEG image from its SOI marker.
pub const MOTION_JPEG_IMAGE: u8 = 0;
/// The representations of the Motion JPEG codec's target.
pub const MOTION_JPEG_FORMS: &[(&str, u8)] = &[("motion_jpeg_image", MOTION_JPEG_IMAGE)];
/// The representation of each code of the Motion JPEG codec's target.
pub(super) const MOTION_JPEG_ROUTES: &[(u8, motion_jpeg::Format)] = &[(MOTION_JPEG_IMAGE, motion_jpeg::Format::Image)];
/// Phase 4 task 7: with `_codec`, since the raw MPEG video file's target of plan Phase 12 has the name of the format.
pub const MPEG_VIDEO_CODEC: &str = "mpeg_video_codec";
/// The representations of the MPEG video codec's target: a video sequence's bytes or a configuration, each under a
/// container that names either codec, MPEG-1 or MPEG-2.
pub const MPEG_VIDEO_FORMS: &[(&str, u8)] = &[
  ("mpeg_video_sequence", 0),
  ("mpeg1_video_sequence", 1),
  ("mpeg2_video_sequence", 2),
  ("mpeg_video_configuration", 3),
  ("mpeg1_video_configuration", 4),
  ("mpeg2_video_configuration", 5),
];
/// The representation of each code of the MPEG video codec's target.
pub(super) const MPEG_VIDEO_ROUTES: &[(u8, MpegVideo)] = &[
  (0, MpegVideo::Sequence(Named::Either)),
  (1, MpegVideo::Sequence(Named::Mpeg1)),
  (2, MpegVideo::Sequence(Named::Mpeg2)),
  (3, MpegVideo::Configuration(Named::Either)),
  (4, MpegVideo::Configuration(Named::Mpeg1)),
  (5, MpegVideo::Configuration(Named::Mpeg2)),
];
/// Phase 4 task 7: with `_codec`, since the raw DV file's target of plan Phase 12 has the name of the format.
pub const DV_CODEC: &str = "dv_codec";
/// A DV frame from its first DIF block.
pub const DV_FRAME: u8 = 0;
/// The representations of the DV codec's target.
pub const DV_FORMS: &[(&str, u8)] = &[("dv_frame", DV_FRAME)];
/// The representation of each code of the DV codec's target.
pub(super) const DV_ROUTES: &[(u8, dv::Format)] = &[(DV_FRAME, dv::Format::Frame)];
/// Phase 4 task 7: no format has the name, so the target takes it.
pub const FFV1: &str = "ffv1";
/// A frame of version 0 or 1 from its first byte.
pub const FFV1_FRAME: u8 = 0;
/// A version 3 configuration record.
pub const FFV1_CONFIGURATION_RECORD: u8 = 1;
/// The representations of the FFV1 codec's target.
pub const FFV1_FORMS: &[(&str, u8)] = &[
  ("ffv1_frame", FFV1_FRAME),
  ("ffv1_configuration_record", FFV1_CONFIGURATION_RECORD),
];
/// The representation of each code of the FFV1 codec's target.
pub(super) const FFV1_ROUTES: &[(u8, ffv1::Format)] = &[
  (FFV1_FRAME, ffv1::Format::Frame),
  (FFV1_CONFIGURATION_RECORD, ffv1::Format::ConfigurationRecord),
];
/// Phase 4 task 8: with `_codec`, since the raw H.264 file's target of plan Phase 12 has the name of the format.
pub const H264_CODEC: &str = "h264_codec";
/// A configuration record of a binding whose samples hold no parameter set, as `avc1`'s.
pub const H264_RECORD: u8 = 0;
/// A configuration record of a binding whose samples may hold parameter sets, as `avc3`'s.
pub const H264_RECORD_BESIDE_SAMPLES: u8 = 1;
/// A sample of NAL units behind lengths of four bytes.
pub const H264_FOUR_BYTE_LENGTHS: u8 = 2;
/// A sample of NAL units behind lengths of two bytes.
pub const H264_TWO_BYTE_LENGTHS: u8 = 3;
/// A sample of NAL units behind lengths of one byte.
pub const H264_ONE_BYTE_LENGTHS: u8 = 4;
/// A start-code byte stream.
pub const H264_BYTE_STREAM: u8 = 5;
/// A configuration record beside its first sample, which the step that combines them joins (part 8b): the record's
/// binding, its length in two bytes, the record and the sample.
pub const H264_RECORD_WITH_SAMPLE: u8 = 6;
/// The representations of the H.264 codec's target.
pub const H264_FORMS: &[(&str, u8)] = &[
  ("h264_configuration_record", H264_RECORD),
  ("h264_configuration_record_beside_samples", H264_RECORD_BESIDE_SAMPLES),
  ("h264_four_byte_lengths", H264_FOUR_BYTE_LENGTHS),
  ("h264_two_byte_lengths", H264_TWO_BYTE_LENGTHS),
  ("h264_one_byte_lengths", H264_ONE_BYTE_LENGTHS),
  ("h264_byte_stream", H264_BYTE_STREAM),
  ("h264_record_with_sample", H264_RECORD_WITH_SAMPLE),
];
/// The representation of each code of the H.264 codec's target.
pub(super) const H264_ROUTES: &[(u8, h264::Format)] = &[
  (H264_RECORD, h264::Format::ConfigurationRecord(Binding::RecordOnly)),
  (
    H264_RECORD_BESIDE_SAMPLES,
    h264::Format::ConfigurationRecord(Binding::SamplesToo),
  ),
  (
    H264_FOUR_BYTE_LENGTHS,
    h264::Format::LengthPrefixed {
      length_size: 4,
      record: Chroma::unknown(),
    },
  ),
  (
    H264_TWO_BYTE_LENGTHS,
    h264::Format::LengthPrefixed {
      length_size: 2,
      record: Chroma::unknown(),
    },
  ),
  (
    H264_ONE_BYTE_LENGTHS,
    h264::Format::LengthPrefixed {
      length_size: 1,
      record: Chroma::unknown(),
    },
  ),
  (H264_BYTE_STREAM, h264::Format::ByteStream),
];
/// Phase 4 task 9: with `_codec`, since the raw H.265 file's target of plan Phase 12 has the name of the format.
pub const H265_CODEC: &str = "h265_codec";
/// A configuration record of a binding whose samples hold no parameter set, as `hvc1`'s.
pub const H265_RECORD: u8 = 0;
/// A configuration record of a binding whose samples may hold parameter sets, as `hev1`'s.
pub const H265_RECORD_BESIDE_SAMPLES: u8 = 1;
/// A sample of NAL units behind lengths of four bytes.
pub const H265_FOUR_BYTE_LENGTHS: u8 = 2;
/// A sample of NAL units behind lengths of two bytes.
pub const H265_TWO_BYTE_LENGTHS: u8 = 3;
/// A sample of NAL units behind lengths of one byte.
pub const H265_ONE_BYTE_LENGTHS: u8 = 4;
/// A start-code byte stream.
pub const H265_BYTE_STREAM: u8 = 5;
/// A configuration record beside its first sample, as `H264_RECORD_WITH_SAMPLE` (task 9, part 9b).
pub const H265_RECORD_WITH_SAMPLE: u8 = 6;
/// The representations of the H.265 codec's target.
pub const H265_FORMS: &[(&str, u8)] = &[
  ("h265_configuration_record", H265_RECORD),
  ("h265_configuration_record_beside_samples", H265_RECORD_BESIDE_SAMPLES),
  ("h265_four_byte_lengths", H265_FOUR_BYTE_LENGTHS),
  ("h265_two_byte_lengths", H265_TWO_BYTE_LENGTHS),
  ("h265_one_byte_lengths", H265_ONE_BYTE_LENGTHS),
  ("h265_byte_stream", H265_BYTE_STREAM),
  ("h265_record_with_sample", H265_RECORD_WITH_SAMPLE),
];
/// The representation of each code of the H.265 codec's target.
pub(super) const H265_ROUTES: &[(u8, h265::Format)] = &[
  (
    H265_RECORD,
    h265::Format::ConfigurationRecord(h265::Binding::RecordOnly),
  ),
  (
    H265_RECORD_BESIDE_SAMPLES,
    h265::Format::ConfigurationRecord(h265::Binding::SamplesToo),
  ),
  (H265_FOUR_BYTE_LENGTHS, h265::Format::LengthPrefixed { length_size: 4 }),
  (H265_TWO_BYTE_LENGTHS, h265::Format::LengthPrefixed { length_size: 2 }),
  (H265_ONE_BYTE_LENGTHS, h265::Format::LengthPrefixed { length_size: 1 }),
  (H265_BYTE_STREAM, h265::Format::ByteStream),
];
/// The bit depths that an H.265 header gives.
pub(super) const H265_BIT_DEPTHS: std::ops::RangeInclusive<u64> = 8..=16;
/// The name of the H.266 target.
pub const H266_CODEC: &str = "h266_codec";
/// The representation byte of an H.266 start-code byte stream.
pub const H266_BYTE_STREAM: u8 = 0;
/// The representations of an H.266 seed, by the names that its fixture gives them.
pub const H266_FORMS: &[(&str, u8)] = &[("h266_byte_stream", H266_BYTE_STREAM)];
/// The parser's representation of each form of an H.266 seed.
pub(super) const H266_ROUTES: &[(u8, h266::Format)] = &[(H266_BYTE_STREAM, h266::Format::ByteStream)];
/// The bit depths that `sps_bitdepth_minus8` gives (ITU-T H.266, section 7.4.3.4).
pub(super) const H266_BIT_DEPTHS: std::ops::RangeInclusive<u64> = 8..=16;
/// The binding byte in the payload of `H264_RECORD_WITH_SAMPLE` of a track beside a linked parameter-set track.
pub(super) const H264_LINKED_TRACK: u8 = 2;
/// The bytes of the record's length in the payload of `H264_RECORD_WITH_SAMPLE` and `H265_RECORD_WITH_SAMPLE`.
pub(super) const RECORD_LENGTH_BYTES: usize = 2;
/// The bytes of each NAL unit's length in a sample beside a record that states none.
pub(super) const SAMPLE_LENGTH_SIZE: u8 = 4;
/// The characters of an H.264 codecs parameter after its entry code: a period and three bytes in hexadecimal (RFC 6381
/// section 3.3).
pub(super) const H264_CODEC_STRING_DIGITS: usize = 7;
/// The bit depths that an H.264 sequence parameter set may give: 8 to 14 (section 7.4.2.1.1).
pub(super) const H264_BIT_DEPTHS: std::ops::RangeInclusive<u64> = 8..=14;
/// The bits per component that a video header may give: 8, 10 or 12.
pub(super) const VIDEO_BIT_DEPTHS: &[u64] = &[8, 10, 12];
/// The name of detection's target.
pub const DETECTION: &str = "detection";
/// The name of the full public probe's target.
pub const PROBE: &str = "probe";
/// The name of the readers' target, after what it reaches.
pub const READERS: &str = "readers";
/// The name of the values' target, after what it reaches.
pub const VALUES: &str = "values";
/// The name of the ID3v2 skip's target, after what it reaches.
pub const ID3V2_SKIP: &str = "id3v2_skip";

/// Each representation of the toy codec by the name that a fixture's route gives it, with the code that its target's
/// input encoding writes (section 6.2, "Names, not codes").
pub const TOY_CODEC_REPRESENTATIONS: [(&str, u8); 2] = [
  ("one_byte_lengths", ONE_BYTE_LENGTHS),
  ("two_byte_lengths", TWO_BYTE_LENGTHS),
];
/// Each representation of the FLAC codec by the name that a fixture's route gives it, with the code that its
/// target's input encoding writes (section 6.2), as plan Phase 4, task 1, confirmed `metadata_blocks`.
pub const FLAC_CODEC_REPRESENTATIONS: [(&str, u8); 2] = [
  ("metadata_blocks", METADATA_BLOCKS_CODE),
  ("configuration_box", CONFIGURATION_BOX_CODE),
];
/// Each representation of the FLAC codec with its code in the target's input encoding.
pub const FLAC_REPRESENTATION_CODES: [(FlacRepresentation, u8); 2] = [
  (FlacRepresentation::MetadataBlocks, METADATA_BLOCKS_CODE),
  (FlacRepresentation::ConfigurationBox, CONFIGURATION_BOX_CODE),
];
/// The code of the FLAC codec's metadata blocks in its target's input encoding.
pub const METADATA_BLOCKS_CODE: u8 = 0;
/// The code of the FLAC codec's configuration box in its target's input encoding.
pub const CONFIGURATION_BOX_CODE: u8 = 1;

/// Codec representations for Phase 4 task 3, in target-local code order.
pub const IDENTIFICATION: u8 = 0;
pub const COOKIE: u8 = 0;
pub const LEGACY: u8 = 1;
pub const WAVE: u8 = 0;
pub const SOUND: u8 = 1;
pub const PCM_BOX: u8 = 2;
pub const OPUS_FORMS: &[(&str, u8)] = &[
  ("identification_header", IDENTIFICATION),
  ("configuration_box", CONFIGURATION_BOX_CODE),
];
pub const VORBIS_FORMS: &[(&str, u8)] = &[("identification_header", IDENTIFICATION)];
pub const ALAC_FORMS: &[(&str, u8)] = &[("magic_cookie", COOKIE), ("legacy_cookie", LEGACY)];
pub const PCM_FORMS: &[(&str, u8)] = &[
  ("wave_format", WAVE),
  ("sound_description", SOUND),
  ("configuration_box", PCM_BOX),
];

/// The input bound of every target's encoding: the fuzz run's `-max_len` of 1 MiB (plan section 9.5), beyond which
/// libFuzzer cuts a corpus file, so that a longer seed would never reach its target whole (section 6.2).
pub const MAXIMUM_INPUT_LENGTH: usize = 1_048_576;

/// The length of a codec target's context, after any sample entry code: the framing, then the packet's known
/// length in 32 bits, big-endian, which is the bytes' own length in packet mode and 0 in stream mode (section 6.2).
pub const CODEC_CONTEXT_LENGTH: usize = 5;
/// The length of the packet length in a codec target's context.
pub const PACKET_LENGTH_LENGTH: usize = 4;
/// The bytes of each delivery of a codec target's route through the header assembler: one, so that every unit is
/// continued across deliveries at each of its bytes (section 6.3, after the review of plan Phase 3, task 20).
pub const DELIVERY_LENGTH: usize = 1;

/// The outcome of an input that its target rejects before any parser.
pub const REJECTED: &str = "rejected";
/// The outcome of a walk that gave a report, as fixtures record it.
pub const REPORT: &str = "report";
/// The outcome of a walk stopped before the format's stream inventory, the error kind's name (`json-output.md`
/// section 4.4).
pub const NO_STREAM_INVENTORY: &str = "no_stream_inventory";
/// The outcome of a walk whose stream inventory a disabled feature holds, the error kind's name (`json-output.md`
/// section 4.4), which only a build without the `zlib` feature gives.
#[cfg(not(feature = "zlib"))]
pub const FEATURE_DISABLED: &str = "feature_disabled";
/// The outcome of a container input that detection rules out, detection's name for it (`api.md` section 8).
pub const UNKNOWN: &str = "unknown";
/// The outcome of a container input whose bytes end while they can still begin a file of the format, detection's
/// name for it.
pub const INSUFFICIENT_DATA: &str = "insufficient_data";
/// The outcome of an input that detection took for a format other than the toy format, which no walker of this build
/// reads (`api.md` section 5.1).
pub const UNSUPPORTED_FORMAT: &str = "unsupported_format";
/// The outcome of a walk that waited for a read, which bytes in memory never do.
pub const PENDING: &str = "pending";
/// The outcome of a container input whose source failed, the error kind's name, which bytes in memory never give.
pub const SOURCE_FAILED: &str = "source_failed";
/// The outcome of an input on which a target's code and its model disagree: a read of the readers' target, two CRCs
/// of the same bytes, a conversion of the values' target or the ID3v2 skip. A fuzz target reports it as a failure.
pub const MISMATCH: &str = "mismatch";

/// The separator of a diagnostic code's family and name, such as the dot of `flac.block_size_forbidden`.
pub const CODE_SEPARATOR: char = '.';
