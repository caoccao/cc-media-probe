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

//! The work units of the DTS reader (plan section 7.4): the headers' bytes are examined, the structures after them
//! are passed over for none, and more work never turns a reading into another.

use super::super::super::record::Fields;
use super::super::super::tests::fixture;
use super::super::Format;
use super::support::{Asset, Core, Substream, frame, limited, offered};
use crate::Limits;
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;

#[test]
fn the_structures_after_the_headers_cost_no_work() {
  // The core frame header takes 13 bytes, the master's extension substream header 26 more, the express one's 26, and
  // the box its 20.
  for (name, format, work) in [
    ("dts/core", Format::Frames, 13),
    ("dts/master", Format::Frames, 39),
    ("dts/express", Format::Frames, 26),
    ("dts/specific-box", Format::ConfigurationBox, 20),
  ] {
    let bytes = fixture(name);
    for framing in [Framing::Packet, Framing::Stream] {
      for stated in [true, false] {
        let limits = Limits::new().with_work_units(work);
        let (ending, spent, _) = offered(format, framing, &[&bytes], stated, &limits);
        assert!(
          matches!(ending, Some(Assembled::Parsed(_))),
          "{name} {framing:?} {stated} {ending:?}"
        );
        assert_eq!(spent, work, "{name} {framing:?} {stated}");
        let fewer = Limits::new().with_work_units(work.saturating_sub(1));
        let (ending, _, _) = offered(format, framing, &[&bytes], stated, &fewer);
        assert!(limited(ending.as_ref()), "{name} {framing:?} {stated} {ending:?}");
      }
    }
  }
}

#[test]
fn more_work_never_fails_or_changes_a_reading() {
  // Every split, in both framing modes, with the packet's length stated or not, of the record, of the record less its
  // last bytes and of the record with a surplus: once a work allowance ends the record otherwise than by the work
  // units, every larger one ends it the same, with the same details and warnings, which fit the ending. A call that a
  // delivery cut inside a header reads it again from its start, and so does a stream's call at its end, so three times
  // the record's bytes suffice.
  for (name, format) in [
    ("dts/core", Format::Frames),
    ("dts/master", Format::Frames),
    ("dts/express", Format::Frames),
    ("dts/specific-box", Format::ConfigurationBox),
  ] {
    let whole = fixture(name);
    let cut = &whole[..whole.len().saturating_sub(3)];
    let longer = [&whole[..], &[0, 0]].concat();
    for bytes in [whole.as_slice(), cut, &longer] {
      for framing in [Framing::Packet, Framing::Stream] {
        for stated in [true, false] {
          for split in 0..=bytes.len() {
            let mut first = None;
            for work in 0..=u64::try_from(bytes.len().checked_mul(3).unwrap()).unwrap() {
              let pieces = [&bytes[..split], &bytes[split..]];
              let limits = Limits::new().with_work_units(work);
              let (ending, _, established) = offered(format, framing, &pieces, stated, &limits);
              let shown = ending.as_ref().map(|ending| {
                let mapped = established
                  .mapped(ending, bytes, &mut Budget::new(&Limits::new()), 0)
                  .unwrap();
                assert!(
                  mapped.details.fits_status(&ending.status()),
                  "{name} {framing:?} {stated} {split} {work}"
                );
                (mapped.details, mapped.findings)
              });
              match (&first, ending) {
                (None, ending) if limited(ending.as_ref()) => {}
                (None, ending) => first = Some((ending, shown)),
                (Some(expected), ending) => {
                  assert_eq!(*expected, (ending, shown), "{name} {framing:?} {stated} {split} {work}");
                }
              }
            }
            assert!(first.is_some(), "{name} {framing:?} {stated} {split}");
          }
        }
      }
    }
  }
}

#[test]
fn a_stream_examines_nothing_after_its_first_extension_substream() {
  // Once the first extension substream's header is read, a stream passes over the rest of the substream and examines
  // nothing after it, so a second frame costs no work wherever the deliveries split the bytes outside the headers (the
  // review of plan Phase 4, task 5, part 5c).
  let express = fixture("dts/express");
  let master = fixture("dts/master");
  for (bytes, work, splits) in [
    (&express, 26, (26..=64).collect::<Vec<_>>()),
    (&master, 39, (13..=96).chain(122..=256).collect()),
  ] {
    let two = [&bytes[..], &bytes[..]].concat();
    let limits = Limits::new().with_work_units(work);
    for split in splits {
      let pieces = [&two[..split], &two[split..]];
      let (ending, spent, _) = offered(Format::Frames, Framing::Stream, &pieces, false, &limits);
      assert!(
        matches!(ending, Some(Assembled::Parsed(_))),
        "{} {split} {ending:?}",
        bytes.len()
      );
      assert_eq!(spent, work, "{} {split}", bytes.len());
    }
  }
}

#[test]
fn a_reading_that_the_work_cuts_gives_no_field_that_more_work_takes_away() {
  // The channels, the layout, the profile and the rate of a reading that the work units end are those of the whole
  // reading or none: two assets of index 0, which the second's index shows, and reserved components, which the asset's
  // mask shows, give none at any work (the review of plan Phase 4, task 5, part 5c).
  let twice = Substream {
    assets: vec![Asset::master(0), Asset::master(0)],
    ..Substream::master()
  };
  let reserved = Substream {
    assets: vec![Asset::of(
      0,
      8,
      Some((3, 0x004f)),
      &[(2, 0), (12, 0x601), (16, 3), (1, 0), (16, 0), (3, 0)],
    )],
    ..Substream::master()
  };
  let mut cases = vec![fixture("dts/core"), fixture("dts/master"), fixture("dts/express")];
  for substream in [twice, reserved] {
    cases.push(frame(Some(&Core::surround()), &[substream]));
  }
  for bytes in &cases {
    for framing in [Framing::Packet, Framing::Stream] {
      let shown = |work: u64| {
        let limits = Limits::new().with_work_units(work);
        let (ending, _, established) = offered(Format::Frames, framing, &[bytes], false, &limits);
        let audio = established
          .mapped(&ending.unwrap(), bytes, &mut Budget::new(&Limits::new()), 0)
          .unwrap()
          .audio;
        (
          audio.channel_count,
          audio.channel_layout,
          audio.profile,
          audio.sample_rate,
        )
      };
      let whole = shown(u64::MAX);
      for work in 0..=u64::try_from(bytes.len().checked_mul(3).unwrap()).unwrap() {
        let (count, layout, profile, rate) = shown(work);
        let at = format!("{} {framing:?} {work}", bytes.len());
        assert!(count.is_none() || count == whole.0, "{at}");
        assert!(layout.is_none() || layout == whole.1, "{at}");
        assert!(profile.is_none() || profile == whole.2, "{at}");
        assert!(rate.is_none() || rate == whole.3, "{at}");
      }
    }
  }
}
