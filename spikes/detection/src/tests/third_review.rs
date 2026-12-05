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

//! The inputs that the third review of the G3.5 proposal reported about the rules and the probe's endings, each with
//! the outcome that the revised rules give; the sources' reports are in `sources.rs`.

use super::fixtures::{ac3, boxed, mpeg_audio, substream, tag, transport};
use super::support::{LIMIT, LIMIT_EXHAUSTED, detect, entry};
use crate::{
  Beside, Cut, Ending, Evaluation, Family, Format, Hints, Input, Level, Outcome, Unchecked, Waiter, classify, ending,
  evaluate_entry,
};

fn truncated(needed: u64) -> Outcome {
  Outcome::InsufficientData {
    needed: Some(needed),
    reason: Some(crate::Reason::TruncatedInput),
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

#[test]
fn narrows_later_mpeg_audio_frames_once_the_first_header_fixes_them() {
  // Three bytes of a header fix a first frame of 417 bytes and a later one of at least 104, so a limit asks for the
  // tag, both frames and the third header.
  let bytes = [tag(0), vec![0xFF, 0xFB, 0x90]].concat();
  assert_eq!(
    classify(&Input::new(&bytes, LIMIT), &Hints::default()),
    Outcome::InsufficientData {
      needed: Some(535),
      reason: Some(LIMIT_EXHAUSTED)
    }
  );
}

#[test]
fn counts_the_stored_bytes_of_a_little_endian_substream_header() {
  let swapped: Vec<u8> = [substream(), substream(), substream()]
    .concat()
    .chunks(2)
    .flat_map(|pair| [pair[1], pair[0]])
    .collect();
  // The ninth byte of the third header's bitstream, which holds the last bits of `nuExtSSFsize`, is stored tenth.
  assert_eq!(own("DTS", &swapped[..209], LIMIT), Some(Evaluation::Pending(210)));
  assert_eq!(own("DTS", &swapped[..210], LIMIT), Some(Evaluation::Match(Level::High)));
}

#[test]
fn asks_for_the_least_completion_of_a_subtitle_line() {
  assert_eq!(
    own("MicroDVD", b"{1234567890", Cut::InputEnd),
    Some(Evaluation::Pending(15))
  );
  assert_eq!(
    own("MicroDVD", b"{1234567890}{0}", Cut::InputEnd),
    Some(Evaluation::Match(Level::Low))
  );
  // A counter of 40 digits still needs a separator, the time line, a line feed and a character of text.
  let counter = vec![b'1'; 40];
  assert_eq!(own("SubRip", &counter, Cut::InputEnd), Some(Evaluation::Pending(70)));
  // Under a limit, the run decides whole: the cue with its text's line feed and the blank line, 72 characters, the
  // least cue of 33, and the third cue's counter and time line.
  assert_eq!(own("SubRip", &counter, LIMIT), Some(Evaluation::Pending(134)));
}

#[test]
fn judges_the_low_byte_of_a_cut_character_in_a_template() {
  let microdvd = |low: u8| [utf16(b"{12345"), vec![low]].concat();
  assert_eq!(
    own("MicroDVD", &microdvd(b'!'), Cut::InputEnd),
    Some(Evaluation::NoMatch)
  );
  assert!(matches!(
    own("MicroDVD", &microdvd(b'}'), Cut::InputEnd),
    Some(Evaluation::Pending(_))
  ));
  // A time line that starts with `a`, or `<` before `x`, rules SubRip and USF out whatever the high byte.
  assert_eq!(
    own("SubRip", &[utf16(b"1\n"), vec![b'a']].concat(), Cut::InputEnd),
    Some(Evaluation::NoMatch)
  );
  assert_eq!(
    own("USF", &[utf16(b"<"), vec![b'x']].concat(), Cut::InputEnd),
    Some(Evaluation::NoMatch)
  );
  assert_eq!(
    own("USF", &[utf16(b"<"), vec![b'U']].concat(), Cut::InputEnd),
    Some(Evaluation::Pending(30))
  );
}

#[test]
fn lets_the_input_end_right_after_a_signature_that_a_cut_character_ends() {
  let script = utf16(b"[Script Info]");
  assert_eq!(
    own("SSA/ASS", &script[..27], Cut::InputEnd),
    Some(Evaluation::Pending(28))
  );
  assert_eq!(
    own("SSA/ASS", &script[..28], Cut::InputEnd),
    Some(Evaluation::Match(Level::Certain))
  );
  // Under a limit, the character after the magic still decides.
  assert_eq!(own("SSA/ASS", &script[..27], LIMIT), Some(Evaluation::Pending(30)));
}

#[test]
fn rules_out_an_ebml_header_whose_cut_child_cannot_be_its_document_type() {
  assert_eq!(detect(&[0x1A, 0x45, 0xDF, 0xA3, 0x87, 0x41]), Outcome::Unknown);
  // A child that starts with `42` can still be `DocType`.
  assert_eq!(detect(&[0x1A, 0x45, 0xDF, 0xA3, 0x87, 0x42]), truncated(12));
}

#[test]
fn rules_out_a_run_whose_last_unit_cannot_be_the_one_that_it_must_hold() {
  // A temporal delimiter and two metadata OBUs: the third's type is read, and no sequence header came.
  assert_eq!(detect(&[0x12, 0x00, 0x2A, 0x00, 0x2A]), Outcome::Unknown);
  // Two access unit delimiters of H.265 and the first byte of a third.
  let delimiters = [0, 0, 0, 1, 0x46, 0x01, 0, 0, 0, 1, 0x46, 0x01, 0, 0, 0, 1, 0x46];
  assert_eq!(
    classify(&Input::new(&delimiters, LIMIT), &Hints::default()),
    Outcome::Unknown
  );
  assert!(matches!(
    classify(&Input::new(&delimiters[..16], LIMIT), &Hints::default()),
    Outcome::InsufficientData { needed: Some(18), .. }
  ));
  // Two AC-3 syncframes and a third whose reserved `strmtyp` rules E-AC-3 out before its AC-3 header is whole.
  let frames = [ac3(2), vec![0x0B, 0x77, 0xC0]].concat();
  assert_eq!(own("E-AC-3", &frames, LIMIT), Some(Evaluation::NoMatch));
}

#[test]
fn ends_the_iso_walk_where_the_next_box_cannot_start() {
  let mut free = vec![0, 0, 0, 1];
  free.extend(b"free");
  free.extend(u64::MAX.to_be_bytes());
  assert_eq!(classify(&Input::new(&free, LIMIT), &Hints::default()), Outcome::Unknown);
}

#[test]
fn requires_white_space_and_a_name_in_one_document_type_declaration() {
  assert_eq!(detect(b"<!DOCTYPE><USFSubtitles>"), Outcome::Unknown);
  assert_eq!(detect(b"<!DOCTYPEa><USFSubtitles>"), Outcome::Unknown);
  assert_eq!(detect(b"<!DOCTYPE a><!DOCTYPE b><USFSubtitles>"), Outcome::Unknown);
  assert_eq!(
    detect(b"<!DOCTYPE a><USFSubtitles>"),
    Outcome::Identified {
      entry: entry("USF"),
      level: Level::Certain
    }
  );
  // A declaration cut after its keyword needs white space, a name and `>`, then the root's start tag.
  assert_eq!(detect(b"<!DOCTYPE"), truncated(26));
  assert_eq!(detect(b"<!DOCTYPE "), truncated(26));
}

#[test]
fn ends_a_probe_of_detect_only_candidates_with_format_not_determined() {
  let mut packets = transport(192, 4);
  packets[..4].copy_from_slice(b"TTA1");
  let unchecked = |name: &str, level: Level| Unchecked {
    format: Format::Entry(entry(name)),
    level,
    cause: None,
  };
  assert_eq!(
    ending(&Input::new(&packets, Cut::InputEnd), &Hints::default()),
    Ending::NotDetermined {
      candidates: vec![
        unchecked("TTA", Level::Certain),
        unchecked("MPEG transport stream", Level::High)
      ],
      reason: None,
    }
  );
  // One detect-only entry alone ends with `UnsupportedFormat`.
  assert_eq!(
    ending(&Input::new(&packets[192..], Cut::InputEnd), &Hints::default()),
    Ending::Unsupported(Format::Entry(entry("MPEG transport stream")))
  );
}

#[test]
fn records_the_entries_that_wait_beside_the_iso_family() {
  // A movie fragment whose size is the EBML magic: the ISO family's walker goes on while Matroska and WebM wait.
  let mut bytes = vec![0x1A, 0x45, 0xDF, 0xA3];
  bytes.extend(b"moof");
  bytes.extend([0x81, 0x00]);
  let waiter = |name: &str| Waiter {
    entry: entry(name),
    cause: LIMIT,
  };
  assert_eq!(
    ending(&Input::new(&bytes, LIMIT), &Hints::default()),
    Ending::Uses {
      format: Format::Family(Family::IsoBaseMedia),
      beside: Beside {
        listed: vec![waiter("Matroska"), waiter("WebM")],
        unused: Vec::new(),
        complete: false,
      },
    }
  );
  // The RIFF family's walker needs the type.
  let riff = [b"RIFF".as_slice(), &[4, 0, 0, 0], b"XXXX"].concat();
  assert_eq!(
    ending(&Input::new(&riff, Cut::InputEnd), &Hints::default()),
    Ending::Unsupported(Format::Family(Family::Riff))
  );
}

#[test]
fn ends_a_probe_whose_winner_has_no_check_beside_a_waiting_entry_that_has_one() {
  // Three MPEG audio frames whose first body starts like a file-type box of `isom`: a limit keeps the five ISO entries
  // waiting for a compatible brand, so the frames, which `0.1.0` detects alone, cannot be preferred.
  let mut frames = mpeg_audio(3);
  frames[4..12].copy_from_slice(b"ftypisom");
  let Ending::NotDetermined { candidates, reason } = ending(&Input::new(&frames, LIMIT), &Hints::default()) else {
    panic!("not determined");
  };
  assert_eq!(reason, None);
  assert_eq!(
    candidates.first(),
    Some(&Unchecked {
      format: Format::Entry(entry("MPEG audio")),
      level: Level::High,
      cause: None,
    })
  );
  let waiting: Vec<Unchecked> = ["MP4", "3GPP", "3GPP2", "F4V", "QuickTime"]
    .iter()
    .map(|name| Unchecked {
      format: Format::Entry(entry(name)),
      level: Level::Medium,
      cause: Some(LIMIT),
    })
    .collect();
  assert_eq!(candidates.get(1..), Some(waiting.as_slice()));
  // Where the input ends there, nothing waits beside them.
  assert_eq!(
    ending(&Input::new(&frames, Cut::InputEnd), &Hints::default()),
    Ending::Unsupported(Format::Entry(entry("MPEG audio")))
  );
  // A winner with a check is used.
  let movie = boxed(b"moov", &[]);
  assert!(matches!(
    ending(&Input::new(&movie, Cut::InputEnd), &Hints::default()),
    Ending::Uses {
      beside: Beside { complete: true, .. },
      ..
    }
  ));
}
