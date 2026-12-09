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

//! The constants of the container rules, each with the section of its source.

/// The EBML Element ID of the EBML header, "0x1A45DFA3" (RFC 8794, section 8.1).
pub(crate) const EBML_MAGIC: &[u8] = &[0x1A, 0x45, 0xDF, 0xA3];
/// The Element ID of `DocType`, with its marker (RFC 8794, section 11.2.6).
pub(crate) const DOCUMENT_TYPE_IDENTIFIER: usize = 0x4282;
/// The Element IDs, with their markers, of the other children of the EBML header that it holds at most once, each of
/// `maxOccurs` 1 (RFC 8794, sections 11.1.6.5 and 11.2.2 to 11.2.8): `EBMLVersion`, `EBMLReadVersion`,
/// `EBMLMaxIDLength`, `EBMLMaxSizeLength`, `DocTypeVersion` and `DocTypeReadVersion`.
pub(crate) const ONCE_IDENTIFIERS: [usize; 6] = [0x4286, 0x42F7, 0x42F2, 0x42F3, 0x4287, 0x4285];
/// The longest Element ID within an EBML header (RFC 8794, section 8.1).
pub(crate) const LONGEST_HEADER_IDENTIFIER: usize = 4;
/// The longest variable-size integer (RFC 8794, section 4).
pub(crate) const LONGEST_SIZE: usize = 8;
/// The least element that holds a `DocType`: its two-byte ID, 0x4282, and a size of one byte (RFC 8794, sections 4
/// and 11.2.6).
pub(crate) const SMALLEST_ELEMENT: usize = 3;
/// The null octet that may end an EBML string (RFC 8794, section 7.4).
pub(crate) const NULL_OCTET: u8 = 0;
/// The `DocType` of Matroska (RFC 9559, section 4.3).
pub(crate) const MATROSKA_DOCUMENT_TYPE: &[u8] = b"matroska";
/// The `DocType` of WebM (WebM Container Guidelines).
pub(crate) const WEBM_DOCUMENT_TYPE: &[u8] = b"webm";

