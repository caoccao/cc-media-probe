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

//! The cases of the review of revision 237: a set of the message's identifier that the walk cannot keep, beside the
//! activated set of a configuration record, which the walk never holds, shows its change through its checksum; a set
//! of another identifier beyond 255 is no set of the message's; and each set read after the message is compared with
//! the activated set once, as the walk reads it (section 7.4.1.2.1; the maintainer's choice at that review). The review
//! of revision 238 adds that two sets of the message's identifier read after it whose checksums differ show a change
//! beside an activated set that the walk read and did not keep.

use super::super::activation::Comparison;
use super::super::candidates::Candidates;
use super::super::constants::CONTENT_POOL_BYTES;
use super::super::contents::{StandIn, Standing};
use super::super::{Binding, Format, H264Header};
use super::builders::{decoder_sequence, joined, message, plain_sequence, sequence_unit, slice};
use super::exact::noted;
use super::support::{baseline_picture, byte_stream, codes, offered, packet, prefixed, record, unit};
use crate::codecs::reading::Mapped;
use crate::codecs::video::parameter_sets::rbsp::content;
use crate::codecs::{Assembled, Framing};

/// A picture parameter set NAL unit 0 that names sequence parameter set `sequence`.
fn picture(sequence: u32) -> Vec<u8> {
  unit(3, 8, &baseline_picture(0, sequence).trailed())
}

/// The ending and the mapping of a stream of the binding `avc3`, whose record holds set 0 and picture parameter set 0,
/// and whose sample holds `copies` sets 1, a message that names set 0, the sets `after` and a slice.
fn beside_record(copies: usize, after: &[&[u8]]) -> (Assembled<H264Header, ()>, Mapped) {
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let bytes = record(100, 0, 40, (&[&set], &[&picture(0)]), &[]);
  let other = sequence_unit(3, &plain_sequence(1, 100, 40, 120));
  let (buffering, first) = (message(0), slice(0));
  let mut units: Vec<&[u8]> = vec![&other; copies];
  units.push(&buffering);
  units.extend(after);
  units.push(&first);
  joined(Binding::SamplesToo, &bytes, Some(&prefixed(4, &units)))
}

#[test]
fn a_set_that_the_walk_cannot_keep_shows_its_change_beside_the_record_through_its_checksum() {
  // A record's set 0, then in the sample sets 1 that fill the walk's 32 places, or all but one, a message that names
  // set 0 and a set 0 of another RBSP: whether the walk keeps it, compared with the record's set once the walk ends, or
  // cannot, its checksum differing from the record's set's, the stream is damaged (the maintainer's choice).
  let changed = sequence_unit(3, &plain_sequence(0, 100, 40, 100));
  for (copies, omitted) in [(31, &[][..]), (32, &["h264.omitted_parameter_sets"][..])] {
    let (ending, mapped) = beside_record(copies, &[&changed]);
    assert_eq!((ending, noted(&mapped)), (Assembled::Malformed, Some(0)), "{copies}");
    assert_eq!(
      codes(&mapped),
      [omitted, &["h264.activation_damaged"]].concat(),
      "{copies}"
    );
  }
}

#[test]
fn an_equal_checksum_shows_nothing_and_two_that_differ_show_a_change() {
  // After the 32 sets 1, a set 0 with the record's RBSP, which the walk cannot keep: its checksum equals the record's
  // set's, which shows nothing, so that the comparison stays hidden; a later set 0 of another RBSP, whose checksum
  // differs from the first's, shows that one of them differs from the activated set (the maintainer's choice).
  let same = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let changed = sequence_unit(3, &plain_sequence(0, 100, 40, 100));
  let (ending, mapped) = beside_record(32, &[&same]);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(
    codes(&mapped),
    ["h264.omitted_parameter_sets", "h264.candidates_missing"]
  );
  let (ending, mapped) = beside_record(32, &[&same, &changed]);
  assert_eq!((ending, noted(&mapped)), (Assembled::Malformed, Some(0)));
  assert_eq!(
    codes(&mapped),
    ["h264.omitted_parameter_sets", "h264.activation_damaged"]
  );
}

