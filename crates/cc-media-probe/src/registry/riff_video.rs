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

//! The table of RIFF four-character codes of video, the `biCompression` of a stream's `BITMAPINFOHEADER`
//! (`microsoft-fourcc-codes`: "the biCompression member of the BITMAPINFOHEADER structure should be set to the FOURCC
//! code"): the codes of the encoded video types and of the YUV formats of `microsoft-video-subtype-guids`, `Y410`,
//! which that page abbreviates to "Y40", from the page of 10-bit and 16-bit YUV formats that it links
//! (`microsoft-10-bit-and-16-bit-yuv-video-formats`), approved through GS.2 at the third review of plan Phase 4, task
//! 2, the DV codes of `microsoft-dv-in-avi`, the codes of `rfc2361` Appendix B whose description names a codec, and the
//! uncompressed `BI_RGB`, 0, whose value `microsoft-riff-mci-1-0` gives. A four-character code is case-sensitive
//! (`rfc2361` section 3), so each code is its bytes as stored. Only a code of a codec of plan section 4.2 has an entry:
//! `WMV3`, which the subtypes page names "Windows Media Video 9", no approved source ties to VC-1, and no approved
//! source names FFV1's code in a RIFF file. A code of Appendix B is identified only, since the registry gives a name
//! and no data, except `H262`, "H.262", MPEG-2 video's own recommendation; a vendor's code whose description names no
//! format, such as `I263` or `CYUV`, has no entry, and where the 1998 registry and the subtypes page give a code two
//! meanings, as `I420`, `H264` and `H265`, the subtypes page's holds, as the maintainer chose at the second review of
//! plan Phase 4, task 2. A data table, it counts as a constants module (R33).

use super::entry::Support::{IdentificationOnly, Parsed, PendingParser};
use super::entry::{Citation, Entry, cited};
use crate::Codec;

/// The 8-bit and palettized YUV formats of the video subtypes page.
const EIGHT_BIT_YUV: Citation = ("microsoft-video-subtype-guids", "YUV Formats: 8-Bit and Palettized");
/// The YUV formats of 10 bits and more of the video subtypes page.
const WIDER_YUV: Citation = (
  "microsoft-video-subtype-guids",
  "YUV Formats: 10-Bit, 16-Bit, and 24-Bit",
);
/// The four-character codes of the page of 10-bit and 16-bit YUV formats.
const TEN_AND_SIXTEEN_BIT_YUV: Citation = (
  "microsoft-10-bit-and-16-bit-yuv-video-formats",
  "FOURCC Codes For 10-Bit and 16-Bit YUV",
);
/// The encoded video types of the video subtypes page.
const ENCODED: Citation = ("microsoft-video-subtype-guids", "Encoded Video Types");
/// The stream handlers of DV in an AVI file.
const DV_IN_AVI: Citation = ("microsoft-dv-in-avi", "DV Data in the AVI File Format");

