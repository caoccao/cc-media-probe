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
//! The rules of the subtitle formats of text, which the third part of plan Phase 3, task 18, writes
//! (`docs/design/detection.md` sections 3, 5.3 and 6): the cases of the reviews of the G3.5 proposal that the spike
//! `spikes/detection/` holds for them, and the scans that keep their place between passes, as the maintainer chose
//! before the task's second part, so that the work of detection grows with the input as the spike's did not.

use super::scans::visits_over;
use super::support::{detected, identified, seekable};
use super::texts::{microdvd, primary, subrip};
use super::units::{needed_under_a_limit, own};
use crate::completeness::ReasonKind;
use crate::detect::evaluation::Evaluation;
use crate::detect::held::Held;
use crate::detect::inventory::INVENTORY;
use crate::detect::judgment::judge_entry;
use crate::detect::level::Level;
use crate::input::{Budget, NoOptionalMemory};
use crate::model::{Confidence, DetectionOutcome};
use crate::{Detection, Format, Limits};

/// SubRip's cues with two lines of text in each of the first two.
fn two_lines() -> Vec<u8> {
  subrip()
    .split(|byte| *byte == b'\n')
    .fold(Vec::new(), |mut bytes, line| {
      bytes.extend_from_slice(line);
      bytes.push(b'\n');
      if line.starts_with(b"Hello") || line.starts_with(b"World") {
        bytes.extend_from_slice(b"again\r\n");
      }
      bytes
    })
}

/// The evaluation of SubRip's rule over `held`.
fn subrip_over(held: &Held) -> Option<Evaluation> {
  let index = INVENTORY
    .iter()
    .position(|entry| entry.format == Format::SubRip)
    .unwrap();
  judge_entry(index, held).map(|judgment| judgment.evaluation)
}

/// `characters` in UTF-16, most significant byte first, after its byte order mark.
fn utf16_big_endian(characters: &[u8]) -> Vec<u8> {
  let mut bytes = vec![0xFE, 0xFF];
  bytes.extend(characters.iter().flat_map(|character| [0, *character]));
  bytes
}

/// What `detection` gives: its outcome, format, confidence and the length that decides.
pub(super) fn seen(detection: &Detection) -> String {
  let outcome = (detection.outcome(), detection.format(), detection.confidence());
  format!("{outcome:?} {:?}", detection.bytes_needed())
}

/// `characters` in UTF-16, least significant byte first, after its byte order mark.
pub(super) fn utf16(characters: &[u8]) -> Vec<u8> {
  let mut bytes = vec![0xFF, 0xFE];
  bytes.extend(characters.iter().flat_map(|character| [*character, 0]));
  bytes
}

/// Whether `detection` is too short by its input's end, asking for `needed` bytes.
fn truncated(detection: &Detection, needed: u64) -> bool {
  detection.outcome() == &DetectionOutcome::InsufficientData
    && detection.bytes_needed() == Some(needed)
    && detection
      .insufficient_reason()
      .is_some_and(|reason| *reason.kind() == ReasonKind::TruncatedInput)
}

/// Whether `bytes` are USF, certain.
fn usf(bytes: &[u8]) -> bool {
  identified(&detected(bytes)) == Some((Format::Usf, Confidence::CERTAIN))
}

/// Whether `bytes` match nothing.
fn unknown(bytes: &[u8]) -> bool {
  detected(bytes).outcome() == &DetectionOutcome::Unknown
}

#[test]
fn reads_xml_declarations_and_empty_root_elements() {
  let subset = b"<?xml version=\"1.0\"?>\n<!DOCTYPE USFSubtitles [\n<!ELEMENT USFSubtitles (#PCDATA)>\n\
<!-- a > -->\n]>\n<USFSubtitles>\n";
  assert!(usf(subset));
  assert!(usf(b"<USFSubtitles/>"));
  assert!(truncated(&detected(b"<USFSubtitles"), 14));
  // the root's name ends as XML ends it
  assert!(truncated(&detected(b"<USFSubtitles/"), 15));
  assert!(unknown(b"<USFSubtitles/no>"));
  assert!(unknown(b"\x0C<USFSubtitles>"));
  assert!(usf(b" \t\r\n<USFSubtitles\n"));
}

#[test]
fn requires_text_in_a_subrip_cue_and_a_vobsub_version_ended() {
  let empty =
    b"1\n00:00:01,000 --> 00:00:02,000\n\n2\n00:00:03,000 --> 00:00:04,000\n\n3\n00:00:05,000 --> 00:00:06,000\n\n";
  assert!(unknown(empty));
  assert!(unknown(b"# VobSub index file, v70\n"));
}

