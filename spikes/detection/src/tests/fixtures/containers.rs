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

//! Container fixtures.

use crate::tests::support::padded;

/// An EBML header of RFC 8794, section 8.1, with the elements of section 11.2 and the `DocType` `document_type`, and the
/// ID of a Matroska `Segment` after it.
pub fn ebml(document_type: &[u8]) -> Vec<u8> {
  let mut body = vec![
    0x42, 0x86, 0x81, 0x01, 0x42, 0xF7, 0x81, 0x01, 0x42, 0xF2, 0x81, 0x04, 0x42, 0xF3, 0x81, 0x08,
  ];
  body.extend([0x42, 0x82, 0x80 | u8::try_from(document_type.len()).unwrap()]);
  body.extend(document_type);
  body.extend([0x42, 0x87, 0x81, 0x04, 0x42, 0x85, 0x81, 0x02]);
  let mut bytes = vec![0x1A, 0x45, 0xDF, 0xA3, 0x80 | u8::try_from(body.len()).unwrap()];
  bytes.extend(body);
  bytes.extend([0x18, 0x53, 0x80, 0x67, 0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
  bytes
}

/// A file-type box with `major` and `compatible`, then a movie box's header.
pub fn file_type(major: &[u8], compatible: &[&[u8]]) -> Vec<u8> {
  let size = u32::try_from(compatible.len().saturating_mul(4).saturating_add(16)).unwrap();
  let mut bytes = size.to_be_bytes().to_vec();
  bytes.extend(b"ftyp");
  bytes.extend(major);
  bytes.extend([0, 0, 2, 0]);
  for brand in compatible {
    bytes.extend(*brand);
  }
  bytes.extend([0, 0, 0, 8]);
  bytes.extend(b"moov");
  bytes
}

/// A RIFF-like form of `identifier` and `form`, whose first chunk is `first`.
pub fn riff(identifier: &[u8], form: &[u8], first: &[u8]) -> Vec<u8> {
  let mut bytes = identifier.to_vec();
  bytes.extend(if identifier == b"RIFF" {
    [36, 0, 0, 0]
  } else {
    [0xFF; 4]
  });
  bytes.extend(form);
  bytes.extend(first);
  bytes.extend([16, 0, 0, 0]);
  padded(bytes, 16, 0)
}

/// An Ogg page that begins a logical bitstream, of one segment (RFC 3533, section 6).
pub fn ogg() -> Vec<u8> {
  let mut bytes = b"OggS".to_vec();
  bytes.extend([0x00, 0x02]);
  bytes.extend([0; 8]);
  bytes.extend([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 19]);
  bytes.extend(b"OpusHead");
  padded(bytes, 11, 1)
}

/// `fLaC` and a streaminfo block that is the last (RFC 9639, sections 8.1 and 8.2).
pub fn flac() -> Vec<u8> {
  let mut bytes = b"fLaC".to_vec();
  bytes.extend([0x80, 0x00, 0x00, 0x22]);
  bytes.extend([
    0x10, 0x00, 0x10, 0x00, 0, 0, 0x0E, 0, 0x10, 0x00, 0x0A, 0xC4, 0x42, 0xF0, 0, 0, 0, 0,
  ]);
  padded(bytes, 16, 0)
}

/// Five transport packets of `length` bytes, each behind `header` bytes of a 192-byte packet's header.
pub fn transport(length: usize, header: usize) -> Vec<u8> {
  let mut bytes = Vec::new();
  for continuity in 0..5_u8 {
    bytes.extend(std::iter::repeat_n(0, header));
    bytes.extend([0x47, 0x40, 0x00, 0x10 | continuity]);
    bytes.extend(std::iter::repeat_n(
      0xFF,
      length.saturating_sub(header).saturating_sub(4),
    ));
  }
  bytes
}

/// An MPEG-2 pack header without stuffing (ITU-T H.222.0, section 2.5.3.3), then a system header's start code.
pub fn program_stream() -> Vec<u8> {
  let mut bytes = vec![
    0x00, 0x00, 0x01, 0xBA, 0x44, 0x00, 0x04, 0x00, 0x04, 0x01, 0x01, 0x89, 0xC3, 0xF8,
  ];
  bytes.extend([0x00, 0x00, 0x01, 0xBB, 0x00, 0x0C]);
  padded(bytes, 12, 0xFF)
}

/// The `riff` GUID, a size, and the `wave` GUID of Wave64.
pub fn wave64() -> Vec<u8> {
  let mut bytes = vec![
    0x72, 0x69, 0x66, 0x66, 0x2E, 0x91, 0xCF, 0x11, 0xA5, 0xD6, 0x28, 0xDB, 0x04, 0xC1, 0x00, 0x00,
  ];
  bytes.extend(100_u64.to_le_bytes());
  bytes.extend([
    0x77, 0x61, 0x76, 0x65, 0xF3, 0xAC, 0xD3, 0x11, 0x8C, 0xD1, 0x00, 0xC0, 0x4F, 0x8E, 0xDB, 0x8A,
  ]);
  padded(bytes, 16, 0)
}

/// An ASF header object's GUID, its size and its count of objects.
pub fn asf() -> Vec<u8> {
  let mut bytes = vec![
    0x30, 0x26, 0xB2, 0x75, 0x8E, 0x66, 0xCF, 0x11, 0xA6, 0xD9, 0x00, 0xAA, 0x00, 0x62, 0xCE, 0x6C,
  ];
  bytes.extend(30_u64.to_le_bytes());
  bytes.extend([0, 0, 0, 0, 1, 2]);
  bytes
}

/// An ADIF header without a copyright identifier (`iso-iec-13818-7.md`, section 3).
pub fn adif() -> Vec<u8> {
  [b"ADIF".as_slice(), &[0x00, 0x00, 0x7D, 0x00, 0x00, 0x00, 0x00, 0x00]].concat()
}

/// A TTA1 header (`tausoft-tta`).
pub fn tta() -> Vec<u8> {
  [
    b"TTA1".as_slice(),
    &[1, 0, 2, 0, 16, 0, 0x44, 0xAC, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0],
  ]
  .concat()
}

/// An IVF header of VP8 (`multimedia-wiki-ivf`).
pub fn ivf() -> Vec<u8> {
  [
    b"DKIF".as_slice(),
    &[0, 0, 32, 0],
    b"VP80",
    &[0x40, 1, 0xF0, 0, 30, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
  ]
  .concat()
}

/// A RealMedia file header of object version 0 (`realnetworks-rmff`).
pub fn real_media() -> Vec<u8> {
  [
    b".RMF".as_slice(),
    &[0, 0, 0, 18, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4],
    b"PROP",
  ]
  .concat()
}

/// An ID3v2.4 tag header of `size` bytes of frames (ID3v2.4 structure, section 3.1), followed by `size` zero bytes.
pub fn tag(size: usize) -> Vec<u8> {
  let syncsafe = [
    (size >> 21) & 0x7F,
    (size >> 14) & 0x7F,
    (size >> 7) & 0x7F,
    size & 0x7F,
  ];
  let mut bytes = vec![b'I', b'D', b'3', 4, 0, 0];
  bytes.extend(syncsafe.iter().map(|byte| u8::try_from(*byte).unwrap()));
  padded(bytes, size, 0)
}

/// A box of `name` whose body is `body`.
pub fn boxed(name: &[u8], body: &[u8]) -> Vec<u8> {
  let mut bytes = u32::try_from(body.len().saturating_add(8))
    .unwrap()
    .to_be_bytes()
    .to_vec();
  bytes.extend(name);
  bytes.extend(body);
  bytes
}
