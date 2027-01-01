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

//! The fewest bytes that what the details hold takes in its file (consistency check): each element that stores a part
//! of them has an ID, a size and its data, and stands in the EBML header or in the first segment (RFC 8794 sections 5
//! and 6; RFC 9559 sections 5.1.2 and 5.1.4). So the header is at least as long as what it told, and the data of the
//! segment are, whatever stands between, whichever size fields a writer chose and whether or not a probe warned of an
//! element. What a limit refused, a default and a value that was not kept take none that the details tell of.
//!
//! The review of plan revision 318 read a report whose segment had five bytes by its bit rate and a title beside them,
//! and that of plan revision 319 an error that told of an `Info` though it had stopped at the start of the input. That of
//! plan revision 320 read one that left out two elements for the one that a stop can leave out.

use super::super::constants::IDENTIFIER_BYTES;
use super::constants::{
  BEYOND_A_NUMBER, BEYOND_THE_LARGEST_SIZE, FOUR_OCTETS, LEAST_MASTER, LEAST_SETTING, LONGEST_SIZE, ONE_OCTET,
  SIZE_BITS, THREE_OCTETS, TWO_OCTETS,
};
use crate::details::StoredValue;
use crate::details::{LinkedSegment, MatroskaDetails, MatroskaTrackDetails};
use crate::model::{FloatingPointValue, FloatingPointWidth, UndecodedText};
use crate::utilities::widen;

/// The most bytes that a size field of so many `octets` can state, whose bits that are all ones are reserved for an
/// unknown size (RFC 8794 section 6.2).
pub(super) fn largest_size(octets: u32) -> u64 {
  let values = 1_u64.checked_shl(octets.saturating_mul(SIZE_BITS)).unwrap_or(u64::MAX);
  values.saturating_sub(BEYOND_THE_LARGEST_SIZE)
}

/// The fewest octets of a size field that states so many `bytes`, or nothing where none can.
pub(super) fn size_octets(bytes: u64) -> Option<u32> {
  (1..=LONGEST_SIZE).find(|octets| bytes <= largest_size(*octets))
}

/// The bytes of an element whose ID has so many octets and whose data have so many bytes.
pub(super) fn element(identifier: u64, data: u64) -> u64 {
  let size = size_octets(data).unwrap_or(LONGEST_SIZE);
  identifier.saturating_add(u64::from(size)).saturating_add(data)
}

fn sum(elements: impl IntoIterator<Item = u64>) -> u64 {
  elements.into_iter().fold(0, u64::saturating_add)
}

/// The bytes of `number`, none for 0, which an element without data can have.
pub(super) fn number(number: u64) -> u64 {
  u64::from(u64::BITS.saturating_sub(number.leading_zeros()).div_ceil(u8::BITS))
}

/// The bytes of a value that has a default, where the file stores it.
pub(super) fn setting(identifier: u64, value: Option<&StoredValue<u64>>) -> u64 {
  let stored = value.filter(|value| value.is_stored());
  stored.map_or(0, |value| element(identifier, number(*value.value()).max(1)))
}

/// The bytes of a text in either form.
pub(super) fn text(identifier: u64, decoded: Option<&str>, undecoded: Option<&UndecodedText>) -> u64 {
  let decoded = decoded.map(str::len);
  let length = decoded.or_else(|| undecoded.map(|text| text.data().len()));
  length.map_or(0, |length| element(identifier, widen(length)))
}

/// The bytes of both elements of a link.
fn link(link: Option<&LinkedSegment>) -> impl Iterator<Item = u64> {
  let filename = |link: &LinkedSegment| text(THREE_OCTETS, link.filename(), link.undecoded_filename());
  let identifier = link.and_then(LinkedSegment::unique_identifier);
  let identifier = identifier.map(|_| element(THREE_OCTETS, widen(IDENTIFIER_BYTES)));
  identifier.into_iter().chain(link.map(filename))
}

/// The bytes of a `Duration`. One without data is a 0 of double precision (`containers/matroska/ebml/value.rs`), so a 0
/// of single precision has its bytes (the review of plan revision 319).
pub(super) fn duration(value: &FloatingPointValue) -> u64 {
  let bits = match value.width() {
    FloatingPointWidth::Single => u32::BITS,
    FloatingPointWidth::Double if value.bits() != 0 => u64::BITS,
    // One of a newer version has a length that only that version knows.
    _ => 0,
  };
  element(TWO_OCTETS, u64::from(bits.div_ceil(u8::BITS)))
}

/// The bytes of what the details have of a `TrackEntry`.
pub(super) fn field_sizes(track: &MatroskaTrackDetails) -> impl Iterator<Item = u64> {
  let unique = track
    .track_unique_identifier()
    .map(|own| own.as_str().parse().unwrap_or(0));
  let codec = track
    .codec_identifier_data()
    .map(<[u8]>::len)
    .or_else(|| track.codec_identifier().map(str::len));
  let own = |identifier: u64, value: Option<u64>| value.map_or(0, |value| element(identifier, number(value)));
  let fields = [
    own(ONE_OCTET, track.track_number()),
    own(TWO_OCTETS, unique),
    own(ONE_OCTET, track.track_type()),
    codec.map_or(0, |length| element(ONE_OCTET, widen(length))),
    text(THREE_OCTETS, track.codec_name(), track.undecoded_codec_name()),
  ];
  let flags = track.flags().filter_map(|flag| flag.bytes());
  fields.into_iter().chain(flags).filter(|bytes| *bytes > 0)
}