#[test]
fn waits_on_a_partial_byte_order_mark_and_judges_a_half_read_code_unit() {
  // the byte order mark and `WEBVTT` at the input's end decide
  assert_eq!(own(&Format::WebVtt, &[0xEF, 0xBB], true), Some(Evaluation::Pending(9)));
  assert_eq!(
    identified(&detected(b"\xEF\xBB\xBFWEBVTT\n")),
    Some((Format::WebVtt, Confidence::CERTAIN))
  );
  // the byte order mark of UTF-16 is also an MPEG audio sync, whose run waits; SubStation Alpha's own rule decides
  let script = |tail: &[u8]| [utf16(b"[Script Info]"), tail.to_vec()].concat();
  assert_eq!(
    own(&Format::SubStationAlpha, &script(b"X"), true),
    Some(Evaluation::NoMatch)
  );
  assert_eq!(
    own(&Format::SubStationAlpha, &script(b"\n"), true),
    Some(Evaluation::Pending(30))
  );
  assert_eq!(
    identified(&detected(&script(b"\n\0"))),
    Some((Format::SubStationAlpha, Confidence::CERTAIN))
  );
}

#[test]
fn asks_for_the_least_completion_of_a_subtitle_line() {
  assert_eq!(
    own(&Format::MicroDvd, b"{1234567890", true),
    Some(Evaluation::Pending(15))
  );
  assert_eq!(
    own(&Format::MicroDvd, b"{1234567890}{0}", true),
    Some(Evaluation::Match(Level::Low))
  );
  // a counter of 40 digits still needs a separator, the time line, a line feed and a character of text
  let counter = vec![b'1'; 40];
  assert_eq!(own(&Format::SubRip, &counter, true), Some(Evaluation::Pending(70)));
  // under a limit, the run decides whole: the cue with its text's line feed and the blank line, 72 characters, the
  // least cue of 33, and the third cue's counter, time line and the line feed after its end time
  assert_eq!(own(&Format::SubRip, &counter, false), Some(Evaluation::Pending(135)));
}

#[test]
fn judges_the_low_byte_of_a_cut_character_in_a_template() {
  let microdvd = |low: u8| [utf16(b"{12345"), vec![low]].concat();
  assert_eq!(own(&Format::MicroDvd, &microdvd(b'!'), true), Some(Evaluation::NoMatch));
  assert!(matches!(
    own(&Format::MicroDvd, &microdvd(b'}'), true),
    Some(Evaluation::Pending(_))
  ));
  // a time line that starts with `a`, or `<` before `x`, rules SubRip and USF out whatever the high byte
  let time_line = [utf16(b"1\n"), vec![b'a']].concat();
  assert_eq!(own(&Format::SubRip, &time_line, true), Some(Evaluation::NoMatch));
  let root = |low: u8| [utf16(b"<"), vec![low]].concat();
  assert_eq!(own(&Format::Usf, &root(b'x'), true), Some(Evaluation::NoMatch));
  assert_eq!(own(&Format::Usf, &root(b'U'), true), Some(Evaluation::Pending(30)));
}

#[test]
fn lets_the_input_end_right_after_a_signature_that_a_cut_character_ends() {
  let script = utf16(b"[Script Info]");
  assert_eq!(
    own(&Format::SubStationAlpha, &script[..27], true),
    Some(Evaluation::Pending(28))
  );
  assert_eq!(
    own(&Format::SubStationAlpha, &script[..28], true),
    Some(Evaluation::Match(Level::Certain))
  );
  // under a limit, the character after the magic still decides
  assert_eq!(
    own(&Format::SubStationAlpha, &script[..27], false),
    Some(Evaluation::Pending(30))
  );
}

#[test]
fn judges_a_cut_character_whatever_the_text_before_it_gives() {
  // a whole MicroDVD line, then a character that no high byte makes a brace
  let ruled_out = [utf16(b"{1}{2}\n"), vec![b'!']].concat();
  assert_eq!(own(&Format::MicroDvd, &ruled_out, true), Some(Evaluation::NoMatch));
  let opened = [utf16(b"{1}{2}\n"), vec![b'{']].concat();
  assert_eq!(
    own(&Format::MicroDvd, &opened, true),
    Some(Evaluation::Match(Level::Low))
  );
  // the digit that a high byte of 0 makes lengthens the least completion: `{123456}{0}`, 24 bytes
  let digit = [utf16(b"{12345"), vec![b'6']].concat();
  assert_eq!(own(&Format::MicroDvd, &digit, true), Some(Evaluation::Pending(24)));
}

