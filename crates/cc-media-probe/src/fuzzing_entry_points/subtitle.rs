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

//! Codec targets of the subtitle headers of plan Phase 4, task 10 (test kit sections 6.2 and 6.3): 3GPP timed text,
//! WebVTT and VobSub as a container carries them, and the segments of PGS and DVB subtitles, through the record check
//! that every codec target shares, with the subtitle mapping's own rules.

use super::constants::{
  DVB_SUBTITLE_ROUTES, PGS_ROUTES, TIMED_TEXT_DESCRIPTION, VOBSUB_INDEX_TEXT, WEBVTT_HEADER_TEXT,
};
use super::records::routed;
use super::{Parser, Reached};
use crate::codecs::reading::Mapped;
use crate::codecs::subtitle::dvb_subtitle::DvbSubtitleHeader;
use crate::codecs::subtitle::pgs::PgsHeader;
use crate::codecs::subtitle::three_gpp_timed_text::ThreeGppTimedTextHeader;
use crate::codecs::subtitle::vobsub::VobSubHeader;
use crate::codecs::subtitle::webvtt::WebVttHeader;
use crate::codecs::{Assembled, AudioHeader, VideoHeader};
use crate::details::CodecDetails;
use crate::model::TextEncoding;

/// Runs a 3GPP timed text sample description, from `displayFlags`.
#[must_use]
pub fn three_gpp_timed_text(input: &[u8]) -> Reached {
  let forms = [(TIMED_TEXT_DESCRIPTION, ())];
  routed::<ThreeGppTimedTextHeader>(input, Parser::ThreeGppTimedText, &forms, subtitle_holds)
}

/// Runs a WebVTT header text, as a container carries it.
#[must_use]
pub fn webvtt_codec(input: &[u8]) -> Reached {
  let forms = [(WEBVTT_HEADER_TEXT, ())];
  routed::<WebVttHeader>(input, Parser::WebVttCodec, &forms, subtitle_holds)
}

/// Runs a VobSub index text, as Matroska's private data holds it.
#[must_use]
pub fn vobsub_codec(input: &[u8]) -> Reached {
  let forms = [(VOBSUB_INDEX_TEXT, ())];
  routed::<VobSubHeader>(input, Parser::VobSubCodec, &forms, subtitle_holds)
}

/// Runs PGS segments, from their type or from their magic number.
#[must_use]
pub fn pgs_codec(input: &[u8]) -> Reached {
  routed::<PgsHeader>(input, Parser::PgsCodec, PGS_ROUTES, subtitle_holds)
}

/// Runs DVB subtitle segments, alone or in a PES packet's data field.
#[must_use]
pub fn dvb_subtitle(input: &[u8]) -> Reached {
  routed::<DvbSubtitleHeader>(input, Parser::DvbSubtitle, DVB_SUBTITLE_ROUTES, subtitle_holds)
}

/// What the mapping of a subtitle header holds: the details fit the header's status and are those of `parser`'s
/// codec, no audio or video field is given, a canvas has no dimension of 0, and WebVTT alone, unless it is malformed,
/// gives an encoding, UTF-8.
fn subtitle_holds<Header>(mapped: &Mapped, ending: &Assembled<Header, ()>, parser: Parser) -> bool {
  let kind = matches!(
    (&mapped.details, parser),
    (CodecDetails::ThreeGppTimedText(_), Parser::ThreeGppTimedText)
      | (CodecDetails::WebVtt(_), Parser::WebVttCodec)
      | (CodecDetails::VobSub(_), Parser::VobSubCodec)
      | (CodecDetails::Pgs(_), Parser::PgsCodec)
      | (CodecDetails::DvbSubtitle(_), Parser::DvbSubtitle)
  );
  let subtitle = &mapped.subtitle;
  let malformed = matches!(ending, Assembled::Malformed);
  let encoding = (parser == Parser::WebVttCodec && !malformed).then_some(TextEncoding::Utf8);
  kind
    && fits_status(&mapped.details, ending)
    && mapped.audio == AudioHeader::default()
    && mapped.video == VideoHeader::default()
    && subtitle.text_encoding == encoding
    && subtitle
      .canvas_size
      .as_ref()
      .is_none_or(|(size, _)| !malformed && size.width() > 0 && size.height() > 0)
}

