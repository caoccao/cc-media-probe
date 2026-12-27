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

//! The reader of a WebVTT header text on the fixtures, on each block that its parsing algorithm tells apart and on each
//! cut, and its details.

use super::WebVttHeader;
use crate::Limits;
use crate::codecs::reading::{
  MapHeader, Mapped, Parser, deliver, fits_status, fixture, gives_nothing_under_less_work, offered, read, unstated,
  verify,
};
use crate::codecs::{Assembled, Assembler, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::details::{CodecDetails, WebVttDetails, WebVttRegion};
use crate::input::{Budget, NoOptionalMemory};
use crate::model::TextEncoding;

fn details(mapped: Mapped) -> WebVttDetails {
  match mapped.details {
    CodecDetails::WebVtt(details) => details,
    other => panic!("{other:?}"),
  }
}

/// The details of `text`, which is a whole header.
fn header(text: &str) -> WebVttDetails {
  let (ending, mapped) = read::<WebVttHeader>((), text.as_bytes());
  assert!(matches!(ending, Assembled::Parsed(_)), "{text:?} {ending:?}");
  details(mapped)
}

/// The settings of the one region whose lines after the first are `settings`.
fn region(settings: &str) -> (WebVttRegion, usize) {
  let text = format!("WEBVTT\n\nREGION\n{settings}\n");
  let (_, mapped) = read::<WebVttHeader>((), text.as_bytes());
  let findings = mapped.findings.len();
  (details(mapped).regions()[0].clone(), findings)
}

#[test]
fn reads_the_blocks_of_a_header() {
  let mapped = verify::<WebVttHeader>((), "webvtt/header-text");
  assert_eq!(mapped.subtitle.text_encoding, Some(TextEncoding::Utf8));
  assert_eq!(mapped.subtitle.canvas_size, None);
  let details = details(mapped);
  assert_eq!(details.signature_text(), Some("with text after the signature"));
  assert_eq!(details.style_blocks(), ["::cue {\n  color: papayawhip;\n}"]);
  let [region] = details.regions() else {
    panic!("{details:?}");
  };
  assert_eq!(
    (region.identifier(), region.width(), region.lines()),
    (Some("bill"), Some("40%"), Some(3))
  );
  assert_eq!(
    (region.region_anchor(), region.viewport_anchor()),
    (Some("0%,100%"), Some("10%,90%"))
  );
  assert_eq!(region.scroll_up(), Some(true));
}

#[test]
fn a_header_can_hold_its_signature_alone() {
  let mapped = verify::<WebVttHeader>((), "webvtt/signature-alone");
  assert_eq!(details(mapped).signature_text(), None);
  for text in [
    "\u{feff}WEBVTT",
    "WEBVTT \t",
    "WEBVTT\n",
    "WEBVTT\r\n\r\n",
    "WEBVTT\n\nNOTE one\ntwo",
  ] {
    let details = header(text);
    assert_eq!(details.signature_text(), None, "{text:?}");
    assert!(details.style_blocks().is_empty() && details.regions().is_empty());
  }
  assert_eq!(
    header("WEBVTT\t  Kind: captions \r\n").signature_text(),
    Some("Kind: captions")
  );
}

#[test]
fn a_text_without_the_signature_or_of_another_encoding_is_malformed() {
  for text in [
    &b"WEBVT"[..],
    b"WEBVTTX",
    b"webvtt\n",
    b"\xef\xbb",
    b"\xef\xbb\xbfWEB",
    b"1\n00:00 --> 00:01\n",
  ] {
    let (ending, mapped) = read::<WebVttHeader>((), text);
    assert_eq!(ending, Assembled::Malformed, "{text:?}");
    assert_eq!(mapped.subtitle.text_encoding, None);
  }
  // The blocks before the fault are kept, and the text of the faulty line is not.
  let text = b"WEBVTT\n\nSTYLE\na {}\n\nSTYLE\nb \xff {}\n\nSTYLE\nc {}\n";
  let (ending, mapped) = read::<WebVttHeader>((), text);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(mapped).style_blocks(), ["a {}"]);
  let (ending, mapped) = read::<WebVttHeader>((), b"WEBVTT \xff\n\nSTYLE\na {}\n");
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(mapped).style_blocks(), [""; 0]);
}