#[test]
fn requires_white_space_and_a_name_in_one_document_type_declaration() {
  for bytes in [
    b"<!DOCTYPE><USFSubtitles>".as_slice(),
    b"<!DOCTYPEa><USFSubtitles>",
    b"<!DOCTYPE a><!DOCTYPE b><USFSubtitles>",
    b"<!DOCTYPE a><!D",
  ] {
    assert!(unknown(bytes), "{}", String::from_utf8_lossy(bytes));
  }
  assert!(usf(b"<!DOCTYPE a><USFSubtitles>"));
  // a comment long enough that the walk resumes after the first declaration, which it keeps that it passed
  let comment = [b"<!--".to_vec(), vec![b'a'; 1_000], b"-->".to_vec()].concat();
  let twice = [
    b"<!DOCTYPE a>".to_vec(),
    comment,
    b"<!DOCTYPE b><USFSubtitles>".to_vec(),
  ]
  .concat();
  assert!(unknown(&twice));
  // a declaration cut after its keyword needs white space, a name and `>`, then the root's start tag; after one, a
  // comment can still follow: `<!--`, `-->` and the root's start tag
  assert!(truncated(&detected(b"<!DOCTYPE"), 26));
  assert!(truncated(&detected(b"<!DOCTYPE "), 26));
  assert!(truncated(&detected(b"<!DOCTYPE a><!-"), 33));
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
    assert!(usf(bytes), "{}", String::from_utf8_lossy(bytes));
  }
  // a name of characters outside ASCII, which the spike kept as their bytes in UTF-8 and so refused
  for bytes in [
    "<!DOCTYPE \u{e9}t\u{e9}><USFSubtitles>".as_bytes(),
    "<?\u{e9}t\u{e9}?><USFSubtitles>".as_bytes(),
  ] {
    assert!(usf(bytes), "{}", String::from_utf8_lossy(bytes));
  }
  let invalid: [&[u8]; 14] = [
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
    b"<!DOCTYPE a [ <!ELEMENT a \x01> ]><USFSubtitles>",
    b"<!DOCTYPE a [ <!ENTITY a \"b\x01\"> ]><USFSubtitles>",
    b"<?xml version=\"1.0\" standalone=\"maybe\"?><USFSubtitles>",
  ];
  for bytes in invalid {
    assert!(unknown(bytes), "{}", String::from_utf8_lossy(bytes));
  }
  // cut short: a target of `xml` can go on, `<?xmla?>`, and an open literal needs its quote and the `>`
  assert!(truncated(&detected(b"<?xml"), 22));
  assert!(truncated(&detected(b"<!DOCTYPE a SYSTEM 'x"), 37));
  assert!(truncated(&detected(b"<?xml version=\"1.0\" "), 36));
  // the standalone declaration's word cut short: `no`, its quote, `?>` and the root's start tag
  assert!(truncated(&detected(b"<?xml version=\"1.0\" standalone=\"n"), 51));
}

/// Checks that the work of detection over each input that `input` builds of 2,000, 4,000 and 8,000 repetitions grows
/// with them, rather than with their square, a few characters examined for each byte, and that `last` holds of the
/// longest.
pub(super) fn grows_linearly(label: &str, input: impl Fn(usize) -> Vec<u8>, last: impl Fn(&Detection) -> bool) {
  let counts = [2_000_usize, 4_000, 8_000];
  let visits = counts.map(|count| visits_over(&input(count)));
  for (visited, count) in visits.iter().zip(counts) {
    let bound = u64::try_from(input(count).len()).unwrap().saturating_mul(16);
    assert!(*visited < bound, "{label}, {count}: {visits:?}");
  }
  assert!(visits[2] < visits[0].saturating_mul(5), "{label}: {visits:?}");
  assert!(last(&detected(&input(counts[2]))), "{label}");
}

