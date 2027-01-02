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

//! The walk of a stream's own data to its first slice segment, in a sample and in a byte stream: what it reads, where
//! it ends, and that neither the deliveries nor a limit change it.

use super::super::parser::{Binding, Format, H265Header, Stage};
use super::builders::{
  REFRESH, SAMPLE, alike, alike_at, delimiter, layered, picture, prefixed, sample, segment, sequence, slice, stream,
  streamed, video, whole,
};
use super::support::{codes, details, display_payload, message, packet, supplemental, unit};
use crate::Limits;
use crate::codecs::reading::{Fields, alike_under_limits, assemble, faulty_from, fixture, never_hidden, verify};
use crate::codecs::{Assembled, Framing};
use crate::details::H265ParameterSetOrigin;
use crate::model::Size;

/// Both framings of a sample or a byte stream.
const BOTH: [Framing; 2] = [Framing::Packet, Framing::Stream];

/// The units of an access unit of one set of each kind, a mastering display and the first slice of an IDR picture.
fn access_unit() -> Vec<Vec<u8>> {
  vec![
    delimiter(),
    video(),
    sequence(0, 1920),
    picture(0, 0),
    supplemental(&[message(137, &display_payload())]),
    slice(0),
  ]
}

#[test]
fn a_sample_and_a_byte_stream_give_their_sets_and_what_the_slice_activates() {
  for (format, bytes) in [
    (SAMPLE, sample(&access_unit())),
    (Format::LengthPrefixed { length_size: 2 }, prefixed(&access_unit(), 2)),
    (Format::LengthPrefixed { length_size: 1 }, prefixed(&access_unit(), 1)),
    (Format::ByteStream, stream(&access_unit())),
  ] {
    let (ending, mapped) = packet(format, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)), "{format:?} {ending:?}");
    assert_eq!(codes(&mapped), Vec::<&str>::new(), "{format:?}");
    let details = details(&mapped);
    let origin = |origin: &H265ParameterSetOrigin| *origin == H265ParameterSetOrigin::Sample;
    assert!(details.video_parameter_sets().iter().all(|set| origin(set.origin())));
    assert_eq!(details.activation().unwrap().picture_parameter_set_identifier(), 0);
    let primary = details.primary_sequence_parameter_set().unwrap();
    assert_eq!(primary.sequence_parameter_set_identifier(), Some(0));
    assert!(origin(primary.origin()) && details.configuration_record().is_none());
    assert_eq!(mapped.video.coded_size, Size::new(1920, 1080));
    assert!(mapped.video.mastering_display.is_some() && details.slices_passed_over().is_none());
  }
}

#[test]
fn the_walk_ends_alike_however_its_bytes_come() {
  let units = access_unit();
  let (of_sample, of_stream) = (sample(&units), stream(&units));
  assert!(matches!(alike(SAMPLE, &of_sample, &BOTH), Assembled::Parsed(_)));
  assert!(matches!(
    alike(Format::ByteStream, &of_stream, &BOTH),
    Assembled::Parsed(_)
  ));
  alike_at(SAMPLE, &of_sample, (1..of_sample.len()).step_by(7));
  alike_at(Format::ByteStream, &of_stream, (1..of_stream.len()).step_by(7));
}

#[test]
fn a_changed_byte_ends_the_walk_alike_however_it_comes() {
  // Each byte of a sample and of a byte stream changed, whatever it makes of them.
  let units = access_unit();
  for (format, bytes) in [(SAMPLE, sample(&units)), (Format::ByteStream, stream(&units))] {
    for place in 0..bytes.len() {
      for value in [0x00, 0x01, 0x03, 0xff] {
        let mut changed = bytes.clone();
        changed[place] = value;
        for framing in BOTH {
          let limits = Limits::new();
          let whole = assemble::<H265Header>(format, framing, &changed, &[&changed], &limits);
          let (start, end) = changed.split_at(place);
          let singles: Vec<&[u8]> = changed.chunks(1).collect();
          for pieces in [vec![start, end], singles] {
            let delivered = assemble::<H265Header>(format, framing, &changed, &pieces, &limits);
            assert_eq!(delivered, whole, "{format:?} {framing:?} {place} {value}");
          }
        }
        for [at_once, singly] in alike_under_limits::<H265Header>(format, &changed, place.saturating_add(3)) {
          assert_eq!(at_once, singly, "{format:?} {place} {value}");
        }
      }
    }
  }
}

