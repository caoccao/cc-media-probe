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

//! The reader of a 3GPP timed text sample description on the fixture and on each form and fault of its boxes, and its
//! details.

use super::ThreeGppTimedTextHeader;
use crate::Limits;
use crate::codecs::reading::{
  MapHeader, Mapped, Parser, alike_under_limits, deliver, fixture, gives_nothing_under_less_work, read, verify,
};
use crate::codecs::{Assembled, Assembler, Framing, SubtitleHeader};
use crate::completeness::{Reason, ReasonKind};
use crate::details::{CodecDetails, ThreeGppTimedTextDetails, ThreeGppTimedTextFont};
use crate::input::{Budget, NoOptionalMemory};

/// The bytes of the fields before the boxes.
const FIELDS: usize = 30;

/// The fixture's fields, whose default font is 1.
fn fields() -> Vec<u8> {
  fixture("three-gpp-timed-text/sample-description")[..FIELDS].to_vec()
}

/// A box of `kind` whose data are `data`.
fn boxed(kind: [u8; 4], data: &[u8]) -> Vec<u8> {
  let size = u32::try_from(data.len().checked_add(8).unwrap()).unwrap().to_be_bytes();
  [&size[..], &kind, data].concat()
}

/// The data of a font table of `fonts`, whose stated count is `count`.
fn table(count: u8, fonts: &[(u8, &[u8])]) -> Vec<u8> {
  let mut data = vec![0, count];
  for (identifier, name) in fonts {
    data.extend([0, *identifier, u8::try_from(name.len()).unwrap()]);
    data.extend(*name);
  }
  data
}

fn details(mapped: Mapped) -> ThreeGppTimedTextDetails {
  match mapped.details {
    CodecDetails::ThreeGppTimedText(details) => details,
    other => panic!("{other:?}"),
  }
}

/// How a description of the fixture's fields and `boxes` ends, the codes of its warnings and its details.
fn described(boxes: &[u8]) -> (bool, Vec<&'static str>, ThreeGppTimedTextDetails) {
  let (ending, mapped) = read::<ThreeGppTimedTextHeader>((), &[&fields()[..], boxes].concat());
  let codes = mapped.findings.iter().map(|finding| finding.description().1).collect();
  (matches!(ending, Assembled::Parsed(_)), codes, details(mapped))
}

fn names(details: &ThreeGppTimedTextDetails) -> Vec<Option<&str>> {
  details.fonts().iter().map(ThreeGppTimedTextFont::name).collect()
}

#[test]
fn reads_a_description_with_its_fonts() {
  let mapped = verify::<ThreeGppTimedTextHeader>((), "three-gpp-timed-text/sample-description");
  assert_eq!(mapped.subtitle, SubtitleHeader::default());
  let details = details(mapped);
  assert_eq!(details.display_flags(), Some(0x40000));
  assert_eq!(
    (details.horizontal_justification(), details.vertical_justification()),
    (Some(1), Some(-1))
  );
  assert_eq!(
    (details.background_color(), details.text_color()),
    (Some([0, 0, 0, 0x80]), Some([0xff; 4]))
  );
  let text_box = [
    details.text_box_top(),
    details.text_box_left(),
    details.text_box_bottom(),
    details.text_box_right(),
  ];
  assert_eq!(text_box, [Some(0), Some(0), Some(50), Some(100)]);
  assert_eq!((details.start_character(), details.end_character()), (Some(0), Some(0)));
  assert_eq!(
    (
      details.font_identifier(),
      details.face_style_flags(),
      details.font_size()
    ),
    (Some(1), Some(4), Some(18))
  );
  let identifiers: Vec<_> = details.fonts().iter().map(ThreeGppTimedTextFont::identifier).collect();
  assert_eq!(identifiers, [Some(1), Some(2)]);
  assert_eq!(names(&details), [Some("Serif"), Some("Mono")]);
}