/// The length of a box header: its size and type (`iso-iec-14496-12.md`).
pub(crate) const BOX_HEADER_LENGTH: usize = 8;
/// The length of a brand.
pub(crate) const BRAND_LENGTH: usize = 4;
/// The least size of a box other than 0 and 1, its header (`iso-iec-14496-12.md`).
pub(crate) const SMALLEST_BOX_SIZE: u64 = 8;
/// The length of a box header whose size is 1, which a 64-bit `largesize` follows (`iso-iec-14496-12.md`).
pub(crate) const LARGE_BOX_HEADER_LENGTH: usize = 16;
/// The length of a box's 32-bit size.
pub(crate) const BOX_SIZE_LENGTH: usize = 4;
/// The length of a box's type.
pub(crate) const BOX_TYPE_LENGTH: usize = 4;
/// The length of `largesize`.
pub(crate) const LARGE_SIZE_LENGTH: usize = 8;
/// Where the compatible brands start in a file-type box's body: after the major brand and the minor version.
pub(crate) const COMPATIBLE_BRANDS_AT: usize = 8;
/// The file-type box.
pub(crate) const FILE_TYPE: &[u8] = b"ftyp";
/// The segment-type box, of the file-type box's form (3GPP TS 26.244, section 13.2).
pub(crate) const SEGMENT_TYPE: &[u8] = b"styp";
/// The movie fragment box, which a media segment without a segment type begins with (W3C ISO BMFF Byte Stream
/// Format).
pub(crate) const MOVIE_FRAGMENT: &[u8] = b"moof";
/// A size that extends a box to the end of the file (`iso-iec-14496-12.md`).
pub(crate) const TO_END_BOX_SIZE: u64 = 0;
/// A size that an extended size follows.
pub(crate) const LARGE_BOX_SIZE: u64 = 1;
/// The brand of QuickTime movies (QuickTime File Format, the file type compatibility atom).
pub(crate) const QUICKTIME_BRAND: &[u8] = b"qt  ";
/// The brand of F4V (Adobe F4V/FLV 10.1, section 2.1).
pub(crate) const F4V_BRAND: &[u8] = b"f4v ";
/// The brands that the MP4 registration authority lists for MP4 files: MP4 versions 1 and 2, the MPEG-4 audio and
/// video brands, and the MP4 profile of IEC 62592.
pub(crate) const MP4_BRANDS: [&[u8]; 7] = [b"mp41", b"mp42", b"M4A ", b"M4B ", b"M4P ", b"M4V ", b"MSNV"];
/// The brands of 3GPP2 releases 0, A and B (3GPP2 C.S0050-B, section 8.1.1).
pub(crate) const THREE_GPP2_BRANDS: [&[u8]; 3] = [b"3g2a", b"3g2b", b"3g2c"];
/// The brands that the MP4 registration authority ties to a 3GPP specification: the profile brands of 3GPP TS 26.244,
/// section 5.4, of every release, which section 5.3.4 writes "3gLZ", and the brands of 3GPP-DASH, 3GPP-TVP and
/// 3GPP-VR that the registration authority lists outside that pattern (the review of the G3.5 proposal read an
/// unregistered `3gx!` identified as 3GPP).
pub(crate) const THREE_GPP_BRANDS: [&[u8]; 26] = [
  b"3ge6", b"3ge7", b"3ge9", b"3gf9", b"3gg6", b"3gg9", b"3gh9", b"3gm9", b"3gmA", b"3gp4", b"3gp5", b"3gp6", b"3gp7",
  b"3gp8", b"3gp9", b"3gr6", b"3gr9", b"3gs6", b"3gs9", b"3gt8", b"3gt9", b"3gtv", b"3gvr", b"3vra", b"3vrb", b"3vrm",
];
/// The movie box (`iso-iec-14496-12.md`).
pub(crate) const MOVIE_BOX: &[u8] = b"moov";
/// The movie and media data boxes, which a file without a file-type box may start with: a QuickTime file, whose "file
/// type atom is optional" (QuickTime File Format), or a file of an earlier edition of the ISO base media file format,
/// which readers take "as if they contained an FTYP box with `Major_brand`='mp41'" (`iso-iec-14496-12-2015`, section
/// 4.3.1), so that both MP4 and QuickTime match, as the maintainer chose at the second review of the proposal.
pub(crate) const MOVIE_BOXES: [&[u8]; 2] = [MOVIE_BOX, b"mdat"];
/// The preview atom, which the QuickTime File Format alone defines, and which makes a file without a file type atom
/// QuickTime.
pub(crate) const PREVIEW_ATOM: &[u8] = b"pnot";
/// The top-level boxes that may come before the box that decides: free space, skip and wide atoms (QuickTime File
/// Format), and the progressive download information and segment index that the W3C ISO BMFF Byte Stream Format,
/// sections 3 and 4, allows before a movie box or a media segment.
pub(crate) const LEADING_BOXES: [&[u8]; 5] = [b"free", b"skip", b"wide", b"pdin", b"sidx"];