#[test]
fn a_stream_cut_anywhere_keeps_what_its_bytes_hold() {
  let units = access_unit();
  for (format, bytes) in [(SAMPLE, sample(&units)), (Format::ByteStream, stream(&units))] {
    let mut kept = 0;
    for end in 0..bytes.len().saturating_sub(1) {
      let cut = &bytes[..end];
      let (_, mapped) = packet(format, cut);
      let details = details(&mapped);
      let sets = details.video_parameter_sets().len()
        + details.sequence_parameter_sets().len()
        + details.picture_parameter_sets().len();
      assert!(sets >= kept && details.activation().is_none(), "{format:?} {end}");
      kept = sets;
      let whole = assemble::<H265Header>(format, Framing::Stream, cut, &[cut], &Limits::new());
      let singles: Vec<&[u8]> = cut.chunks(1).collect();
      let singly = assemble::<H265Header>(format, Framing::Stream, cut, &singles, &Limits::new());
      assert_eq!(whole, singly, "{format:?} {end}");
    }
    assert_eq!(kept, 3, "{format:?}");
  }
}

#[test]
fn a_byte_stream_passes_slices_over_before_its_first_sequence_set() {
  let mut units = vec![slice(0), supplemental(&[message(137, &display_payload())]), slice(1)];
  units.extend(access_unit());
  let bytes = stream(&units);
  let (_, ending) = whole(Framing::Stream, Format::ByteStream, &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  let (_, mapped) = streamed(&bytes);
  assert_eq!(details(&mapped).slices_passed_over(), Some(2));
  assert_eq!(codes(&mapped), ["h265.slices_passed_over"]);
  // The primary set stands all the same, since no set before the walk's could come after its own.
  assert!(details(&mapped).primary_sequence_parameter_set().is_some());
  // A packet whose first slice comes before any sequence parameter set holds no header; the next is read afresh.
  let (first, second) = (stream(&units[..3]), stream(&access_unit()));
  let whole = assemble::<H265Header>(Format::ByteStream, Framing::Packet, &first, &[&first], &Limits::new());
  assert!(
    matches!(whole.0, Assembled::Ended { fields: false, .. }),
    "{:?}",
    whole.0
  );
  assert!(matches!(packet(Format::ByteStream, &second).0, Assembled::Parsed(_)));
}

#[test]
fn a_stream_that_began_after_sets_that_it_lacks_is_not_damaged() {
  // The slice names picture parameter set 9, which the stream's own sets do not hold: a stream read from its start is
  // damaged, and one that began within a unit, after a picture, or with a unit that follows a picture is not.
  let mut units = access_unit();
  let last = units.len() - 1;
  units[last] = slice(9);
  let own = stream(&units);
  let (_, ending) = whole(Framing::Stream, Format::ByteStream, &own);
  assert_eq!(ending, Assembled::Malformed);
  let starts: [Vec<u8>; 9] = [
    vec![0x12, 0x34],
    stream(&[unit(38, &[0xff, 0x80])]),
    stream(&[unit(36, &[])]),
    stream(&[layered(1, 3, 0, &[0x80])]),
    stream(&[unit(22, &[0x80])]),
    // The review's case: a unit of another layer starts no access unit, so that the filler data after it shows the
    // picture before both, and so does a suffix SEI NAL unit of that layer alone.
    stream(&[layered(40, 1, 0, &[0x80]), unit(38, &[0xff, 0x80])]),
    stream(&[layered(34, 1, 0, &[0x80]), unit(38, &[0xff, 0x80])]),
    stream(&[layered(35, 1, 0, &[0x50]), unit(40, &[0x80])]),
    stream(&[layered(40, 1, 0, &[0x80])]),
  ];
  for start in starts {
    let bytes = [start.clone(), own.clone()].concat();
    let (header, ending) = whole(Framing::Stream, Format::ByteStream, &bytes);
    assert!(matches!(ending, Assembled::Parsed(_)), "{start:?} {ending:?}");
    assert!(header.beginning.within, "{start:?}");
    let (_, mapped) = streamed(&bytes);
    let details = details(&mapped);
    assert_eq!(details.activation().unwrap().picture_parameter_set_identifier(), 9);
    assert!(details.primary_sequence_parameter_set().is_none());
    assert!(codes(&mapped).contains(&"h265.candidates_missing"), "{start:?}");
  }
  // Units that no picture need precede show nothing, nor does one that follows a picture after them.
  for start in [
    vec![delimiter()],
    vec![layered(34, 1, 0, &[0x80])],
    vec![delimiter(), unit(38, &[0xff, 0x80])],
  ] {
    let bytes = [stream(&start), own.clone()].concat();
    let ending = whole(Framing::Stream, Format::ByteStream, &bytes).1;
    assert_eq!(ending, Assembled::Malformed, "{start:?}");
  }
}

#[test]
fn units_that_decoders_remove_are_passed_over() {
  // Pictures of reserved types, a slice of another layer, a set of another layer that is no set of the base layer's
  // syntax, reserved and unspecified units, and one of layer 63 whose second field means nothing.
  let removed = [
    unit(10, &[0x80]),
    unit(22, &[0x80]),
    unit(31, &[0x80]),
    layered(REFRESH, 1, 0, &[0x80]),
    layered(33, 1, 0, &[0x01]),
    unit(41, &[0x80]),
    unit(48, &[0x80]),
    vec![33 << 1 | 1, 0xf8, 0x01],
  ];
  let mut units = access_unit();
  let last = units.pop().unwrap();
  for removed in removed {
    let mut units = units.clone();
    units.extend([removed.clone(), last.clone()]);
    for (format, bytes) in [(SAMPLE, sample(&units)), (Format::ByteStream, stream(&units))] {
      let (ending, mapped) = packet(format, &bytes);
      assert!(
        matches!(ending, Assembled::Parsed(_)),
        "{format:?} {removed:?} {ending:?}"
      );
      assert_eq!(details(&mapped).sequence_parameter_sets().len(), 1, "{removed:?}");
      assert!(
        details(&mapped).primary_sequence_parameter_set().is_some(),
        "{removed:?}"
      );
    }
  }
}

#[test]
fn a_sample_without_a_slice_keeps_its_sets_and_waits() {
  let units = access_unit();
  let bytes = sample(&units[..5]);
  let (ending, mapped) = packet(SAMPLE, &bytes);
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
  assert_eq!(details(&mapped).picture_parameter_sets().len(), 1);
  assert!(details(&mapped).activation().is_none());
  let (ending, _) = packet(SAMPLE, &sample(&[delimiter()]));
  assert!(matches!(ending, Assembled::Ended { fields: false, .. }), "{ending:?}");
}

#[test]
fn a_length_that_its_sample_cannot_hold_is_malformed_as_soon_as_it_shows() {
  // A length of 0 and of 1, which no NAL unit header fits, and one that runs past the sample, whatever its unit.
  for length in [0_u32, 1] {
    let mut bytes = length.to_be_bytes().to_vec();
    bytes.extend([0x42, 0x01, 0x01, 0x02]);
    assert_eq!(alike(SAMPLE, &bytes, &BOTH), Assembled::Malformed, "{length}");
  }
  for units in [
    vec![slice(0)],
    vec![delimiter()],
    vec![video()],
    vec![supplemental(&[message(5, &[1])])],
  ] {
    let mut bytes = sample(&units);
    bytes[3] = bytes[3].checked_add(1).unwrap();
    assert_eq!(alike(SAMPLE, &bytes, &BOTH), Assembled::Malformed);
    // Its findings and its messages do not stand, since the unit does not lie within the sample.
    assert_eq!(codes(&packet(SAMPLE, &bytes).1), Vec::<&str>::new());
  }
  // The first byte of a length shows it, and a header its own fault.
  assert_eq!(packet(SAMPLE, &[0x01, 0, 0, 0, 0, 0]).0, Assembled::Malformed);
  for unit in [vec![0xc2, 0x01, 0x80], vec![0x42, 0x00, 0x80]] {
    assert_eq!(
      alike(SAMPLE, &sample(std::slice::from_ref(&unit)), &BOTH),
      Assembled::Malformed
    );
    assert_eq!(alike(Format::ByteStream, &stream(&[unit]), &BOTH), Assembled::Malformed);
  }
}

#[test]
fn a_malformed_set_ends_the_walk_and_no_limit_hides_it() {
  // sps_max_sub_layers_minus1 7, which the specification does not allow, in the third byte of a sequence parameter set.
  let mut forbidden = sequence(0, 1920);
  forbidden[2] = 0x0f;
  let short = vec![33 << 1, 2, 0x80];
  let before = [video(), delimiter()];
  for (set, code) in [
    (forbidden, vec!["h265.unit_order"]),
    (short, vec!["h265.temporal_identifier", "h265.unit_order"]),
  ] {
    let units = [before.to_vec(), vec![set.clone(), slice(0)]].concat();
    let read = sample(&[before.to_vec(), vec![set.clone()]].concat()).len();
    let bytes = sample(&units);
    assert_eq!(alike(SAMPLE, &bytes, &BOTH), Assembled::Malformed);
    assert_eq!(codes(&packet(SAMPLE, &bytes).1), code);
    // The header of the short one, whose length its syntax does not fit, shows it without the byte after it.
    let read = if set.len() == 3 { read.saturating_sub(1) } else { read };
    faulty_from::<H265Header>(SAMPLE, &bytes, read);
    let bytes = stream(&units);
    assert_eq!(alike(Format::ByteStream, &bytes, &BOTH), Assembled::Malformed);
  }
}

#[test]
fn a_set_held_shows_its_fault_at_every_limit() {
  // A byte stream holds a set until its end shows, so that a limit within it leaves its fault to the last call.
  let mut forbidden = sequence(0, 1920);
  forbidden[2] = 0x0f;
  let bytes = stream(&[video(), forbidden, picture(0, 0), slice(0)]);
  let rooms: Vec<usize> = (0..bytes.len()).step_by(5).collect();
  let costs: Vec<u64> = (0..bytes.len())
    .step_by(9)
    .map(|cost| u64::try_from(cost).unwrap())
    .collect();
  assert_ne!(
    never_hidden::<H265Header>(Format::ByteStream, &bytes, &rooms, &costs),
    0
  );
}

#[test]
fn zero_bytes_around_the_units_of_a_byte_stream_are_no_part_of_them() {
  let mut bytes = vec![0; 5];
  for unit in access_unit() {
    bytes.extend([0, 0, 1]);
    bytes.extend(unit);
    bytes.extend([0; 6]);
  }
  assert!(matches!(alike(Format::ByteStream, &bytes, &BOTH), Assembled::Parsed(_)));
  // Another byte than a zero byte after three of them, or 0x000002, which no unit holds, ends the stream malformed.
  for forbidden in [[0, 0, 0, 7], [0, 0, 2, 7], [0, 0, 3, 4]] {
    let bytes = [stream(&[unit(41, &[0x80])]), forbidden.to_vec(), stream(&access_unit())].concat();
    assert_eq!(
      alike(Format::ByteStream, &bytes, &BOTH),
      Assembled::Malformed,
      "{forbidden:?}"
    );
  }
}

#[test]
fn the_reader_of_a_sample_and_that_of_a_record_keep_apart() {
  let record = Format::ConfigurationRecord(Binding::SamplesToo);
  let header = H265Header::initial(record);
  assert_eq!((header.stage, header.has_fields()), (Stage::Start, false));
  assert!(!H265Header::concludes(SAMPLE) && H265Header::concludes(Format::ByteStream));
  assert_eq!(header.next_packet(record), header);
  // A slice segment that is not of an IDR picture, whose header lacks no_output_of_prior_pics_flag.
  let units = [video(), sequence(3, 1280), picture(7, 3), segment((1, 0), true, 7)];
  let (_, mapped) = packet(SAMPLE, &sample(&units));
  assert_eq!(mapped.video.coded_size, Size::new(1280, 1080));
}

#[test]
fn the_fixtures_of_a_sample_and_a_byte_stream_read_alike_in_every_delivery() {
  for (format, name) in [(SAMPLE, "h265/sample"), (Format::ByteStream, "h265/byte-stream")] {
    let mapped = verify::<H265Header>(format, name);
    assert_eq!(codes(&mapped), Vec::<&str>::new(), "{name}");
    assert_eq!(mapped.video.coded_size, Size::new(3840, 2160));
    assert!(
      mapped.video.content_light_level.is_some() && mapped.video.frame_rate.is_some(),
      "{name}"
    );
  }
  let damaged = fixture("h265/byte-stream-damaged");
  assert_eq!(alike(Format::ByteStream, &damaged, &BOTH), Assembled::Malformed);
  assert_eq!(
    codes(&packet(Format::ByteStream, &damaged).1),
    ["h265.activation_damaged"]
  );
  let beside = fixture("h265/record-with-sample");
  assert_eq!(beside.len(), 174);
}