#[test]
fn a_name_that_does_not_decode_keeps_its_bytes() {
  let fonts: [(u8, &[u8]); 5] = [
    (1, b"\xff\xfeA\0"),
    (2, b""),
    (3, b"\xfe\xff"),
    (4, b"bad \xc3"),
    (5, b"\xfe\xff\xd8\x00"),
  ];
  let (parsed, codes, details) = described(&boxed(*b"ftab", &table(5, &fonts)));
  assert_eq!((parsed, codes), (true, vec![]));
  assert_eq!(names(&details), [Some("A"), None, None, None, None]);
  let undecoded: Vec<_> = details
    .fonts()
    .iter()
    .map(ThreeGppTimedTextFont::undecoded_name)
    .collect();
  assert_eq!(
    undecoded,
    [None, None, None, Some(&b"bad \xc3"[..]), Some(b"\xfe\xff\xd8\x00")]
  );
}

#[test]
fn reads_each_form_of_a_box() {
  let data = table(1, &[(1, b"Sans-serif")]);
  let large = [
    &[0, 0, 0, 1][..],
    b"ftab",
    &u64::try_from(data.len().checked_add(16).unwrap())
      .unwrap()
      .to_be_bytes(),
    &data,
  ]
  .concat();
  let last = [&[0; 4][..], b"ftab", &data].concat();
  let after_another = [boxed(*b"free", &[7; 5]), boxed(*b"ftab", &data)].concat();
  // The first table counts, whatever a second holds.
  let twice = [boxed(*b"ftab", &data), boxed(*b"ftab", &[0, 9])].concat();
  for boxes in [boxed(*b"ftab", &data), large, last, after_another, twice] {
    let (parsed, codes, details) = described(&boxes);
    assert_eq!((parsed, codes), (true, vec![]), "{boxes:?}");
    assert_eq!(names(&details), [Some("Sans-serif")]);
  }
}

#[test]
fn each_fault_of_a_box_is_malformed_and_keeps_the_fonts_before_it() {
  let one = table(1, &[(1, b"Serif")]);
  let two = table(2, &[(1, b"Serif"), (2, b"Mono")]);
  let mut cut = boxed(*b"ftab", &two);
  cut.pop();
  for (boxes, fonts) in [
    // A box header that the entry cuts, one smaller than itself, one past the entry and a large one past it.
    (vec![0; 7], 0),
    ([&[0, 0, 0, 7][..], b"free"].concat(), 0),
    ([&[0, 0, 0, 9][..], b"free"].concat(), 0),
    ([&[0, 0, 0, 1][..], b"free", &[0xff; 8]].concat(), 0),
    (cut, 0),
    // A table without its count, one whose fonts pass its end, and one that holds more than they.
    (boxed(*b"ftab", &[0]), 0),
    ([boxed(*b"ftab", &two[..14]), vec![0; 20]].concat(), 1),
    (boxed(*b"ftab", &[&one[..], &[0]].concat()), 1),
  ] {
    let (ending, mapped) = read::<ThreeGppTimedTextHeader>((), &[&fields()[..], &boxes].concat());
    assert_eq!(ending, Assembled::Malformed, "{boxes:?}");
    assert_eq!(details(mapped).fonts().len(), fonts, "{boxes:?}");
  }
}

/// How the first `held` bytes of an entry of `length` end, which a cut input leaves of it.
fn cut(bytes: &[u8], held: usize, length: usize) -> (Assembled<ThreeGppTimedTextHeader, ()>, ThreeGppTimedTextHeader) {
  let mut budget = Budget::new(&Limits::new());
  let mut assembler = Assembler::<Parser<ThreeGppTimedTextHeader>>::new((Framing::Packet, ()));
  assert!(assembler.start_packet(&mut budget, Some(length)));
  assembler.offer(&mut budget, &mut NoOptionalMemory, &bytes[..held], false);
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  (assembler.ending().unwrap().clone(), assembler.into_established())
}

#[test]
fn a_cut_hides_no_fault_that_the_bytes_before_it_show() {
  let past_the_entry = [&fields()[..], &[0, 0, 1, 0], b"free"].concat();
  let name_past_the_table = [&fields()[..], &boxed(*b"ftab", &[0, 1, 0, 1, 9, b'S'])].concat();
  let too_many_fonts = [&fields()[..], &boxed(*b"ftab", &[0, 9, 0, 1, 0, 0])].concat();
  for (bytes, held) in [(past_the_entry, 38), (name_past_the_table, 43), (too_many_fonts, 40)] {
    let length = bytes.len().checked_add(20).unwrap();
    for held in FIELDS..=bytes.len() {
      let (ending, _) = cut(&bytes, held, length);
      assert!(!matches!(ending, Assembled::Parsed(_)), "{held} {ending:?}");
    }
    assert_eq!(cut(&bytes, held, length).0, Assembled::Malformed, "{bytes:?}");
    assert_ne!(
      cut(&bytes, held.checked_sub(1).unwrap(), length).0,
      Assembled::Malformed
    );
  }
}