/// The entries: the uncompressed `BI_RGB`, then the codes in the order of their sources, those of `rfc2361` last.
pub(crate) static RIFF_FOUR_CHARACTER_CODES: &[Entry<[u8; 4]>] = &[
  Entry::codec(
    [0, 0, 0, 0],
    Codec::UncompressedVideo,
    IdentificationOnly,
    ("microsoft-riff-mci-1-0", "3, Extended RDIB Format"),
  ),
  Entry::codec(*b"AI44", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"AYUV", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"I420", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"IYUV", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"NV11", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"NV12", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"NV21", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"UYVY", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"Y41P", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"Y41T", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"Y42T", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"YUY2", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"YVU9", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"YV12", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"YVYU", Codec::UncompressedVideo, IdentificationOnly, EIGHT_BIT_YUV),
  Entry::codec(*b"I422", Codec::UncompressedVideo, IdentificationOnly, WIDER_YUV),
  Entry::codec(*b"I444", Codec::UncompressedVideo, IdentificationOnly, WIDER_YUV),
  Entry::codec(*b"P010", Codec::UncompressedVideo, IdentificationOnly, WIDER_YUV),
  Entry::codec(*b"P016", Codec::UncompressedVideo, IdentificationOnly, WIDER_YUV),
  Entry::codec(*b"P210", Codec::UncompressedVideo, IdentificationOnly, WIDER_YUV),
  Entry::codec(*b"P216", Codec::UncompressedVideo, IdentificationOnly, WIDER_YUV),
  Entry::codec(*b"v210", Codec::UncompressedVideo, IdentificationOnly, WIDER_YUV),
  Entry::codec(*b"v216", Codec::UncompressedVideo, IdentificationOnly, WIDER_YUV),
  Entry::codec(*b"Y210", Codec::UncompressedVideo, IdentificationOnly, WIDER_YUV),
  Entry::codec(*b"Y216", Codec::UncompressedVideo, IdentificationOnly, WIDER_YUV),
  Entry::codec(*b"Y416", Codec::UncompressedVideo, IdentificationOnly, WIDER_YUV),
  Entry::codec(
    *b"Y410",
    Codec::UncompressedVideo,
    IdentificationOnly,
    TEN_AND_SIXTEEN_BIT_YUV,
  ),
  Entry::codec(*b"420O", Codec::UncompressedVideo, IdentificationOnly, ENCODED),
  Entry::codec(*b"dv25", Codec::Dv, Parsed, ENCODED),
  Entry::codec(*b"dv50", Codec::Dv, Parsed, ENCODED),
  Entry::codec(*b"dvc ", Codec::Dv, Parsed, ENCODED),
  Entry::codec(*b"dvh1", Codec::Dv, IdentificationOnly, ENCODED),
  Entry::codec(*b"dvhd", Codec::Dv, Parsed, DV_IN_AVI),
  Entry::codec(*b"dvsd", Codec::Dv, Parsed, DV_IN_AVI),
  Entry::codec(*b"dvsl", Codec::Dv, Parsed, DV_IN_AVI),
  Entry::codec(*b"H263", Codec::H263, IdentificationOnly, ENCODED),
  Entry::codec(*b"H264", Codec::H264, Parsed, ENCODED),
  Entry::codec(*b"H265", Codec::H265, IdentificationOnly, ENCODED),
  Entry::codec(*b"HEVC", Codec::H265, IdentificationOnly, ENCODED),
  Entry::codec(*b"HEVS", Codec::H265, IdentificationOnly, ENCODED),
  Entry::codec(*b"M4S2", Codec::Mpeg4Visual, IdentificationOnly, ENCODED),
  Entry::codec(*b"MJPG", Codec::MotionJpeg, Parsed, ENCODED),
  Entry::codec(*b"MP4S", Codec::Mpeg4Visual, IdentificationOnly, ENCODED),
  Entry::codec(*b"MP4V", Codec::Mpeg4Visual, IdentificationOnly, ENCODED),
  Entry::codec(*b"VP80", Codec::Vp8, Parsed, ENCODED),
  Entry::codec(*b"VP90", Codec::Vp9, IdentificationOnly, ENCODED),
  Entry::codec(*b"MPG1", Codec::Mpeg1Video, Parsed, ENCODED),
  Entry::codec(*b"WMV1", Codec::WindowsMediaVideo7, PendingParser, ENCODED),
  Entry::codec(*b"WMV2", Codec::WindowsMediaVideo8, PendingParser, ENCODED),
  Entry::codec(*b"WVC1", Codec::Vc1, IdentificationOnly, ENCODED),
  Entry::codec(*b"AV01", Codec::Av1, IdentificationOnly, ENCODED),
  Entry::codec(*b"theo", Codec::Theora, IdentificationOnly, ENCODED),
  Entry::codec(*b"CDVC", Codec::Dv, IdentificationOnly, ("rfc2361", "Appendix B.7")),
  Entry::codec(
    *b"CPLA",
    Codec::UncompressedVideo,
    IdentificationOnly,
    ("rfc2361", "Appendix B.11"),
  ),
  Entry::codec(*b"D263", Codec::H263, IdentificationOnly, ("rfc2361", "Appendix B.16")),
  Entry::codec(
    *b"FLJP",
    Codec::MotionJpeg,
    IdentificationOnly,
    ("rfc2361", "Appendix B.19"),
  ),
  Entry::codec(*b"H262", Codec::Mpeg2Video, Parsed, ("rfc2361", "Appendix B.24")),
  Entry::codec(*b"ILVR", Codec::H263, IdentificationOnly, ("rfc2361", "Appendix B.37")),
  Entry::codec(
    *b"IRAW",
    Codec::UncompressedVideo,
    IdentificationOnly,
    ("rfc2361", "Appendix B.38"),
  ),
  Entry::codec(
    *b"MPEG",
    Codec::Mpeg1Video,
    IdentificationOnly,
    ("rfc2361", "Appendix B.63"),
  ),
  Entry::codec(
    *b"V422",
    Codec::UncompressedVideo,
    IdentificationOnly,
    ("rfc2361", "Appendix B.89"),
  ),
  Entry::codec(
    *b"VIDS",
    Codec::UncompressedVideo,
    IdentificationOnly,
    ("rfc2361", "Appendix B.101"),
  ),
  Entry::codec(*b"VIVO", Codec::H263, IdentificationOnly, ("rfc2361", "Appendix B.102")),
  Entry::codec(*b"vivo", Codec::H263, IdentificationOnly, ("rfc2361", "Appendix B.102")),
  Entry::codec(
    *b"Y211",
    Codec::UncompressedVideo,
    IdentificationOnly,
    ("rfc2361", "Appendix B.108"),
  ),
  Entry::codec(
    *b"Y411",
    Codec::UncompressedVideo,
    IdentificationOnly,
    ("rfc2361", "Appendix B.109"),
  ),
  Entry::codec(
    *b"Y41B",
    Codec::UncompressedVideo,
    IdentificationOnly,
    ("rfc2361", "Appendix B.110"),
  ),
  Entry::codec(
    *b"Y42B",
    Codec::UncompressedVideo,
    IdentificationOnly,
    ("rfc2361", "Appendix B.113"),
  ),
  Entry::codec(
    *b"YUV9",
    Codec::UncompressedVideo,
    IdentificationOnly,
    ("rfc2361", "Appendix B.117"),
  ),
  Entry::codec(
    *b"YUYV",
    Codec::UncompressedVideo,
    IdentificationOnly,
    ("rfc2361", "Appendix B.119"),
  ),
];

const _: () = assert!(cited(RIFF_FOUR_CHARACTER_CODES));
