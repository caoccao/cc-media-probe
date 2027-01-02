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
//! hexadecimal, and the three lists of every detail. Reading refuses a value beyond the bits of its field.

use super::constants::{
  BITS_PER_SAMPLE_MINUS_ONE_MEMBER, CHANNEL_MASK_MEMBER, CONFIGURATION_FLAGS_MEMBER, CONFIGURATION_VERSION_MEMBER,
  FLAC_DETAILS_MESSAGE, MAXIMUM_BLOCK_SIZE_MEMBER, MAXIMUM_FRAME_SIZE_MEMBER, MD5_CHECKSUM_MEMBER,
  MINIMUM_BLOCK_SIZE_MEMBER, MINIMUM_FRAME_SIZE_MEMBER, NUMBER_OF_CHANNELS_MINUS_ONE_MEMBER, SAMPLE_RATE_MEMBER,
  TOTAL_INTERCHANNEL_SAMPLES_MEMBER,
};
use super::flac_details::{FlacDetails, KeptDetails};
use super::values::FlacValues;
use crate::details::{DetailLists, DetailsKind, RetainedHeader, read_value_once, write_value};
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

  /// The three lists are required, and each field is within the bits that it codes.
  fn whole(self) -> Result<FlacDetails, &'static str> {
    if !self.kept.lists.is_whole() {
      return Err(crate::form::KIND_MESSAGE);
    }
    super::form::fits(&self.kept.values)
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

impl RetainedHeader for FlacDetails {
  fn is_unread(&self) -> bool {
    self.kept.values == FlacValues::default()
  }

  #[cfg(cc_media_probe_repository)]
  fn retained_shape(&self) -> crate::details::Shape {
    super::validation::shape(&self.kept.values)
  }
}
