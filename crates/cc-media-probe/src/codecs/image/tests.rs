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

//! The reader of an attached picture's image header on the fixtures, on every split and cut of them and on each fault,
//! and what it gives an attachment.

use super::{DeclaredPicture, ImageHeader, PictureHeader};
use crate::Limits;
use crate::codecs::reading::{Fields, alike_under_limits, assemble, deliver, fixture, offered};
use crate::codecs::{Assembled, Framing};

/// How `bytes` end and what their header gives an attachment of which the file declares nothing.
fn inspect(bytes: &[u8]) -> (Assembled<ImageHeader, ()>, PictureHeader) {
  let (ending, header) = assemble::<ImageHeader>((), Framing::Stream, bytes, &[bytes], &Limits::new());
  let picture = header.completes(&ending, &DeclaredPicture::default());
  (ending, picture)
}

fn codes(picture: &PictureHeader) -> Vec<&'static str> {
  picture.findings.iter().map(|finding| finding.description().1).collect()
}

/// The fixtures with the media type and the size that each states.
const FIXTURES: [(&str, &str, u64, u64); 7] = [
  ("image/jpeg", "image/jpeg", 640, 480),
  ("image/png", "image/png", 600, 800),
  ("image/gif", "image/gif", 320, 240),
  ("image/bitmap", "image/bmp", 200, 100),
  ("image/webp-lossy", "image/webp", 176, 144),
  ("image/webp-lossless", "image/webp", 386, 395),
  ("image/webp-extended", "image/webp", 1_000, 2_000),
];

#[test]
fn reads_the_format_and_the_size_of_each_picture() {
  assert!(std::mem::size_of::<ImageHeader>() <= ImageHeader::CHARGE);
  for (name, media_type, width, height) in FIXTURES {
    let bytes = fixture(name);
    let (whole, picture) = inspect(&bytes);
    let expected = PictureHeader {
      media_type: Some(media_type),
      width: Some(width),
      height: Some(height),
      findings: Vec::new(),
    };
    assert_eq!(picture, expected, "{name}");
    let limits = Limits::new();
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    for framing in [Framing::Packet, Framing::Stream] {
      assert_eq!(
        deliver::<ImageHeader>((), framing, &bytes, &singles, &limits),
        whole,
        "{name}"
      );
      for first in 0..=bytes.len() {
        let (head, tail) = bytes.split_at(first);
        assert_eq!(
          deliver::<ImageHeader>((), framing, &bytes, &[head, tail], &limits),
          whole,
          "{name} {first}"
        );
      }
    }
    for held in 1..=bytes.len() {
      for [(ending, _), _] in alike_under_limits::<ImageHeader>((), &bytes, held) {
        assert_ne!(ending, Assembled::Malformed, "{name} {held}");
      }
    }
  }
}

#[test]
fn a_cut_picture_gives_what_was_read_before_the_cut() {
  for (name, media_type, width, height) in FIXTURES {
    let bytes = fixture(name);
    for end in 0..bytes.len() {
      let (ending, picture) = inspect(&bytes[..end]);
      // A JPEG segment that the picture's end cuts is malformed, as in a Motion JPEG frame.
      let segment_cut = ending == Assembled::Malformed && media_type == "image/jpeg";
      assert!(
        segment_cut || matches!(ending, Assembled::Ended { .. } | Assembled::Parsed(_)),
        "{name} {end}"
      );
      assert!(
        picture.media_type.is_none_or(|found| found == media_type),
        "{name} {end}"
      );
      assert!(picture.width.is_none_or(|found| found == width), "{name} {end}");
      assert!(picture.height.is_none_or(|found| found == height), "{name} {end}");
      let expected: &[&str] = if segment_cut { &["attachment.image_header"] } else { &[] };
      assert_eq!(codes(&picture), expected, "{name} {end}");
    }
  }
}

