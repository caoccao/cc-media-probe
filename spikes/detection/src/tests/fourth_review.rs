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

//! The inputs that the fourth review of the G3.5 proposal reported about the rules and the probe's endings, each with
//! the outcome that the revised rules give, and the evidence that a rule which the bytes read ruled out stays so; the
//! sources' reports are in `sources.rs`.

use std::rc::Rc;

use super::fixtures::{all, fixture, tag};
use super::support::{LIMIT, detect, entry};
use crate::{
  Cut, Ending, Evaluation, FAMILIES, Format, Hint, HintOrigin, Hints, INVENTORY, Input, Level, Outcome, Progress,
  Reason, RuleKey, ending, evaluate_entry, evaluate_family, judge_entry, judge_family,
};

fn truncated(needed: u64) -> Outcome {
  Outcome::InsufficientData {
    needed: Some(needed),
    reason: Some(Reason::TruncatedInput),
  }
}

fn certain(name: &str) -> Outcome {
  Outcome::Identified {
    entry: entry(name),
    level: Level::Certain,
  }
}

/// The evaluation of the entry `name` over `bytes`, which `cut` ended.
fn own(name: &str, bytes: &[u8], cut: Cut) -> Option<Evaluation> {
  evaluate_entry(entry(name), &Input::new(bytes, cut))
}

/// `characters` in UTF-16, least significant byte first, after its byte order mark.
fn utf16(characters: &[u8]) -> Vec<u8> {
  let mut bytes = vec![0xFF, 0xFE];
  bytes.extend(characters.iter().flat_map(|character| [*character, 0]));
  bytes
}

/// A sequence parameter set of H.264 behind a start code.
fn parameter_set() -> Vec<u8> {
  vec![0, 0, 0, 1, 0x67, 0x42, 0x00, 0x1E, 0x95, 0xA8, 0x28, 0x0F, 0x64]
}

#[test]
fn ends_a_network_abstraction_unit_where_a_delimiter_begins_inside_its_header() {
  // A prefix NAL unit, whose extension presumes three bytes more, then a start code that begins in that extension.
  let mut bytes = parameter_set();
  bytes.extend([0, 0, 1, 0x6E, 0x80, 0, 0, 1, 0x68, 0xCE, 0x3C, 0x80]);
  bytes.extend([0, 0, 1, 0x65, 0x88, 0x84, 0x00, 0x33, 0xFF]);
  assert_eq!(own("H.264", &bytes, Cut::InputEnd), Some(Evaluation::NoMatch));
  // No NAL unit holds 0x000002, or 0x000003 before a byte above 0x03, and zero bytes after a unit lead to a start code.
  for inside in [[0x00, 0x00, 0x02], [0x00, 0x03, 0x04], [0x00, 0x00, 0x05]] {
    let mut bytes = parameter_set();
    bytes.extend([0x00]);
    bytes.extend(inside);
    bytes.extend([0, 0, 0, 1, 0x68, 0xCE, 0x3C, 0x80, 0, 0, 0, 1, 0x65, 0x88]);
    assert_eq!(
      own("H.264", &bytes, Cut::InputEnd),
      Some(Evaluation::NoMatch),
      "{inside:?}"
    );
  }
  // Zero bytes after a unit, then a start code, end it.
  let mut trailing = parameter_set();
  trailing.extend([0, 0, 0, 0, 0, 1, 0x68, 0xCE, 0x3C, 0x80, 0, 0, 0, 1, 0x65, 0x88]);
  assert_eq!(
    own("H.264", &trailing, Cut::InputEnd),
    Some(Evaluation::Match(Level::High))
  );
}

#[test]
fn asks_for_the_start_code_before_a_unit_after_one_that_the_input_end_ended() {
  // A video parameter set of H.265 that the input's end ends: the sequence parameter set needs a start code and its
  // header, 11 bytes in all.
  let video = [0, 0, 0, 1, 0x40, 0x01];
  assert_eq!(own("H.265", &video, Cut::InputEnd), Some(Evaluation::Pending(11)));
  // An access unit delimiter of H.264 and its byte of payload: the parameter set's start code and header, 10.
  let delimiter = [0, 0, 0, 1, 0x09, 0xF0];
  assert_eq!(own("H.264", &delimiter, Cut::InputEnd), Some(Evaluation::Pending(10)));
  // A picture parameter set whose header the input's end cuts: its header, then a start code and the last unit's.
  let picture = [0, 0, 0, 1, 0x40, 0x01, 0x0C, 0, 0, 1, 0x44];
  assert_eq!(own("H.265", &picture, Cut::InputEnd), Some(Evaluation::Pending(17)));
}