#[test]
fn the_lines_after_the_signature_line_belong_to_no_block() {
  let details = header("WEBVTT\nX-TIMESTAMP-MAP=LOCAL:00:00:00.000\nSTYLE\na {}\n\nSTYLE\nb {}\n");
  assert_eq!(details.style_blocks(), ["b {}"]);
}

#[test]
fn a_cue_ends_the_header() {
  // On a block's first line, on its second after an identifier, and right after the signature line.
  for cue in ["00:00 --> 00:01\none\n", "first\n00:00 --> 00:01\none\n"] {
    let details = header(&format!("WEBVTT\n\nSTYLE\na {{}}\n\n{cue}\nSTYLE\nb {{}}\n"));
    assert_eq!(details.style_blocks(), ["a {}"], "{cue:?}");
  }
  let early = header("WEBVTT\n00:00 --> 00:01\n\nSTYLE\na {}\n");
  assert_eq!(early.style_blocks(), [""; 0]);
  // A block whose third line begins a cue ends before it; nothing after the cue is read, not even as text.
  let text = b"WEBVTT\n\nSTYLE\na {}\n00:00 --> 00:01 \xff\nSTYLE\n";
  let (ending, mapped) = read::<WebVttHeader>((), text);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(details(mapped).style_blocks(), ["a {}"]);
}

#[test]
fn a_block_is_told_by_its_first_line() {
  // White space may follow the name, no other text may, and a name without a line after it begins no block.
  assert_eq!(header("WEBVTT\n\nSTYLE \t\na {}\n").style_blocks(), ["a {}"]);
  for text in [
    "WEBVTT\n\nSTYLED\na {}\n",
    "WEBVTT\n\nSTYLE\n\na {}\n",
    "WEBVTT\n\nstyle\na {}\n",
    "WEBVTT\n\nREGION",
  ] {
    let details = header(text);
    assert!(
      details.style_blocks().is_empty() && details.regions().is_empty(),
      "{text:?}"
    );
  }
  // Each terminator ends a line, and a style sheet keeps its lines apart by a line feed.
  assert_eq!(
    header("WEBVTT\r\rSTYLE\r\na {\rb\n}\r\n\r\n").style_blocks(),
    ["a {\nb\n}"]
  );
}

#[test]
fn a_region_keeps_the_settings_that_its_syntax_allows() {
  let (kept, findings) = region("width:0% lines:0\tid:a id:b other:1 :x y: z");
  assert_eq!(
    (kept.identifier(), kept.width(), kept.lines(), findings),
    (Some("b"), Some("0%"), Some(0), 0)
  );
  for width in ["100%", "99.99%", "100.0%", "007%"] {
    assert_eq!(region(&format!("width:{width}")).0.width(), Some(width));
  }
  for settings in [
    "width:101%",
    "width:100.1%",
    "width:40",
    "width:%",
    "width:.5%",
    "width:5.%",
    "width:-1%",
    "lines:-1",
    "lines:4294967296",
    "regionanchor:1%",
    "regionanchor:1%,2",
    "viewportanchor:,",
    "scroll:down",
  ] {
    let (kept, findings) = region(settings);
    assert_eq!(findings, 1, "{settings}");
    let absent = [kept.width(), kept.region_anchor(), kept.viewport_anchor()];
    assert_eq!(
      (absent, kept.lines(), kept.scroll_up()),
      ([None; 3], None, None),
      "{settings}"
    );
  }
}

