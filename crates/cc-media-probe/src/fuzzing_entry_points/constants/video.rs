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

//! The names, the representations and the ranges of the video codecs' targets.

use crate::codecs::video::h264::{self, Binding};
use crate::codecs::video::h265;
use crate::codecs::video::h266;
use crate::codecs::video::mpeg_video::{Format as MpegVideo, Named};
use crate::codecs::video::{av1, dv, ffv1, motion_jpeg, prores, vp_header};
use crate::details::h264::Chroma;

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
pub(crate) const VP_ROUTES: &[(u8, vp_header::Format)] = &[
  (VP_FRAME, vp_header::Format::Frame),
  (VP_CODEC_CONFIGURATION_BOX, vp_header::Format::ConfigurationBox),
];
/// The length of every VP codecs parameter: the sample entry code, then eight fields of a period and two digits
/// (VP Codec ISO Media File Format Binding v1.0, "Codecs Parameter String").
pub(crate) const VP_CODEC_STRING_LENGTH: usize = 28;
/// The periods of every VP codecs parameter, one before each of its eight fields.
pub(crate) const VP_CODEC_STRING_SEPARATORS: usize = 8;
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
pub(crate) const AV1_ROUTES: &[(u8, av1::Format)] = &[
  (AV1_TEMPORAL_UNITS, av1::Format::TemporalUnits),
  (AV1_CONFIGURATION_RECORD, av1::Format::ConfigurationRecord),
];
/// The sample entry code that begins every AV1 codecs parameter (`aom-av1-isobmff` 5).
pub(crate) const AV1_CODEC_STRING_ENTRY: &str = "av01";
/// The elements of an AV1 codecs parameter between its periods: the sample entry code with the four mandatory fields,
/// or with all ten (`aom-av1-isobmff` 5).
pub(crate) const AV1_CODEC_STRING_ELEMENTS: &[usize] = &[4, 10];
/// Phase 4 task 7: no format has the name, so the target takes it, as VP8's does.
pub const PRORES: &str = "prores";
/// A ProRes frame from `frame_size`, as an ISO sample holds it.
pub const PRORES_FRAME: u8 = 0;
/// A ProRes frame from `frame_header_size`, as a Matroska block holds it.
pub const PRORES_BLOCK: u8 = 1;
/// The representations of the ProRes codec's target.
pub const PRORES_FORMS: &[(&str, u8)] = &[("prores_frame", PRORES_FRAME), ("prores_block", PRORES_BLOCK)];
/// The representation of each code of the ProRes codec's target.
pub(crate) const PRORES_ROUTES: &[(u8, prores::Format)] = &[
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
pub(crate) const MOTION_JPEG_ROUTES: &[(u8, motion_jpeg::Format)] = &[(MOTION_JPEG_IMAGE, motion_jpeg::Format::Image)];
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
pub(crate) const MPEG_VIDEO_ROUTES: &[(u8, MpegVideo)] = &[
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
pub(crate) const DV_ROUTES: &[(u8, dv::Format)] = &[(DV_FRAME, dv::Format::Frame)];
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
pub(crate) const FFV1_ROUTES: &[(u8, ffv1::Format)] = &[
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
pub(crate) const H264_ROUTES: &[(u8, h264::Format)] = &[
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
pub(crate) const H265_ROUTES: &[(u8, h265::Format)] = &[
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
pub(crate) const H265_BIT_DEPTHS: std::ops::RangeInclusive<u64> = 8..=16;
/// The name of the H.266 target.
pub const H266_CODEC: &str = "h266_codec";
/// The representation byte of an H.266 start-code byte stream.
pub const H266_BYTE_STREAM: u8 = 0;
/// The representations of an H.266 seed, by the names that its fixture gives them.
pub const H266_FORMS: &[(&str, u8)] = &[("h266_byte_stream", H266_BYTE_STREAM)];
/// The parser's representation of each form of an H.266 seed.
pub(crate) const H266_ROUTES: &[(u8, h266::Format)] = &[(H266_BYTE_STREAM, h266::Format::ByteStream)];
/// The bit depths that `sps_bitdepth_minus8` gives (ITU-T H.266, section 7.4.3.4).
pub(crate) const H266_BIT_DEPTHS: std::ops::RangeInclusive<u64> = 8..=16;
/// The binding byte in the payload of `H264_RECORD_WITH_SAMPLE` of a track beside a linked parameter-set track.
pub(crate) const H264_LINKED_TRACK: u8 = 2;
/// The bytes of the record's length in the payload of `H264_RECORD_WITH_SAMPLE` and `H265_RECORD_WITH_SAMPLE`.
pub(crate) const RECORD_LENGTH_BYTES: usize = 2;
/// The bytes of each NAL unit's length in a sample beside a record that states none.
pub(crate) const SAMPLE_LENGTH_SIZE: u8 = 4;
/// The characters of an H.264 codecs parameter after its entry code: a period and three bytes in hexadecimal (RFC 6381
/// section 3.3).
pub(crate) const H264_CODEC_STRING_DIGITS: usize = 7;
/// The bit depths that an H.264 sequence parameter set may give: 8 to 14 (section 7.4.2.1.1).
pub(crate) const H264_BIT_DEPTHS: std::ops::RangeInclusive<u64> = 8..=14;
/// The bits per component that a video header may give: 8, 10 or 12.
pub(crate) const VIDEO_BIT_DEPTHS: &[u64] = &[8, 10, 12];