#[test]
fn keeps_the_place_of_each_scan_of_text_between_passes() {
  let usf_after = |bytes: Vec<u8>| [bytes, b"<USFSubtitles>".to_vec()].concat();
  let is_usf = |detection: &Detection| identified(detection) == Some((Format::Usf, Confidence::CERTAIN));
  let low =
    |format: Format| move |detection: &Detection| identified(detection) == Some((format.clone(), Confidence::LOW));
  let cue = b"1\n00:00:01,000 --> 00:00:02,000\n".to_vec();
  // a long line of a cue's text, many lines of it, and many blank lines before a cue
  let line = |count: usize| [cue.clone(), vec![b'a'; count]].concat();
  grows_linearly("a long line of text", line, low(Format::SubRip));
  let lines = |count: usize| [cue.clone(), b"a\n".repeat(count)].concat();
  grows_linearly("many lines of text", lines, low(Format::SubRip));
  let blank = |count: usize| [vec![b'\n'; count], subrip()].concat();
  let high = |detection: &Detection| identified(detection) == Some((Format::SubRip, Confidence::HIGH));
  grows_linearly("blank lines before a cue", blank, high);
  // a long counter, and a long MicroDVD line
  let counter = |count: usize| vec![b'1'; count];
  let waits = |detection: &Detection| detection.outcome() == &DetectionOutcome::InsufficientData;
  grows_linearly("a long counter", counter, waits);
  let microdvd = |count: usize| [b"{1}{2}".to_vec(), vec![b'a'; count]].concat();
  grows_linearly("a long MicroDVD line", microdvd, low(Format::MicroDvd));
  // a long comment, many comments, a long comment after many, white space, an internal subset of many declarations
  // and a long literal in one
  let comment = |count: usize| usf_after([b"<!--".to_vec(), vec![b'a'; count], b"-->".to_vec()].concat());
  grows_linearly("a long comment", comment, is_usf);
  let comments = |count: usize| usf_after(b"<!---->".repeat(count));
  grows_linearly("many comments", comments, is_usf);
  // a long comment after 100 comments each of a character and a line feed, whose places fill every slot
  let after_many = |count: usize| {
    let long = [b"<!--".to_vec(), vec![b'a'; count], b"-->".to_vec()].concat();
    usf_after([b"<!--a-->\n".repeat(100), long].concat())
  };
  grows_linearly("a long comment after many", after_many, is_usf);
  let white = |count: usize| usf_after([b"<!DOCTYPE".to_vec(), vec![b' '; count], b"a>".to_vec()].concat());
  grows_linearly("white space in a document type declaration", white, is_usf);
  let subset = |count: usize| {
    let declarations = b"<!ENTITY a \"b\">".repeat(count);
    usf_after([b"<!DOCTYPE a [".to_vec(), declarations, b"]>".to_vec()].concat())
  };
  grows_linearly("an internal subset of many declarations", subset, is_usf);
  let literal = |count: usize| {
    let declaration = [b"<!ENTITY a \"".to_vec(), vec![b'b'; count], b"\">".to_vec()].concat();
    usf_after([b"<!DOCTYPE a [".to_vec(), declaration, b"]>".to_vec()].concat())
  };
  grows_linearly("a long literal in a declaration", literal, is_usf);
  let content = |count: usize| {
    let declaration = [b"<!ELEMENT a (".to_vec(), vec![b'b'; count], b")>".to_vec()].concat();
    usf_after([b"<!DOCTYPE a [".to_vec(), declaration, b"]>".to_vec()].concat())
  };
  grows_linearly("a long content model in a declaration", content, is_usf);
  let instruction = |count: usize| usf_after([b"<?t ".to_vec(), vec![b'a'; count], b"?>".to_vec()].concat());
  grows_linearly("a long processing instruction", instruction, is_usf);
}

#[test]
fn ends_a_subrip_end_time_at_a_line_terminator_a_space_or_a_tab() {
  let cues = |after: &str| -> Vec<u8> {
    let cue = |number: usize| format!("{number}\r\n00:00:00,000 --> 00:00:01,000{after}\r\nHello\r\n\r\n");
    (1..=3).map(cue).collect::<String>().into_bytes()
  };
  // trailing white space, and the coordinates that some files write after a space
  for after in ["", " ", "\t", "  X1:100 X2:600 Y1:050 Y2:100"] {
    let subrip = Some((Format::SubRip, Confidence::HIGH));
    assert_eq!(identified(&detected(&cues(after))), subrip, "{after:?}");
  }
  // the review's fourth digit, and text, a comma or a colon after the end time
  for after in ["0", "abc", ",", ":"] {
    assert!(unknown(&cues(after)), "{after:?}");
  }
  // the third cue counts once the character after its end time is read: a limit right after it waits for it
  let whole = cues("");
  let end = whole.windows(6).rposition(|window| window == b"01,000").unwrap() + 6;
  assert_eq!(
    needed_under_a_limit(&whole[..end]),
    Some(u64::try_from(end).unwrap() + 1)
  );
  assert_eq!(needed_under_a_limit(&whole[..=end]), None);
}

