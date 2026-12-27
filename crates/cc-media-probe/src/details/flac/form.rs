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

//! The form of `FlacDetails` (`json-output.md` section 8): its `kind`, `flac`, each field that was read, in the form
//! of its type, so the total samples, stored at 64 bits, is a decimal string and the MD5 checksum lowercase
//! hexadecimal, and the three lists of every detail. Reading refuses details that no FLAC header gives.

use super::constants::{
  BITS_PER_SAMPLE_MINUS_ONE_MEMBER, CHANNEL_MASK_MEMBER, CONFIGURATION_FLAGS_MEMBER, CONFIGURATION_VERSION_MEMBER,
  FLAC_DETAILS_MESSAGE, MAXIMUM_BITS_PER_SAMPLE_MINUS_ONE, MAXIMUM_BLOCK_SIZE_MEMBER, MAXIMUM_CONFIGURATION_FLAGS,
  MAXIMUM_FRAME_SIZE, MAXIMUM_FRAME_SIZE_MEMBER, MAXIMUM_NUMBER_OF_CHANNELS_MINUS_ONE, MAXIMUM_SAMPLE_RATE,
  MAXIMUM_TOTAL_INTERCHANNEL_SAMPLES, MD5_CHECKSUM_MEMBER, MINIMUM_BLOCK_SIZE_MEMBER, MINIMUM_FRAME_SIZE_MEMBER,
  NUMBER_OF_CHANNELS_MINUS_ONE_MEMBER, SAMPLE_RATE_MEMBER, TOTAL_INTERCHANNEL_SAMPLES_MEMBER,
};
use super::flac_details::{FlacDetails, KeptDetails};
use super::values::FlacValues;
use crate::completeness::{HeaderState, HeaderStatus, Identification};
use crate::details::{DetailLists, DetailsKind, read_value_once, write_value};
use crate::form::Member;