/// The chunk identifier of a RIFF form (Multimedia Programming Interface and Data Specifications 1.0, chapter 2).
pub(crate) const RIFF_MAGIC: &[u8] = b"RIFF";
/// A chunk's identifier and size.
pub(crate) const CHUNK_HEADER_LENGTH: usize = 8;
/// The length of a form type.
pub(crate) const FORM_TYPE_LENGTH: usize = 4;
/// The form type of AVI (AVI RIFF File Reference).
pub(crate) const AVI_FORM: &[u8] = b"AVI ";
/// The form type of WAVE.
pub(crate) const WAVE_FORM: &[u8] = b"WAVE";
/// The identifier of RF64 (EBU Tech 3306 version 1.1, annex A.2).
pub(crate) const RF64_MAGIC: &[u8] = b"RF64";
/// The identifier of BW64 (ITU-R BS.2088-2, sections 2 and 3.1).
pub(crate) const BW64_MAGIC: &[u8] = b"BW64";
/// The chunk that must come first in RF64 and BW64.
pub(crate) const DATA_SIZE_CHUNK: &[u8] = b"ds64";
/// The size of an RF64 chunk that says to use the `ds64` chunk's instead, -1 (EBU Tech 3306 version 1.1, annex A.2:
/// "If the 32-bit value in the field is not -1 then this 32-bit value is used").
pub(crate) const UNUSED_CHUNK_SIZE: u32 = 0xFFFF_FFFF;
/// The size of a BW64 chunk, which "shall be set to 0xFFFFFFFF" (ITU-R BS.2088-2, section 3.2), as stored.
pub(crate) const BW64_CHUNK_SIZE: &[u8] = &[0xFF, 0xFF, 0xFF, 0xFF];
/// The least size of a Wave64 `riff` chunk: its own GUID and size, which "The `ChunkSize` field includes", and the
/// `wave` GUID inside it (`multimedia-wiki-wave64`).
pub(crate) const WAVE64_LEAST_SIZE: u64 = 40;
/// The `riff` GUID 66666972-912E-11CF-A5D6-28DB04C10000 as stored (`multimedia-wiki-wave64`).
pub(crate) const WAVE64_RIFF_GUID: &[u8] = &[
  0x72, 0x69, 0x66, 0x66, 0x2E, 0x91, 0xCF, 0x11, 0xA5, 0xD6, 0x28, 0xDB, 0x04, 0xC1, 0x00, 0x00,
];
/// The `wave` GUID 65766177-ACF3-11D3-8CD1-00C04F8EDB8A as stored.
pub(crate) const WAVE64_WAVE_GUID: &[u8] = &[
  0x77, 0x61, 0x76, 0x65, 0xF3, 0xAC, 0xD3, 0x11, 0x8C, 0xD1, 0x00, 0xC0, 0x4F, 0x8E, 0xDB, 0x8A,
];
/// The bytes of a Wave64 chunk's size.
pub(crate) const WAVE64_SIZE_LENGTH: usize = 8;

/// The packet forms of a transport stream: the length of each packet from its physical start, and where its header
/// starts in it, after a source packet's 4-byte header (ITU-T H.222.0, section 2.4.3.2; BD-J application definition,
/// section 4.1; ETSI EN 300 421, section 4.4.2, whose 16 parity bytes follow the packet).
pub(crate) const PACKET_FORMS: [(usize, usize); 3] = [(188, 0), (192, 4), (204, 0)];
/// The packets of a full run, a choice of the proposal.
pub(crate) const TRANSPORT_RUN: usize = 5;
/// The bytes of a transport packet's header.
pub(crate) const TRANSPORT_HEADER_LENGTH: usize = 4;
/// `sync_byte`, 0x47 (section 2.4.3.3).
pub(crate) const TRANSPORT_SYNCHRONIZATION: u32 = 0x47;
/// The bits from the `transport_error_indicator` to the `transport_scrambling_control`.
pub(crate) const TRANSPORT_PREFIX_BITS: u32 = 18;
/// The bits of `adaptation_field_control`.
pub(crate) const ADAPTATION_BITS: u32 = 2;
/// The reserved `adaptation_field_control`.
pub(crate) const ADAPTATION_RESERVED: u32 = 0;

/// `pack_start_code` (section 2.5.3.4).
pub(crate) const PACK_START_CODE: &[u8] = &[0x00, 0x00, 0x01, 0xBA];
/// The length of an MPEG-2 pack header without its stuffing (section 2.5.3.3).
pub(crate) const MPEG_TWO_PACK_LENGTH: usize = 14;
/// The mask and value of the bits that start an MPEG-2 pack's fifth byte, '01'.
pub(crate) const MPEG_TWO_PACK_PREFIX: (u8, u8) = (0xC0, 0x40);
/// The marker bits of an MPEG-2 pack header, by byte.
pub(crate) const MPEG_TWO_PACK_MARKERS: [(usize, u8); 5] = [(4, 0x04), (6, 0x04), (8, 0x04), (9, 0x01), (12, 0x03)];
/// The bits of `pack_stuffing_length`, the last three of an MPEG-2 pack header.
pub(crate) const PACK_STUFFING_MASK: u8 = 0x07;
/// The length of an MPEG-1 pack header (`iso-iec-11172-1.md`, section 2).
pub(crate) const MPEG_ONE_PACK_LENGTH: usize = 12;
/// The mask and value of the bits that start an MPEG-1 pack's fifth byte, '0010'.
pub(crate) const MPEG_ONE_PACK_PREFIX: (u8, u8) = (0xF0, 0x20);
/// The marker bits of an MPEG-1 pack header, by byte.
pub(crate) const MPEG_ONE_PACK_MARKERS: [(usize, u8); 5] = [(4, 0x01), (6, 0x01), (8, 0x01), (9, 0x80), (11, 0x01)];
/// The start code prefix (section 2.5.3.4).
pub(crate) const START_CODE_PREFIX: &[u8] = &[0x00, 0x00, 0x01];
/// The smallest stream identifier after a pack: the end code, 0xB9 (section 2.5.3.2).
pub(crate) const SMALLEST_STREAM_IDENTIFIER: u8 = 0xB9;