#[test]
fn waits_for_the_rest_of_a_character_that_the_input_end_cuts_where_the_characters_before_it_wait() {
  // MicroDVD's first line whole, then a character cut in two: its high byte of 0, read alone, makes it any up to
  // U+00FF, each of ASCII a completion and those outside it one more, where the spike read nothing of it and asked for
  // 16 bytes of an input of 17; its low byte, read alone, makes it that character or one outside ASCII
  let big = utf16_big_endian(&microdvd());
  let little = utf16(&microdvd());
  for (bytes, label) in [
    (&big, "most significant byte first"),
    (&little, "least significant byte first"),
  ] {
    assert!(truncated(&detected(&bytes[..17]), 18), "{label}");
    assert_eq!(
      identified(&detected(&bytes[..16])),
      Some((Format::MicroDvd, Confidence::LOW)),
      "{label}"
    );
  }
  // the characters before the cut one keep what they decide: one whole cue, since the second's text the cut character
  // goes on, where the input that ends before it holds two
  let cues = utf16_big_endian(&subrip());
  assert_eq!(
    identified(&detected(&cues[..159])),
    Some((Format::SubRip, Confidence::LOW))
  );
  assert_eq!(
    identified(&detected(&cues[..158])),
    Some((Format::SubRip, Confidence::MEDIUM))
  );
  // a character outside ASCII cut in two, by its high byte other than 0 or its low byte, goes on the line
  for cut in [
    [utf16_big_endian(b"{1}{2}x"), vec![0x30]].concat(),
    [utf16(b"{1}{2}x"), vec![0xE9]].concat(),
  ] {
    assert!(truncated(&detected(&cut), 18), "{cut:?}");
  }
  // a first line's magic whole, then the character after it cut in two
  let script = utf16_big_endian(b"[Script Info]\n");
  assert!(truncated(&detected(&script[..29]), 30));
  assert_eq!(
    identified(&detected(&script[..28])),
    Some((Format::SubStationAlpha, Confidence::CERTAIN))
  );
}

#[test]
fn gives_the_same_detection_from_passes_in_memory_and_from_a_seekable_reader_in_every_encoding() {
  // bytes in memory read in the passes that the rules ask for, and a seekable reader, whose block of the cache holds
  // each of these inputs whole from the first pass: each fixture, and SubRip's cues of two lines of text, whose first
  // line's carriage return the bytes held can end before its line feed, which would end the cue there if it were taken
  // for the whole terminator
  let two_lines = two_lines();
  assert_eq!(
    identified(&detected(&two_lines)),
    Some((Format::SubRip, Confidence::HIGH))
  );
  let texts = primary().into_iter().map(|fixture| (fixture.format, fixture.bytes));
  for (format, text) in texts.chain([(Format::SubRip, two_lines)]) {
    let encodings = [
      text.clone(),
      [vec![0xEF, 0xBB, 0xBF], text.clone()].concat(),
      utf16(&text),
      utf16_big_endian(&text),
    ];
    for bytes in encodings {
      for length in 0..=bytes.len() {
        let cut = &bytes[..length];
        assert_eq!(
          seen(&seekable(cut)),
          seen(&detected(cut)),
          "{format} at {length}: {cut:?}"
        );
      }
    }
  }
}

#[test]
fn keeps_the_place_of_a_cue_s_lines_only_past_a_settled_terminator() {
  // the bytes held end after the first line's carriage return in one judgment and go on after its line feed in the
  // next: a place kept after the carriage return would start the next line at the line feed, a blank line that ends
  // the cue there, and its second line would be the next cue's counter
  let bytes = two_lines();
  let cut = bytes
    .windows(6)
    .position(|window| window == b"Hello\r")
    .unwrap()
    .saturating_add(6);
  let mut held = Held::holding(&bytes[..cut], None, None);
  assert!(matches!(subrip_over(&held), Some(Evaluation::Pending(_))));
  held.hold(cut, &bytes[cut..]);
  let joined = held.join_at(&mut Budget::new(&Limits::new()), &mut NoOptionalMemory, cut);
  assert_eq!(joined, Some(true));
  let whole = Held::holding(&bytes, None, None);
  assert_eq!(subrip_over(&held), subrip_over(&whole));
  assert_eq!(subrip_over(&whole), Some(Evaluation::Match(Level::High)));
}