impl DetailsKind for FlacDetails {
  const MEMBERS: &'static [&'static str] = &[
    CONFIGURATION_VERSION_MEMBER,
    CONFIGURATION_FLAGS_MEMBER,
    MINIMUM_BLOCK_SIZE_MEMBER,
    MAXIMUM_BLOCK_SIZE_MEMBER,
    MINIMUM_FRAME_SIZE_MEMBER,
    MAXIMUM_FRAME_SIZE_MEMBER,
    SAMPLE_RATE_MEMBER,
    NUMBER_OF_CHANNELS_MINUS_ONE_MEMBER,
    BITS_PER_SAMPLE_MINUS_ONE_MEMBER,
    TOTAL_INTERCHANNEL_SAMPLES_MEMBER,
    MD5_CHECKSUM_MEMBER,
    CHANNEL_MASK_MEMBER,
  ];

  fn unread() -> FlacDetails {
    let (values, lists) = (FlacValues::default(), DetailLists::unread());
    let kept = Box::new(KeptDetails { values, lists });
    FlacDetails { kept }
  }

  fn read_member<'input, Members: serde::de::MapAccess<'input>>(
    &mut self,
    member: Member<'_, '_, Members>,
  ) -> Result<(), Members::Error> {
    let Some(member) = self.kept.lists.read_member(member)? else {
      return Ok(());
    };
    let values = &mut self.kept.values;
    match member.name {
      CONFIGURATION_VERSION_MEMBER => {
        read_value_once(&mut values.configuration_version, CONFIGURATION_VERSION_MEMBER, member)
      }
      CONFIGURATION_FLAGS_MEMBER => {
        read_value_once(&mut values.configuration_flags, CONFIGURATION_FLAGS_MEMBER, member)
      }
      MINIMUM_BLOCK_SIZE_MEMBER => read_value_once(&mut values.minimum_block_size, MINIMUM_BLOCK_SIZE_MEMBER, member),
      MAXIMUM_BLOCK_SIZE_MEMBER => read_value_once(&mut values.maximum_block_size, MAXIMUM_BLOCK_SIZE_MEMBER, member),
      MINIMUM_FRAME_SIZE_MEMBER => read_value_once(&mut values.minimum_frame_size, MINIMUM_FRAME_SIZE_MEMBER, member),
      MAXIMUM_FRAME_SIZE_MEMBER => read_value_once(&mut values.maximum_frame_size, MAXIMUM_FRAME_SIZE_MEMBER, member),
      SAMPLE_RATE_MEMBER => read_value_once(&mut values.sample_rate, SAMPLE_RATE_MEMBER, member),
      NUMBER_OF_CHANNELS_MINUS_ONE_MEMBER => read_value_once(
        &mut values.number_of_channels_minus_one,
        NUMBER_OF_CHANNELS_MINUS_ONE_MEMBER,
        member,
      ),
      BITS_PER_SAMPLE_MINUS_ONE_MEMBER => read_value_once(
        &mut values.bits_per_sample_minus_one,
        BITS_PER_SAMPLE_MINUS_ONE_MEMBER,
        member,
      ),
      TOTAL_INTERCHANNEL_SAMPLES_MEMBER => read_value_once(
        &mut values.total_interchannel_samples,
        TOTAL_INTERCHANNEL_SAMPLES_MEMBER,
        member,
      ),
      MD5_CHECKSUM_MEMBER => read_value_once(&mut values.md5_checksum, MD5_CHECKSUM_MEMBER, member),
      _ => read_value_once(&mut values.channel_mask, CHANNEL_MASK_MEMBER, member),
    }
  }

  /// The three lists are required, and the fields must be ones that a FLAC header gives together.
  fn whole(self) -> Result<FlacDetails, &'static str> {
    if !self.kept.lists.is_whole() {
      return Err(crate::form::KIND_MESSAGE);
    }
    given_together(&self.kept.values)
      .then_some(self)
      .ok_or(FLAC_DETAILS_MESSAGE)
  }

  fn write_members<Map: serde::ser::SerializeMap>(&self, map: &mut Map) -> Result<(), Map::Error> {
    self.kept.lists.write(map)?;
    let values = &self.kept.values;
    write_value(map, CONFIGURATION_VERSION_MEMBER, values.configuration_version.as_ref())?;
    write_value(map, CONFIGURATION_FLAGS_MEMBER, values.configuration_flags.as_ref())?;
    write_value(map, MINIMUM_BLOCK_SIZE_MEMBER, values.minimum_block_size.as_ref())?;
    write_value(map, MAXIMUM_BLOCK_SIZE_MEMBER, values.maximum_block_size.as_ref())?;
    write_value(map, MINIMUM_FRAME_SIZE_MEMBER, values.minimum_frame_size.as_ref())?;
    write_value(map, MAXIMUM_FRAME_SIZE_MEMBER, values.maximum_frame_size.as_ref())?;
    write_value(map, SAMPLE_RATE_MEMBER, values.sample_rate.as_ref())?;
    write_value(
      map,
      NUMBER_OF_CHANNELS_MINUS_ONE_MEMBER,
      values.number_of_channels_minus_one.as_ref(),
    )?;
    write_value(
      map,
      BITS_PER_SAMPLE_MINUS_ONE_MEMBER,
      values.bits_per_sample_minus_one.as_ref(),
    )?;
    write_value(
      map,
      TOTAL_INTERCHANNEL_SAMPLES_MEMBER,
      values.total_interchannel_samples.as_ref(),
    )?;
    write_value(map, MD5_CHECKSUM_MEMBER, values.md5_checksum.as_ref())?;
    write_value(map, CHANNEL_MASK_MEMBER, values.channel_mask.as_ref())
  }
}