#[test]
fn passes_the_segments_of_a_jpeg_image_over_without_holding_them() {
  let bytes = fixture("image/jpeg");
  // Three segments of the largest length after SOI, as a picture with a color profile and a thumbnail has.
  let segment = [&[0xff, 0xe2, 0xff, 0xff][..], &vec![0; 65_533]].concat();
  let large = [&bytes[..2], &segment, &segment, &segment, &bytes[2..]].concat();
  let pieces: Vec<&[u8]> = large.chunks(4_096).collect();
  let limits = Limits::new().with_header_bytes_per_stream(u64::try_from(ImageHeader::CHARGE + 4_096).unwrap());
  let (ending, header, work) = offered::<ImageHeader>((), Framing::Stream, None, &pieces, &limits);
  let picture = header.completes(&ending.unwrap(), &DeclaredPicture::default());
  assert_eq!((picture.width, picture.height), (Some(640), Some(480)));
  assert!(work < 100, "{work}");
}

#[test]
fn bytes_of_no_format_known_give_nothing() {
  for bytes in [
    &b"plain text"[..],
    b"\x89PNX0000",
    b"GIF88a\x01\0\x01\0",
    b"BIG",
    b"RIFF\0\0\0\0WAVEfmt ",
    b"\xff\x4f\xff\x51",
    b"BM\0\0\0\0\0\0\0\0\0\0\0\0\x0d\0\0\0",
    // Texts that begin as a bitmap does, whose size of a header is one of many.
    b"BMW owner's manual, second edition",
    b"BM\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n",
  ] {
    let (ending, picture) = inspect(bytes);
    assert!(matches!(ending, Assembled::Parsed(_)), "{bytes:?} {ending:?}");
    assert_eq!(picture, PictureHeader::default(), "{bytes:?}");
  }
}

#[test]
fn a_header_that_contradicts_its_format_shows_the_format_alone() {
  let png = fixture("image/png");
  let mut other_chunk = png.clone();
  other_chunk[12] = b'X';
  let mut other_length = png;
  other_length[11] = 12;
  let lossy = fixture("image/webp-lossy");
  let mut interframe = lossy.clone();
  interframe[20] |= 1;
  let mut other_code = lossy.clone();
  other_code[23] = 0;
  let mut future = lossy.clone();
  future[20] |= 0x0e;
  let mut unknown_chunk = lossy;
  unknown_chunk[15] = b'9';
  let mut other_signature = fixture("image/webp-lossless");
  other_signature[20] = 0;
  let mut other_version = fixture("image/webp-lossless");
  other_version[24] |= 0x20;
  // Chunks too small for the fields that they hold.
  let mut small_lossy = fixture("image/webp-lossy");
  small_lossy[16] = 9;
  let mut small_lossless = fixture("image/webp-lossless");
  small_lossless[16] = 4;
  let mut small_extended = fixture("image/webp-extended");
  small_extended[16] = 9;
  // A JPEG image of tables alone, and one whose marker begins none.
  let tables = b"\xff\xd8\xff\xd9".to_vec();
  let no_marker = b"\xff\xd8\x00\x00".to_vec();
  for (bytes, media_type) in [
    (other_chunk, "image/png"),
    (other_length, "image/png"),
    (interframe, "image/webp"),
    (other_code, "image/webp"),
    (future, "image/webp"),
    (unknown_chunk, "image/webp"),
    (other_signature, "image/webp"),
    (other_version, "image/webp"),
    (small_lossy, "image/webp"),
    (small_lossless, "image/webp"),
    (small_extended, "image/webp"),
    (tables, "image/jpeg"),
    (no_marker, "image/jpeg"),
  ] {
    let (ending, picture) = inspect(&bytes);
    assert_eq!(ending, Assembled::Malformed, "{bytes:?}");
    assert_eq!(
      (picture.media_type, picture.width, picture.height),
      (Some(media_type), None, None)
    );
    assert_eq!(codes(&picture), ["attachment.image_header"]);
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    assert_eq!(
      deliver::<ImageHeader>((), Framing::Stream, &bytes, &singles, &Limits::new()),
      ending
    );
  }
}