#[test]
fn a_set_of_another_identifier_beyond_255_is_not_compared_with_the_activated_set() {
  // Set 256, which a message names, 31 sets 1, then a set 257 of another RBSP that the walk cannot keep: the two
  // identifiers are known, and the set is not one of the message's, so that it shows no change (section 7.4.1.2.1).
  let activated = sequence_unit(3, &decoder_sequence(256, 1, 24));
  let other = sequence_unit(3, &plain_sequence(1, 100, 40, 120));
  let beyond = sequence_unit(3, &plain_sequence(257, 100, 40, 100));
  let (named, buffering, first) = (picture(256), message(256), slice(0));
  let mut units: Vec<&[u8]> = vec![&activated];
  units.extend([other.as_slice(); 31]);
  units.extend([named.as_slice(), &buffering, &beyond, &first]);
  let (ending, mapped) = packet(Format::ByteStream, &byte_stream(&units));
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert!(
    !codes(&mapped).contains(&"h264.activation_damaged"),
    "{:?}",
    codes(&mapped)
  );
}

#[test]
fn each_set_after_the_message_is_compared_once_as_the_walk_reads_it() {
  // Set 0, a message that activates it, then a set 0 of the same RBSP and one of another: the walk notes, as it keeps
  // each, what it showed, which the judgments after every later unit take rather than comparing the sets again (the
  // review of revision 237).
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let changed = sequence_unit(3, &plain_sequence(0, 100, 40, 100));
  let (named, buffering) = (picture(0), message(0));
  for (after, comparison) in [(&set, Comparison::Agreed), (&changed, Comparison::Differed)] {
    let bytes = byte_stream(&[&set, &named, &buffering, after]);
    let (_, header, _) = offered(Format::ByteStream, Framing::Stream, &bytes, &[&bytes], true);
    assert_eq!(header.activation.after, comparison);
  }
}

#[test]
fn a_kept_set_matches_a_stand_in_only_of_its_own_rbsp() {
  // The walk's own sets answer a stand-in as the record's do: a whole set matches only its own RBSP, and one that the
  // end of the data cut, whose start alone the walk holds, any whose bytes start so (the maintainer's choice at the
  // review of revision 239).
  let kept = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let other = sequence_unit(3, &plain_sequence(0, 100, 40, 100));
  let matches = |header: &H264Header, unit: &[u8]| {
    let mut room = vec![0; CONTENT_POOL_BYTES];
    let standing = Standing::of(&mut room, (content(&unit[1..]), false));
    header.sets.may_match(0, &StandIn::new(&room, standing))
  };
  let bytes = byte_stream(&[&kept, &picture(0)]);
  let (_, header, _) = offered(Format::ByteStream, Framing::Stream, &bytes, &[&bytes], true);
  assert!(matches(&header, &kept));
  assert!(!matches(&header, &other));
  let cut = byte_stream(&[&kept[..kept.len().checked_sub(2).unwrap()]]);
  let (_, header, _) = offered(Format::ByteStream, Framing::Stream, &cut, &[&cut], true);
  assert!(matches(&header, &kept));
  assert!(!matches(&header, &other));
}

#[test]
fn two_sets_that_differ_show_a_change_beside_an_activated_set_that_the_walk_did_not_keep() {
  // 32 sets 1, then a set 0 that the walk cannot keep, picture parameter set 0 and a message that activates set 0, whose
  // link the walk cannot follow, then two sets 0: where their checksums differ, one of them differs from the activated
  // set, whatever it held, and the stream read from its start is damaged; where they agree, nothing shows (section
  // 7.4.1.2.1; the review of revision 238).
  let other = sequence_unit(3, &plain_sequence(1, 100, 40, 120));
  let activated = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let changed = sequence_unit(3, &plain_sequence(0, 100, 40, 100));
  let (named, buffering, first) = (picture(0), message(0), slice(0));
  for (later, damaged) in [(&changed, true), (&activated, false)] {
    let mut units: Vec<&[u8]> = vec![&other; 32];
    units.extend([activated.as_slice(), &named, &buffering, &activated, later, &first]);
    let (ending, mapped) = packet(Format::ByteStream, &byte_stream(&units));
    if damaged {
      assert_eq!((ending, noted(&mapped)), (Assembled::Malformed, Some(0)));
      assert_eq!(
        codes(&mapped),
        ["h264.omitted_parameter_sets", "h264.activation_damaged"]
      );
    } else {
      assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
      assert_eq!(
        codes(&mapped),
        ["h264.omitted_parameter_sets", "h264.candidates_missing"]
      );
    }
  }
}