/// Whether `details` may stand beside the status of a header that ended so.
fn fits_status<Header>(details: &CodecDetails, ending: &Assembled<Header, ()>) -> bool {
  let status = ending.status();
  match details {
    CodecDetails::ThreeGppTimedText(details) => details.fits_status(&status),
    CodecDetails::WebVtt(details) => details.fits_status(&status),
    CodecDetails::VobSub(details) => details.fits_status(&status),
    CodecDetails::Pgs(details) => details.fits_status(&status),
    CodecDetails::DvbSubtitle(details) => details.fits_status(&status),
    _ => false,
  }
}

#[cfg(test)]
mod tests {
  use super::{Reached, dvb_subtitle, pgs_codec, three_gpp_timed_text, vobsub_codec, webvtt_codec};

  /// A target, a valid input of several parts in its first representation, and the number of its representations.
  type Case = (fn(&[u8]) -> Reached, &'static [u8], u8);

  /// Two display definitions, the first with a window, an end of display set segment, a segment of another type and a
  /// page, as a stream of several display sets holds them.
  const DVB: &[u8] = b"\x0f\x14\0\x01\0\x0d\x28\x07\x7f\x04\x37\x02\x58\x05\x27\x01\xf8\x04\x37\
    \x0f\x14\0\x01\0\x05\x10\x04\xff\x02\xcf\x0f\x80\0\x01\0\0\x0f\x13\0\x01\0\x02\xaa\xbb\x0f\x10\0\x01\0\x02\x1e\x18";
  /// An object and an end of display set segment, and a composition of two objects, one of them cropped.
  const PGS: &[u8] = b"\x15\0\x02\x09\x09\x80\0\0\x16\0\x23\x07\x80\x04\x38\x10\x01\xae\x80\0\0\x02\
    \0\0\0\0\0\0\0\0\0\x01\0\x40\0\0\0\0\0\0\0\0\0\0\0\0";
  /// A signature line, a line of the header, a comment, a style block, a region and a cue.
  const WEBVTT: &[u8] =
    b"WEBVTT a\xc3\xa9\nKind: x\n\nNOTE n\n\nSTYLE\r\na {}\r\n\r\nREGION\nid:b width:9%\n\n1\n0 --> 1\nt";
  /// A comment, a size, a line without a name and one with a value.
  const VOBSUB: &[u8] = b"# c\nsize: 72x48\r\nno name\nalpha: 1%\n";
  /// A description of zeros with a box to pass over and a table of two fonts.
  const TIMED_TEXT: &[u8] = b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\
    \0\0\0\x09free\x01\0\0\0\x13ftab\0\x02\0\x01\x02ab\0\x02\x01\xc3";

  /// Every input that one changed byte, or a cut, makes of a valid one of several parts reaches the same however its
  /// bytes come: the fuzz runs of plan Phase 4, task 10, found a second display definition past the end of a stream to
  /// take the first one's fields with it.
  #[test]
  fn no_damaged_input_of_several_parts_makes_the_deliveries_disagree() {
    let targets: [Case; 5] = [
      (dvb_subtitle, DVB, 4),
      (pgs_codec, PGS, 1),
      (webvtt_codec, WEBVTT, 1),
      (vobsub_codec, VOBSUB, 1),
      (three_gpp_timed_text, TIMED_TEXT, 1),
    ];
    for (target, valid, codes) in targets {
      let whole = [&[0, 1, 0, 0, 0, 0][..], valid].concat();
      assert_eq!(target(&whole).outcome(), "parsed");
      let agrees = |bytes: &[u8]| {
        let length = u32::try_from(bytes.len()).unwrap().to_be_bytes();
        for code in 0..codes {
          for context in [[&[code, 0][..], &length].concat(), vec![code, 1, 0, 0, 0, 0]] {
            let reached = target(&[&context[..], bytes].concat());
            assert!(!reached.is_mismatch(), "{context:?} {bytes:?}");
          }
        }
      };
      for place in 0..valid.len() {
        agrees(&valid[..place]);
        for value in [
          0,
          1,
          2,
          3,
          8,
          9,
          10,
          0x0f,
          0x10,
          0x14,
          0x16,
          0x80,
          0xff,
          valid[place] ^ 1,
        ] {
          let mut damaged = valid.to_vec();
          damaged[place] = value;
          agrees(&damaged);
          agrees(&damaged[..valid.len().checked_sub(1).unwrap()]);
        }
      }
      agrees(valid);
    }
  }
}
