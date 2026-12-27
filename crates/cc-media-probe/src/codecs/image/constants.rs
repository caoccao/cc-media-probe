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

//! The signatures and layouts of the five image formats that an attached picture is inspected for, their registered
//! media types, the continuation charge of the reader, and the findings of an attachment: PNG (RFC 2083, sections 3.1
//! and 4.1.1; `w3c-png-3`, sections 5.2 and 11.2.1), GIF (`w3c-gif89a`, sections 17 and 18), BMP
//! (`microsoft-bitmapfileheader`; `microsoft-bitmapinfoheader`), WebP (RFC 9649, sections 2.3 to 2.7 and 3.4) and
//! JPEG (ITU-T T.81, section B.2.1), whose markers `codecs/jpeg/` reads.

use crate::codecs::CodecFinding;

/// The continuation charge of the image header reader (plan section 7.4): the picture's fields with those of the walk
/// over a JPEG image's markers.
pub(super) const CHARGE: usize = 840;

/// The first byte of a JPEG image, that of its SOI marker (ITU-T T.81, section B.1.1.2).
pub(super) const JPEG_MARKER: u8 = 0xff;
/// The PNG signature (RFC 2083, section 3.1).
pub(super) const PNG_SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
/// The `Signature` of a GIF data stream before its version (`w3c-gif89a`, section 17).
pub(super) const GIF_SIGNATURE: &[u8] = b"GIF";
/// The `bfType` of a bitmap file, "BM" (`microsoft-bitmapfileheader`).
pub(super) const BITMAP_SIGNATURE: &[u8] = b"BM";
/// The identifier of a RIFF container, which a WebP file is (RFC 9649, section 2.3).
pub(super) const RIFF_SIGNATURE: &[u8] = b"RIFF";

/// The versions of a GIF data stream (`w3c-gif89a`, section 17).
pub(super) const GIF_VERSIONS: [[u8; 3]; 2] = [*b"87a", *b"89a"];
/// The bytes of an IHDR chunk's data (RFC 2083, section 4.1.1).
pub(super) const IMAGE_HEADER_LENGTH: u32 = 13;
/// The type of the chunk that "must appear FIRST" (RFC 2083, section 4.1.1).
pub(super) const IMAGE_HEADER_CHUNK: [u8; 4] = *b"IHDR";
/// The largest width or height of a PNG image, 2^31 - 1 (RFC 2083, section 4.1.1).
pub(super) const LARGEST_PNG_DIMENSION: u32 = 0x7fff_ffff;
/// The bytes of a bitmap file header after `bfType`: `bfSize`, `bfReserved1`, `bfReserved2` and `bfOffBits`.
pub(super) const BITMAP_FILE_HEADER_REST: usize = 12;
/// The smallest `biSize` of a header that begins with the fields of `BITMAPINFOHEADER`, 40 bytes.
pub(super) const BITMAP_INFORMATION_HEADER: u32 = 40;
/// The value that `biPlanes` "must be set to", which tells a bitmap from a text that begins with "BM".
pub(super) const BITMAP_PLANES: u16 = 1;
/// The `biSize` of the header that came before it, 12 bytes, whose layout no approved source gives.
pub(super) const BITMAP_CORE_HEADER: u32 = 12;
/// The bytes of a RIFF chunk's size.
pub(super) const CHUNK_SIZE: usize = 4;
/// The form type of a WebP file (RFC 9649, section 2.4).
pub(super) const WEBP_FORM: [u8; 4] = *b"WEBP";
/// The chunk of a lossy image, a VP8 key frame (section 2.5).
pub(super) const LOSSY_CHUNK: [u8; 4] = *b"VP8 ";
/// The chunk of a lossless image (section 2.6).
pub(super) const LOSSLESS_CHUNK: [u8; 4] = *b"VP8L";
/// The chunk that begins an extended file (section 2.7).
pub(super) const EXTENDED_CHUNK: [u8; 4] = *b"VP8X";
/// The fewest bytes of a lossy image's chunk, the uncompressed data chunk of its key frame (RFC 6386, section 9.1).
pub(super) const LEAST_LOSSY: u32 = 10;
/// The fewest bytes of a lossless image's chunk, its signature and the 32 bits after it (section 3.4).
pub(super) const LEAST_LOSSLESS: u32 = 5;
/// The bytes of an extended file's first chunk, its flags and its canvas (section 2.7); a later one may add fields.
pub(super) const LEAST_EXTENDED: u32 = 10;
/// The signature of a lossless bitstream (section 3.4).
pub(super) const LOSSLESS_SIGNATURE: &[u8] = &[0x2f];
/// The bits of a lossless image's width and of its height, each less 1 (section 3.4).
pub(super) const LOSSLESS_DIMENSION_BITS: u32 = 14;
/// The place of `version_number` in those 32 bits, after `alpha_is_used`: 3 bits, of which "any other value" than 0
/// "MUST be treated as an error" (section 3.4).
pub(super) const LOSSLESS_VERSION_SHIFT: u32 = 29;
/// The largest product of a canvas's width and height, 2^32 - 1 (section 2.7).
pub(super) const LARGEST_WEBP_CANVAS: u64 = 0xffff_ffff;
/// The bytes of an extended file's flags with their reserved bits, before its canvas (section 2.7).
pub(super) const EXTENDED_FLAGS: usize = 4;

/// The media type of a JPEG image (`iana-media-types`).
pub(super) const JPEG_MEDIA_TYPE: &str = "image/jpeg";
/// The media type of a PNG image (`iana-media-types`).
pub(super) const PNG_MEDIA_TYPE: &str = "image/png";
/// The media type of a GIF image (`iana-media-types`).
pub(super) const GIF_MEDIA_TYPE: &str = "image/gif";
/// The media type of a bitmap (RFC 7903, section 4).
pub(super) const BITMAP_MEDIA_TYPE: &str = "image/bmp";
/// The media type of a WebP image (RFC 9649, section 6.1).
pub(super) const WEBP_MEDIA_TYPE: &str = "image/webp";

/// An image whose header contradicts its format's syntax.
pub(super) const IMAGE_HEADER: CodecFinding = CodecFinding::Warning(
  "attachment.image_header",
  "the attached picture's image header is malformed, so it gives no size",
);
/// An image of no width or no height, or of a size that its format does not allow.
pub(super) const IMAGE_SIZE: CodecFinding = CodecFinding::Warning(
  "attachment.image_size",
  "the attached picture's image header states a size that its format does not allow",
);
/// A declared media type of another of the five formats than the one that the bytes show.
pub(super) const MEDIA_TYPE: CodecFinding = CodecFinding::Warning(
  "attachment.media_type",
  "the attached picture's bytes are of another image format than its declared media type",
);