pub(super) fn fields(track: &MatroskaTrackDetails) -> u64 {
  sum(field_sizes(track))
}

/// The bytes of the `TrackEntry` with that.
pub(super) fn entry(track: &MatroskaTrackDetails) -> u64 {
  element(ONE_OCTET, fields(track))
}

impl MatroskaDetails {
  /// The bytes in the EBML header of what the details have of it, among it so many `versions` whose length no number has.
  pub(super) fn header(&self, versions: u64) -> u64 {
    sum([
      element(TWO_OCTETS, widen(self.document_type().len())),
      setting(TWO_OCTETS, self.document_type_version()),
      setting(TWO_OCTETS, self.document_type_read_version()),
      versions.saturating_mul(element(TWO_OCTETS, BEYOND_A_NUMBER)),
    ])
  }

  /// The fewest bytes ahead of the first segment's data: that header and the one of the `Segment`.
  pub(super) fn ahead(&self, versions: u64) -> u64 {
    element(FOUR_OCTETS, self.header(versions)).saturating_add(LEAST_MASTER)
  }

  /// The bytes of each element of the `Info` that the details have something of.
  pub(super) fn elements_of_the_information(&self) -> impl Iterator<Item = u64> {
    let stored = [
      setting(THREE_OCTETS, self.timestamp_scale()),
      self.stored_duration().map_or(0, duration),
      self.date_utc().map_or(0, |date| {
        element(TWO_OCTETS, if date == 0 { 0 } else { widen(size_of::<i64>()) })
      }),
      text(TWO_OCTETS, self.title(), self.undecoded_title()),
      text(
        TWO_OCTETS,
        self.muxing_application(),
        self.undecoded_muxing_application(),
      ),
      text(
        TWO_OCTETS,
        self.writing_application(),
        self.undecoded_writing_application(),
      ),
    ];
    let identifiers = self
      .segment_unique_identifier()
      .into_iter()
      .chain(self.segment_families())
      .map(|_| element(TWO_OCTETS, widen(IDENTIFIER_BYTES)));
    let links = [self.previous_segment(), self.next_segment()]
      .into_iter()
      .flat_map(link);
    stored.into_iter().chain(identifiers).chain(links)
  }

  /// The bytes of the longest element that a probe of an error can have kept last. An `Info` that holds nothing is one.
  pub(super) fn longest_element(&self) -> u64 {
    let versions = self.versions_read();
    let all = versions.chain(self.elements_of_the_information()).chain([LEAST_MASTER]);
    all.max().unwrap_or_default()
  }

  /// The bytes of each version that the details have, where a default is one of the header's end or of an element without
  /// data.
  fn versions_read(&self) -> impl Iterator<Item = u64> {
    let versions = [self.document_type_version(), self.document_type_read_version()];
    let own = versions.into_iter().flatten();
    own.map(|version| setting(TWO_OCTETS, Some(version)).max(LEAST_SETTING))
  }

  /// The fewest bytes of the `Info`, or none where the details have nothing of one.
  pub(super) fn information(&self) -> u64 {
    let stored = sum(self.elements_of_the_information());
    // The default of the scale stands once an `Info` was read whole.
    let has_one = stored > 0 || self.timestamp_scale().is_some();
    if has_one { element(FOUR_OCTETS, stored) } else { 0 }
  }

  /// The fewest bytes that a probe had read once it kept what the details of an error have. The type comes from
  /// detection.
  pub(super) fn read_ahead_of_the_tracks(&self) -> u64 {
    match (self.information(), sum(self.versions_read())) {
      (0, 0) => 0,
      (0, own) => own.saturating_add(LEAST_MASTER),
      (information, _) => information.saturating_add(self.ahead(0)),
    }
  }

  /// The fewest bytes of the first segment's data in a report, which has its `Tracks`.
  pub(super) fn contents(&self) -> u64 {
    let entries = sum(self.tracks().iter().map(entry));
    self.information().saturating_add(element(FOUR_OCTETS, entries))
  }
}

#[cfg(test)]
mod tests {
  use super::{element, largest_size, number, size_octets};

  #[test]
  fn a_size_has_as_many_octets_as_its_value_needs() {
    for (bytes, octets) in [
      (0, Some(1)),
      (126, Some(1)),
      (127, Some(2)),
      (16_382, Some(2)),
      (16_383, Some(3)),
      ((1 << 49) - 2, Some(7)),
      ((1 << 49) - 1, Some(8)),
      ((1 << 56) - 2, Some(8)),
      ((1 << 56) - 1, None),
      (u64::MAX, None),
    ] {
      assert_eq!(size_octets(bytes), octets, "{bytes}");
    }
    assert_eq!(largest_size(8), (1 << 56) - 2);
    assert_eq!(element(2, 127), 131);
    assert_eq!(element(1, u64::MAX), u64::MAX);
  }

  #[test]
  fn a_number_has_as_many_bytes_as_its_value_needs() {
    for (value, bytes) in [(0, 0), (1, 1), (255, 1), (256, 2), (u64::MAX, 8)] {
      assert_eq!(number(value), bytes, "{value}");
    }
  }
}