#[test]
fn a_description_cut_within_its_boxes_keeps_its_fields_alone() {
  let bytes = fixture("three-gpp-timed-text/sample-description");
  for held in 0..bytes.len() {
    let (ending, header) = cut(&bytes, held, bytes.len());
    assert!(
      matches!(ending, Assembled::Ended { fields, .. } if fields == (held >= 4)),
      "{held} {ending:?}"
    );
    assert_eq!(header.values.text_color.is_some(), held >= FIELDS, "{held}");
    let mapped = header
      .mapped(&ending, &bytes[..held], &mut Budget::new(&Limits::new()), 0)
      .unwrap();
    assert_eq!(details(mapped).fonts(), [], "{held}");
  }
}

#[test]
fn a_long_description_is_read_under_the_limit_that_holds_it_however_it_comes() {
  let table = boxed(*b"ftab", &table(1, &[(1, b"Serif")]));
  let bytes = [&fields()[..], &boxed(*b"free", &[0; 900]), &table].concat();
  for held in [bytes.len(), bytes.len().checked_add(1).unwrap()] {
    for (ending, header) in alike_under_limits::<ThreeGppTimedTextHeader>((), &bytes, held).concat() {
      assert_eq!(ending, Assembled::Parsed(header));
    }
  }
}

#[test]
fn a_description_that_the_work_units_cut_keeps_no_font() {
  let bytes = fixture("three-gpp-timed-text/sample-description");
  gives_nothing_under_less_work::<ThreeGppTimedTextHeader>((), &bytes, |header| {
    let mut fields = ThreeGppTimedTextHeader::default();
    fields.values = header.values;
    *header == fields
  });
}

#[test]
fn a_description_can_end_with_its_fields() {
  for framing in [Framing::Packet, Framing::Stream] {
    let bytes = fields();
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    for pieces in [&[&bytes[..]][..], &singles] {
      let ending = deliver::<ThreeGppTimedTextHeader>((), framing, &bytes, pieces, &Limits::new());
      assert!(matches!(ending, Assembled::Parsed(_)), "{framing:?} {ending:?}");
    }
  }
}

#[test]
fn a_cut_description_keeps_the_fields_before_the_cut() {
  let whole = fields();
  let (ending, mapped) = read::<ThreeGppTimedTextHeader>((), &whole[..25]);
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }));
  let details = details(mapped);
  assert_eq!((details.face_style_flags(), details.font_size()), (Some(4), None));
}

#[test]
fn warns_of_values_that_the_specification_does_not_allow() {
  let fonts = boxed(*b"ftab", &table(1, &[(1, b"Serif")]));
  let codes = |change: &dyn Fn(&mut Vec<u8>), boxes: &[u8]| {
    let mut bytes = fields();
    change(&mut bytes);
    bytes.extend(boxes);
    let mapped = read::<ThreeGppTimedTextHeader>((), &bytes).1;
    let codes: Vec<_> = mapped.findings.iter().map(|finding| finding.description().1).collect();
    codes
  };
  assert_eq!(
    codes(&|bytes| bytes[4] = 2, &fonts),
    ["three_gpp_timed_text.justification"]
  );
  assert_eq!(
    codes(&|bytes| bytes[5] = 0x80, &fonts),
    ["three_gpp_timed_text.justification"]
  );
  assert_eq!(
    codes(&|bytes| bytes[21] = 1, &fonts),
    ["three_gpp_timed_text.style_range"]
  );
  assert_eq!(
    codes(&|bytes| bytes[23] = 9, &fonts),
    ["three_gpp_timed_text.default_font"]
  );
  assert_eq!(codes(&|_| {}, &[]), ["three_gpp_timed_text.font_table"]);
}