#[test]
fn narrows_an_mpeg_audio_frame_once_the_second_header_byte_fixes_version_and_layer() {
  // MPEG-1 Layer III: the least frame is 32 kbit/s at 48 kHz, 96 bytes.
  let tagged = [tag(0), vec![0xFF, 0xFB]].concat();
  assert_eq!(
    own("MPEG audio", &tagged, Cut::InputEnd),
    Some(Evaluation::Pending(106))
  );
  assert_eq!(own("MPEG audio", &tagged, LIMIT), Some(Evaluation::Pending(206)));
  assert_eq!(own("MPEG audio", &[0xFF, 0xFB], LIMIT), Some(Evaluation::Pending(196)));
}

#[test]
fn takes_the_least_ac3_syncframe_where_its_size_is_not_read() {
  // E-AC-3's size declares 512 bytes, and an AC-3 syncframe is at least 128.
  let header = [0x0B, 0x77, 0x00, 0xFF];
  assert_eq!(own("E-AC-3", &header, Cut::InputEnd), Some(Evaluation::Pending(128)));
  assert_eq!(own("AC-3", &header, Cut::InputEnd), Some(Evaluation::Pending(128)));
  // A `frmsiz` of 0 rules E-AC-3's syntax out: an AC-3 syncframe of at least 128, then an E-AC-3 header.
  let small = [0x0B, 0x77, 0x00, 0x00];
  assert_eq!(own("E-AC-3", &small, Cut::InputEnd), Some(Evaluation::Pending(134)));
}

#[test]
fn keeps_the_bits_read_of_a_size_whose_middle_was_not_read() {
  // A 16-bit word stored least significant byte first leaves the middle of `FSIZE` unread: 109 is the least `FSIZE`
  // from 95 that its other bits allow, a frame of 110 bytes.
  let swapped = [0xFE, 0x7F, 0x01, 0x80, 0x3C, 0xFC, 0xD0];
  assert_eq!(own("DTS", &swapped, Cut::InputEnd), Some(Evaluation::Pending(110)));
  // Ten bits of `FSIZE` read as zeros allow no size from 95.
  let small = [0x7F, 0xFE, 0x80, 0x01, 0xFC, 0x3C, 0x00];
  assert_eq!(own("DTS", &small, Cut::InputEnd), Some(Evaluation::NoMatch));
  // The ten bits of a protected ADTS frame's `frame_length` read as zeros allow no frame of nine bytes.
  let protected = [0xFF, 0xF0, 0x50, 0x80, 0x00];
  assert_eq!(own("ADTS", &protected, Cut::InputEnd), Some(Evaluation::NoMatch));
  assert_eq!(
    own("ADTS", &[0xFF, 0xF1, 0x50, 0x80, 0x00], Cut::InputEnd),
    Some(Evaluation::Pending(7))
  );
}

#[test]
fn applies_the_substream_count_of_a_major_synchronization_before_its_unit_is_whole() {
  // The first unit declares 128 bytes and one substream: the next unit and the last's check need six bytes each.
  let bytes = fixture("TrueHD");
  assert_eq!(own("TrueHD", &bytes[..33], LIMIT), Some(Evaluation::Pending(140)));
}

#[test]
fn judges_a_cut_character_whatever_the_text_before_it_gives() {
  // A whole MicroDVD line, then a character that no high byte makes a brace.
  let ruled_out = [utf16(b"{1}{2}\n"), vec![b'!']].concat();
  assert_eq!(own("MicroDVD", &ruled_out, Cut::InputEnd), Some(Evaluation::NoMatch));
  let opened = [utf16(b"{1}{2}\n"), vec![b'{']].concat();
  assert_eq!(
    own("MicroDVD", &opened, Cut::InputEnd),
    Some(Evaluation::Match(Level::Low))
  );
  // The digit that a high byte of 0 makes lengthens the least completion: `{123456}{0}`, 24 bytes.
  let digit = [utf16(b"{12345"), vec![b'6']].concat();
  assert_eq!(own("MicroDVD", &digit, Cut::InputEnd), Some(Evaluation::Pending(24)));
}