/// How `bytes`, given in `pieces`, end where the input ends before the rest of a text of `length` bytes, or of a
/// length that the container does not know.
fn cut(pieces: &[&[u8]], length: Option<usize>) -> (Assembled<WebVttHeader, ()>, WebVttHeader) {
  let mut budget = Budget::new(&Limits::new());
  let mut assembler = Assembler::<Parser<WebVttHeader>>::new((Framing::Packet, ()));
  assert!(assembler.start_packet(&mut budget, length));
  for piece in pieces {
    assembler.offer(&mut budget, &mut NoOptionalMemory, piece, false);
  }
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  (assembler.ending().unwrap().clone(), assembler.into_established())
}

#[test]
fn a_cut_text_gives_nothing_but_a_fault_that_its_bytes_show() {
  let text = b"WEBVTT note\n\nSTYLE\na {}\n\nREGION\nid:one\n\nSTYLE\nb {}\n";
  let faulty = b"WEBVTT note\n\nSTYLE\na {}\n\nSTYLE\nb \xff {}\n";
  for held in 0..text.len() {
    for length in [Some(text.len()), None] {
      let singles: Vec<&[u8]> = text[..held].chunks(1).collect();
      for pieces in [&[&text[..held]][..], &singles] {
        let (ending, header) = cut(pieces, length);
        assert!(
          matches!(ending, Assembled::Ended { fields: false, .. }),
          "{held} {ending:?}"
        );
        assert_eq!(header, WebVttHeader::default(), "{held}");
      }
    }
  }
  for held in 1..faulty.len() {
    for length in [Some(text.len()), None] {
      let singles: Vec<&[u8]> = faulty[..held].chunks(1).collect();
      let runs = [&[&faulty[..held]][..], &singles].map(|pieces| cut(pieces, length));
      assert_eq!(runs[0], runs[1], "{held}");
      // No character of UTF-8 starts with the byte, so it shows the fault as soon as it is held.
      let shown = faulty[..held].contains(&0xff);
      assert_eq!(runs[0].0 == Assembled::Malformed, shown, "{held}");
      if shown {
        let ending = &runs[0].0;
        let budget = &mut Budget::new(&Limits::new());
        let mapped = runs[0].1.mapped(ending, &faulty[..held], budget, 0).unwrap();
        assert!(fits_status(&mapped.details, &ending.status()));
        assert_eq!(details(mapped).style_blocks(), ["a {}"], "{held}");
      }
    }
  }
}

#[test]
fn a_cut_signature_line_hides_no_fault() {
  for (text, shown) in [
    (&b"WEBVTT a\xff b"[..], 9),
    (b"WEBVTT \xc3(", 9),
    (b"\xef\xbb\xbfWEBVTT\t\xe2\x82 ", 13),
  ] {
    for held in 0..text.len() {
      for length in [Some(100), None] {
        let (ending, header) = cut(&[&text[..held]], length);
        assert_eq!(ending == Assembled::Malformed, held >= shown, "{text:?} {held}");
        assert_eq!(header, WebVttHeader::default());
      }
    }
  }
}

#[test]
fn a_text_that_the_work_units_cut_gives_nothing() {
  let bytes = fixture("webvtt/header-text");
  gives_nothing_under_less_work::<WebVttHeader>((), &bytes, |header| *header == WebVttHeader::default());
}

#[test]
fn a_text_of_unknown_length_is_read_once_its_end_comes() {
  let text = b"WEBVTT\n\nSTYLE\na {}\n";
  let singles: Vec<&[u8]> = text.chunks(1).collect();
  let whole = read::<WebVttHeader>((), text).0;
  for (framing, length) in [(Framing::Packet, None), (Framing::Stream, None)] {
    let (ending, _, work) = offered::<WebVttHeader>((), framing, length, &singles, &Limits::new());
    assert_eq!(ending, Some(whole.clone()));
    assert_eq!(work, u64::try_from(text.len()).unwrap(), "{framing:?}");
  }
  assert_eq!(
    unstated::<WebVttHeader>((), &[text], &Limits::new()).0,
    Some(whole.clone())
  );
  assert_eq!(
    deliver::<WebVttHeader>((), Framing::Stream, text, &singles, &Limits::new()),
    whole
  );
}