#[test]
fn a_size_that_the_format_does_not_allow_gives_none() {
  let changed = |name: &str, place: usize, value: &[u8]| {
    let mut bytes = fixture(name);
    bytes[place..place + value.len()].copy_from_slice(value);
    inspect(&bytes).1
  };
  for picture in [
    changed("image/png", 16, &[0; 4]),
    changed("image/png", 20, &[0x80, 0, 0, 0]),
    changed("image/gif", 6, &[0; 2]),
    changed("image/bitmap", 18, &[0xff; 4]),
    changed("image/bitmap", 22, &[0; 4]),
    changed("image/webp-lossy", 26, &[0; 2]),
    // A canvas of 65,536 by 65,536 pixels, one more than RFC 9649 allows, each dimension less 1.
    changed("image/webp-extended", 24, &[0xff, 0xff, 0, 0xff, 0xff, 0]),
    changed("image/jpeg", 27, &[0; 2]),
  ] {
    assert_eq!((picture.width, picture.height), (None, None), "{picture:?}");
    assert_eq!(codes(&picture), ["attachment.image_size"]);
    assert!(picture.media_type.is_some());
  }
  // The largest PNG dimension, a bitmap whose rows run from the bottom, and a JPEG image whose scan states its height.
  let largest = changed("image/png", 16, &[0x7f, 0xff, 0xff, 0xff]);
  assert_eq!((largest.width, codes(&largest)), (Some(0x7fff_ffff), vec![]));
  assert_eq!(changed("image/bitmap", 22, &[9, 0, 0, 0]).height, Some(9));
  let canvas = changed("image/webp-extended", 24, &[0xff, 0xff, 0, 0xfe, 0xff, 0]);
  assert_eq!((canvas.width, canvas.height), (Some(65_536), Some(65_535)));
  assert_eq!(codes(&canvas), [""; 0]);
  let later = changed("image/jpeg", 25, &[0; 2]);
  assert_eq!((later.width, later.height, codes(&later)), (Some(640), None, vec![]));
}

#[test]
fn an_older_bitmap_and_an_extended_jpeg_image_show_their_format_alone() {
  let mut older = fixture("image/bitmap");
  older[14] = 12;
  let extended = b"\xff\xd8\xff\xf7\x00\x02".to_vec();
  for (bytes, media_type) in [(older, "image/bmp"), (extended, "image/jpeg")] {
    let (ending, picture) = inspect(&bytes);
    assert!(
      matches!(ending, Assembled::Parsed(_) | Assembled::UnsupportedVersion),
      "{ending:?}"
    );
    assert_eq!(
      (picture.media_type, picture.width, codes(&picture)),
      (Some(media_type), None, vec![])
    );
  }
}

#[test]
fn an_attachment_takes_each_field_that_its_file_leaves_out() {
  let bytes = fixture("image/png");
  let (ending, header) = assemble::<ImageHeader>((), Framing::Stream, &bytes, &[&bytes], &Limits::new());
  let given = |media_type: Option<&str>, width: Option<u64>, height: Option<u64>| {
    let declared = DeclaredPicture {
      media_type,
      width,
      height,
    };
    let picture = header.completes(&ending, &declared);
    let findings = codes(&picture);
    (
      declared.needs_header(),
      picture.media_type,
      picture.width,
      picture.height,
      findings,
    )
  };
  let png = Some("image/png");
  assert_eq!(given(None, None, None), (true, png, Some(600), Some(800), vec![]));
  assert_eq!(given(png, Some(1), None), (true, None, None, Some(800), vec![]));
  assert_eq!(given(None, Some(1), Some(2)), (true, png, None, None, vec![]));
  assert_eq!(given(png, Some(1), Some(2)), (false, None, None, None, vec![]));
  // Another of the formats contradicts the bytes, and any other declared type does not; each stays as declared.
  let conflict = vec!["attachment.media_type"];
  assert_eq!(
    given(Some("image/jpeg"), None, None),
    (true, None, Some(600), Some(800), conflict)
  );
  assert_eq!(
    given(Some("application/octet-stream"), None, None),
    (true, None, Some(600), Some(800), vec![])
  );
}