#[test]
fn checks_the_prolog_of_a_usf_document_by_its_productions() {
  let valid: [&[u8]; 4] = [
    b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><USFSubtitles>",
    b"<?xml version='1.0' standalone='yes'?>\n<!-- c -->\n<!DOCTYPE USFSubtitles SYSTEM \"USFV100.dtd\">\n\
<?xml-stylesheet type=\"text/xsl\" href=\"USFV100.xsl\"?>\n<USFSubtitles version=\"1.0\">",
    b"<!DOCTYPE a PUBLIC \"-//X//DTD Y//EN\" 'a.dtd' [ <!ELEMENT a (b|c)*> %p; <!-- > --> <?t y?> \
<!ATTLIST a b CDATA \">\"> ]><USFSubtitles>",
    b"<!----><?t?><USFSubtitles/>",
  ];
  for bytes in valid {
    assert_eq!(detect(bytes), certain("USF"), "{}", String::from_utf8_lossy(bytes));
  }
  let invalid: [&[u8]; 11] = [
    b"<??><USFSubtitles>",
    b"<!DOCTYPE a?b><USFSubtitles>",
    b"<!-- a -- b --><USFSubtitles>",
    b" <?xml version=\"1.0\"?><USFSubtitles>",
    b"<?xml version=\"1.0\"?><?xml version=\"1.0\"?><USFSubtitles>",
    b"<?XML version=\"1.0\"?><USFSubtitles>",
    b"<?xml version=\"2.0\"?><USFSubtitles>",
    b"<?xml encoding=\"UTF-8\"?><USFSubtitles>",
    b"<!DOCTYPE a PUBLIC \"a<b\" \"c\"><USFSubtitles>",
    b"<!DOCTYPE a [ <!FOO > ]><USFSubtitles>",
    b"<!-- \x01 --><USFSubtitles>",
  ];
  for bytes in invalid {
    assert_eq!(detect(bytes), Outcome::Unknown, "{}", String::from_utf8_lossy(bytes));
  }
  // Cut short: a target of `xml` can go on, `<?xmla?>`, and an open literal needs its quote and the `>`.
  assert_eq!(detect(b"<?xml"), truncated(22));
  assert_eq!(detect(b"<!DOCTYPE a SYSTEM 'x"), truncated(37));
  assert_eq!(detect(b"<?xml version=\"1.0\" "), truncated(36));
}

#[test]
fn rules_out_a_second_document_type_declaration_while_it_is_begun() {
  assert_eq!(detect(b"<!DOCTYPE a><!D"), Outcome::Unknown);
  // A comment can still follow: `<!--`, `-->` and the root's start tag.
  assert_eq!(detect(b"<!DOCTYPE a><!-"), truncated(33));
}

#[test]
fn carries_the_hint_on_an_unknown_format() {
  let input = Input::new(b"garbage", Cut::InputEnd);
  let mp4 = Format::Entry(entry("MP4"));
  assert_eq!(
    ending(&input, &Hints::new(Some(mp4), None)),
    Ending::Unknown {
      hint: Some(Hint {
        format: mp4,
        origin: HintOrigin::FormatOption,
      }),
      rejected: Vec::new(),
    }
  );
  assert_eq!(
    ending(&input, &Hints::default()),
    Ending::Unknown {
      hint: None,
      rejected: Vec::new()
    }
  );
}

#[test]
fn keeps_a_rule_that_the_bytes_read_ruled_out_ruled_out() {
  // At every cut of every fixture, a rule that a limit's cut ruled out gives no match one byte later and where the
  // input ends there, so that a pass may leave it unjudged.
  let mut wrong = Vec::new();
  for fixture in all() {
    for length in 0..fixture.bytes.len() {
      let progress = Rc::new(Progress::default());
      let input = Input::new(&fixture.bytes[..length], LIMIT).resuming(Rc::clone(&progress));
      let judged = (0..INVENTORY.len())
        .filter_map(|index| judge_entry(index, &input))
        .chain((0..FAMILIES.len()).filter_map(|index| judge_family(index, &input)))
        .count();
      assert!(judged > 0);
      let later = [
        Input::new(&fixture.bytes[..=length], LIMIT),
        Input::new(&fixture.bytes[..length], Cut::InputEnd),
      ];
      for rule in progress.ruled_out() {
        for input in &later {
          let evaluation = match rule {
            RuleKey::Entry(index) => evaluate_entry(index, input),
            RuleKey::Family(index) => evaluate_family(index, input),
          };
          if evaluation != Some(Evaluation::NoMatch) {
            wrong.push(format!(
              "{} ({}) at {length}: {rule:?} {evaluation:?}",
              fixture.name, fixture.label
            ));
          }
        }
      }
    }
  }
  assert!(wrong.is_empty(), "{} revived: {wrong:#?}", wrong.len());
}