impl FlacDetails {
  /// Whether the details may stand beside a header of `status`, as a FLAC header gives them, as the second review of
  /// plan Phase 4, task 1, asked and the maintainer chose on 2026-12-10: the identification `unsupported_version` with
  /// a configuration of another version and no other field, since a reader without support for that version "shall
  /// not read the fields after this" (`xiph-flac-in-isobmff` 3.3.2); a parsed header's streaminfo read whole, since the
  /// last block comes after it; a header partially parsed for lack of bytes with a field read; a malformed header with
  /// the fields read before what broke the syntax; and every other known state, in which the parser read no field,
  /// with none. A state or an identification of a newer version is not checked, and neither is what a parser gives
  /// beside another version, which a newer writer that reads that version reports, as the maintainer chose at the
  /// review of revision 163 of that task.
  pub(crate) fn fits_status(&self, status: &HeaderStatus) -> bool {
    let values = &self.kept.values;
    let other_version = values.configuration_version.is_some_and(|version| version != 0);
    let read = *values != FlacValues::default();
    match (status.state(), status.identification()) {
      (HeaderState::Identified, Some(Identification::UnsupportedVersion)) => values.another_version_alone(),
      (HeaderState::Identified, Some(Identification::Unrecognized(_)))
      | (HeaderState::Unrecognized(_) | HeaderState::Malformed, _) => true,
      (HeaderState::Parsed | HeaderState::PartiallyParsedByDesign, _) if other_version => true,
      (HeaderState::Parsed, _) => values.md5_checksum.is_some(),
      (HeaderState::PartiallyParsedForLackOfBytes, _) => read,
      _ => !read,
    }
  }
}

/// Whether a FLAC header gives `values` together, as the reading of the review of plan Phase 3, task 6, asks of
/// every record: each value within the bits that its field codes, and flags only beside a version, which the full box
/// header gives before them. Beside version 0, or without the box: the streaminfo's fields a prefix of their order,
/// since a cut keeps the fields before it; the sample rate and the number of channels together, since they end in the
/// same byte, as the second review of plan Phase 4, task 1, asked; the flags beside a streaminfo field of version 0,
/// since they come before the blocks, as the review of that task asked; and a channel mask only beside a streaminfo
/// read whole, which the Vorbis comment block follows (RFC 9639 sections 8.1, 8.2 and 8.6.2). Another version is
/// defined for "incompatible changes" (`xiph-flac-in-isobmff` 3.3.2), so beside it only the forms are checked, as the
/// maintainer chose at the review of revision 163 of that task: a newer writer that reads it reports its fields.
fn given_together(values: &FlacValues) -> bool {
  let within = values
    .configuration_flags
    .is_none_or(|flags| flags <= MAXIMUM_CONFIGURATION_FLAGS)
    && values.minimum_frame_size.is_none_or(|size| size <= MAXIMUM_FRAME_SIZE)
    && values.maximum_frame_size.is_none_or(|size| size <= MAXIMUM_FRAME_SIZE)
    && values.sample_rate.is_none_or(|rate| rate <= MAXIMUM_SAMPLE_RATE)
    && values
      .number_of_channels_minus_one
      .is_none_or(|channels| channels <= MAXIMUM_NUMBER_OF_CHANNELS_MINUS_ONE)
    && values
      .bits_per_sample_minus_one
      .is_none_or(|bits| bits <= MAXIMUM_BITS_PER_SAMPLE_MINUS_ONE)
    && values
      .total_interchannel_samples
      .is_none_or(|total| total <= MAXIMUM_TOTAL_INTERCHANNEL_SAMPLES);
  let read = [
    values.minimum_block_size.is_some(),
    values.maximum_block_size.is_some(),
    values.minimum_frame_size.is_some(),
    values.maximum_frame_size.is_some(),
    values.sample_rate.is_some(),
    values.number_of_channels_minus_one.is_some(),
    values.bits_per_sample_minus_one.is_some(),
    values.total_interchannel_samples.is_some(),
    values.md5_checksum.is_some(),
  ];
  let prefix = read
    .iter()
    .zip(read.iter().skip(1))
    .all(|(earlier, later)| earlier >= later);
  let same_byte = values.sample_rate.is_some() == values.number_of_channels_minus_one.is_some();
  let version = values.configuration_version;
  let flags = values.configuration_flags.is_none() || version.is_some();
  let flags_before = version.is_none() || values.configuration_flags.is_some() || !read.contains(&true);
  let other_version = version.is_some_and(|version| version != 0);
  let mask = values.channel_mask.is_none() || values.md5_checksum.is_some();
  within && flags && (other_version || (prefix && same_byte && flags_before && mask))
}