/// The length of a DIF block (`iec-61834-2.md`, section 2).
pub(crate) const DIF_BLOCK_LENGTH: usize = 80;
/// The length of a DIF block's ID.
pub(crate) const DIF_IDENTIFIER_LENGTH: usize = 3;
/// The bits of `SCT`.
pub(crate) const DIF_SECTION_BITS: u32 = 3;
/// The arbitrary bits of the ID's first byte.
pub(crate) const DIF_ARBITRARY_BITS: u32 = 4;
/// The bits of `Dseq`.
pub(crate) const DIF_SEQUENCE_BITS: u32 = 4;
/// The reserved bits after `FSC`.
pub(crate) const DIF_CHANNEL_RESERVED_BITS: u32 = 3;
/// Those bits, set ("Reserved bits are set to 1").
pub(crate) const DIF_CHANNEL_RESERVED: u32 = 0b111;
/// The section type and block number of a DIF sequence's first six blocks: the header, two subcode and three VAUX
/// blocks.
pub(crate) const DIF_FIRST_BLOCKS: [(u32, u32); 6] = [(0, 0), (1, 0), (1, 1), (2, 0), (2, 1), (2, 2)];

/// The magic numbers of AMR, AMR-WB and their multichannel forms (RFC 4867, sections 5.1 and 5.2).
pub(crate) const AMR_MAGICS: &[&[u8]] = &[b"#!AMR\n", b"#!AMR-WB\n", b"#!AMR_MC1.0\n", b"#!AMR-WB_MC1.0\n"];
/// `capture_pattern` (RFC 3533, section 6).
pub(crate) const OGG_MAGIC: &[u8] = b"OggS";
/// `stream_structure_version`.
pub(crate) const OGG_VERSION: u32 = 0;
/// The bits of `header_type_flag` that a first page fixes: continued packet and beginning of stream.
pub(crate) const OGG_FLAGS_FIRST: u32 = 0x03;
/// Their value on a first page.
pub(crate) const OGG_FIRST_PAGE: u32 = 0x02;
/// The length of the signature: `capture_pattern`, `stream_structure_version` and `header_type_flag`.
pub(crate) const OGG_SIGNATURE_LENGTH: usize = 6;
/// The `fLaC` signature (RFC 9639, section 6).
pub(crate) const FLAC_MAGIC: &[u8] = b"fLaC";
/// The block type of a streaminfo block, 0, after the last-block flag (RFC 9639, section 8.1).
pub(crate) const FLAC_STREAMINFO_TYPE: u32 = 0;
/// The bits of the block type.
pub(crate) const STREAMINFO_TYPE_BITS: u32 = 7;
/// The length of a streaminfo block, 34 (section 8.2).
pub(crate) const FLAC_STREAMINFO_LENGTH: u32 = 34;
/// The bits of a metadata block's length.
pub(crate) const STREAMINFO_LENGTH_BITS: u32 = 24;
/// `mFileType` (Core Audio Format Specification, CAF file header).
pub(crate) const CAF_MAGIC: &[u8] = b"caff";
/// `mFileVersion` 1.
pub(crate) const CAF_VERSION: &[u8] = &[0x00, 0x01];
/// `mFileFlags` 0.
pub(crate) const CAF_FLAGS: &[u8] = &[0x00, 0x00];
/// The format signature of TTA1 (`tausoft-tta`).
pub(crate) const TTA_MAGIC: &[u8] = b"TTA1";
/// `ckID` of a WavPack block (WavPack 5 File Format, section 2.0).
pub(crate) const WAVPACK_MAGIC: &[u8] = b"wvpk";
/// Where `version` is.
pub(crate) const WAVPACK_VERSION_AT: usize = 8;
/// Its length.
pub(crate) const WAVPACK_VERSION_LENGTH: usize = 2;
/// The low byte of the smallest version valid for decode, 0x402, which comes first.
pub(crate) const WAVPACK_SMALLEST_LOW_VERSION: u8 = 0x02;
/// The low byte of the largest, 0x410.
pub(crate) const WAVPACK_LARGEST_LOW_VERSION: u8 = 0x10;
/// The high byte of every version from 0x402 to 0x410.
pub(crate) const WAVPACK_HIGH_VERSION: u8 = 0x04;
/// The signature of IVF (`multimedia-wiki-ivf`).
pub(crate) const IVF_MAGIC: &[u8] = b"DKIF";
/// The version 0, little-endian.
pub(crate) const IVF_VERSION: &[u8] = &[0x00, 0x00];
/// The header length 32, little-endian.
pub(crate) const IVF_HEADER_LENGTH: &[u8] = &[0x20, 0x00];
/// The signature of FLV (Adobe Flash Video File Format Specification 10.1, annex E.2).
pub(crate) const FLV_MAGIC: &[u8] = b"FLV";
/// Where the type flags are.
pub(crate) const FLV_FLAGS_AT: usize = 4;
/// The reserved bits of the type flags.
pub(crate) const FLV_RESERVED_FLAGS: u8 = 0xFA;
/// Where `DataOffset` is.
pub(crate) const FLV_DATA_OFFSET_AT: usize = 5;
/// The smallest `DataOffset`, the header of version 1.
pub(crate) const FLV_SMALLEST_HEADER: usize = 9;
/// `PreviousTagSize0`, always 0 (annex E.3).
pub(crate) const FLV_FIRST_TAG_SIZE: &[u8] = &[0x00, 0x00, 0x00, 0x00];
/// The length of a 32-bit field.
pub(crate) const FIELD_LENGTH: usize = 4;
/// The object ID of a RealMedia file, ".RMF" (`realnetworks-rmff`).
pub(crate) const REAL_MEDIA_MAGIC: &[u8] = b".RMF";
/// Where `object_version` is, after the object ID and size.
pub(crate) const REAL_MEDIA_VERSION_AT: usize = 8;
/// The versions of the file header, big-endian (`multimedia-wiki-realmedia`).
pub(crate) const REAL_MEDIA_VERSIONS: &[&[u8]] = &[&[0x00, 0x00], &[0x00, 0x01]];
/// The header signature of RealAudio (`multimedia-wiki-realmedia`).
pub(crate) const REAL_AUDIO_MAGIC: &[u8] = &[0x2E, 0x72, 0x61, 0xFD];
/// The versions 3, 4 and 5, big-endian.
pub(crate) const REAL_AUDIO_VERSIONS: &[&[u8]] = &[&[0x00, 0x03], &[0x00, 0x04], &[0x00, 0x05]];
/// The header object's GUID 75B22630-668E-11CF-A6D9-00AA0062CE6C, little-endian (ASF specification, sections 3.1
/// and 10.1).
pub(crate) const ASF_HEADER_GUID: &[u8] = &[
  0x30, 0x26, 0xB2, 0x75, 0x8E, 0x66, 0xCF, 0x11, 0xA6, 0xD9, 0x00, 0xAA, 0x00, 0x62, 0xCE, 0x6C,
];
/// The identifiers of a video manager and a video title set information file (`dvdinfo-ifo`, `dvdinfo-ifo-vts`).
pub(crate) const DVD_VIDEO_MAGICS: &[&[u8]] = &[b"DVDVIDEO-VMG", b"DVDVIDEO-VTS"];
