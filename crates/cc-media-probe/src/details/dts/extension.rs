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
//! ETSI TS 102 114 V1.6.1, sections 7.5.2 and 7.5.3, table 7-2: the fields of an extension substream's header after
//! its frame duration, in the order that the header reads them, and the sizes that they state, which must hold one
//! another. Where the fields present show a field at which the reader stops the header as malformed, that field is
//! the last kept; the time stamp and the mixing configurations, which the details do not keep, count for their fewest
//! bits, so a place that they would make the header overrun is not known (the reviews of plan Phase 4, task 5, part
//! 5c).

use super::constants::{ACTIVE_ASSET_MASK_BITS, ASSET_COUNT_PLACE, CHECK_BYTES, CORE_INDICES_BITS};
use super::least::{Least, assets_least, descriptor_bytes, descriptor_stop, mixing_least, presentations_least};
use super::record;
use super::validation::size_widths;
use super::{DtsAssetValues, DtsPresentationValues, DtsValues};
use crate::details::Shape;
use crate::details::ordered::{self, Field};
use crate::details::widths::fits_width;

/// The fields after the frame duration, in the order that the header reads them: the counts, each presentation's
/// masks, the mixing flag, each asset's size, each asset's descriptor, then each presentation's flag of a
/// backward-compatible core and its indices (table 7-2). Without the static fields, one presentation and one asset;
/// without `bStaticFieldsPresent`, none. `least` is the least end of the header's fields after
/// `bStaticFieldsPresent`, in bits from `SYNCEXTSSH`.
pub(super) fn rest(
  values: &DtsValues,
  presentations: &[DtsPresentationValues],
  assets: &[DtsAssetValues],
  least: u32,
) -> Shape {
  let Some(statics) = values.static_fields_present else {
    let any = !presentations.is_empty()
      || !assets.is_empty()
      || values.presentation_count_minus_one.is_some()
      || values.asset_count_minus_one.is_some()
      || values.mixing_metadata_enabled.is_some();
    return if any { Shape::Invalid } else { Shape::Empty };
  };
  let count = |stored: Option<u8>| {
    if statics {
      stored.map_or(0, |count| usize::from(count).saturating_add(1))
    } else {
      1
    }
  };
  let presentation_count = count(values.presentation_count_minus_one);
  let asset_count = count(values.asset_count_minus_one);
  let index = values.extension_substream_index.map_or(0, u32::from);
  let (_, size_bits) = size_widths(values);
  if presentations.len() > presentation_count
    || assets.len() > asset_count
    || presentations
      .iter()
      .any(|presentation| !fits_width(presentation.active_substream_mask, index.saturating_add(1)))
    || assets
      .iter()
      .any(|asset| !fits_width(asset.data_size_minus_one, size_bits))
  {
    return Shape::Invalid;
  }
  let presentations: Vec<_> = (0..presentation_count)
    .map(|place| presentations.get(place).copied().unwrap_or_default())
    .collect();
  let assets: Vec<_> = (0..asset_count)
    .map(|place| assets.get(place).copied().unwrap_or_default())
    .collect();
  let mut fields = vec![
    Field::when(statics, values.presentation_count_minus_one.is_some()),
    Field::when(statics, values.asset_count_minus_one.is_some()),
  ];
  let masks = fields.len();
  fields.extend(
    presentations
      .iter()
      .map(|presentation| record::presentation_mask(presentation, statics)),
  );
  fields.extend(
    presentations
      .iter()
      .map(|presentation| record::presentation_assets(presentation, statics)),
  );
  let mixing = fields.len();
  fields.push(Field::when(statics, values.mixing_metadata_enabled.is_some()));
  let sizes = fields.len();
  fields.extend(assets.iter().map(record::asset_size));
  let mut descriptors = Vec::with_capacity(assets.len());
  for asset in &assets {
    descriptors.push(fields.len());
    fields.extend(record::asset_descriptor(asset, statics));
  }
  let flags = fields.len();
  fields.extend(presentations.iter().map(record::presentation_flag));
  for presentation in &presentations {
    fields.extend(record::presentation_indices(presentation));
  }
  let shape = ordered::ordered(&fields);
  let header = Header {
    values,
    statics,
    mixing: values.mixing_metadata_enabled == Some(true),
    size_bits,
    places: Places {
      masks,
      mixing,
      sizes,
      descriptors,
      flags,
    },
  };
  let Some(place) = header.stop(&presentations, &assets, least) else {
    return shape;
  };
  if shape == Shape::Invalid || ordered::any_after(&fields, place) {
    Shape::Invalid
  } else {
    Shape::Malformed
  }
}

/// The places among the fields after the frame duration of each presentation's first mask, of the mixing flag, of
/// each asset's size, of each asset's descriptor and of each presentation's flag of a backward-compatible core.
struct Places {
  masks: usize,
  mixing: usize,
  sizes: usize,
  descriptors: Vec<usize>,
  flags: usize,
}

/// What the header's fields give its sizes.
struct Header<'values> {
  values: &'values DtsValues,
  statics: bool,
  mixing: bool,
  size_bits: u32,
  places: Places,
}

impl Header<'_> {
  /// The place of the first field present at which the reader stops the header, from the least end `least` of its
  /// fields after `bStaticFieldsPresent`: a count, a mask or the mixing flag that makes more bits due than the header
  /// holds; `nuNumAssets` where the bytes after the header cannot hold an asset of a byte for each, or an asset's size
  /// that leaves a later asset no byte (section 7.5.2, `nuAssetFsize`); a descriptor's size that the header cannot hold
  /// with the least of the fields after it, or a field of a descriptor at which the reader stops it (section 7.5.3,
  /// `nuAssetDescriptFsize`); or a set `bBcCorePresent` whose indices the header cannot hold.
  fn stop(&self, presentations: &[DtsPresentationValues], assets: &[DtsAssetValues], least: u32) -> Option<usize> {
    let header = u64::from(self.values.extension_header_size_minus_one?).saturating_add(1);
    let size = u64::from(self.values.extension_substream_size_minus_one?).saturating_add(1);
    let limit = header
      .saturating_sub(u64::from(CHECK_BYTES))
      .saturating_mul(u64::from(u8::BITS));
    let mut least = Least::new(u64::from(least), limit);
    self
      .static_stop(&mut least, presentations, assets.len(), size.saturating_sub(header))
      .and_then(|()| self.asset_stop(&mut least, assets, size.saturating_sub(header)))
      .and_then(|()| {
        presentations
          .iter()
          .map_while(|presentation| presentation.backward_compatible_core)
          .enumerate()
          .filter(|&(_, core)| core)
          .try_for_each(|(place, _)| least.promise(CORE_INDICES_BITS, self.places.flags.saturating_add(place)))
      })
      .err()
  }

  /// The stops among the static fields: the counts, each `nuActiveExSSMask` and `bMixMetadataEnbl`, in a header of
  /// `count` assets and `payload` bytes after it.
  fn static_stop(
    &self,
    least: &mut Least,
    presentations: &[DtsPresentationValues],
    count: usize,
    payload: u64,
  ) -> Result<(), usize> {
    let index = self.values.extension_substream_index.unwrap_or_default();
    if !self.statics || self.values.presentation_count_minus_one.is_none() {
      return Ok(());
    }
    least.promise(presentations_least(presentations.len(), index), 0)?; // nuNumAudioPresnt
    if self.values.asset_count_minus_one.is_none() {
      return Ok(());
    }
    if u64::try_from(count).unwrap_or(u64::MAX) > payload {
      return Err(ASSET_COUNT_PLACE);
    }
    least.promise(assets_least(count, self.size_bits), ASSET_COUNT_PLACE)?;
    for (place, presentation) in presentations.iter().enumerate() {
      let Some(mask) = presentation.active_substream_mask else {
        return Ok(());
      };
      let width = mask.count_ones().saturating_mul(ACTIVE_ASSET_MASK_BITS);
      least.promise(width, self.places.masks.saturating_add(place))?;
    }
    if self.mixing {
      least.promise(mixing_least(count), self.places.mixing)?;
    }
    Ok(())
  }

  /// The stops among the assets' sizes and descriptors, in a header of `payload` bytes after it.
  fn asset_stop(&self, least: &mut Least, assets: &[DtsAssetValues], payload: u64) -> Result<(), usize> {
    let count = u64::try_from(assets.len()).unwrap_or(u64::MAX);
    let mut total = 0_u64;
    for (place, asset) in assets.iter().enumerate() {
      let Some(data) = asset.data_size_minus_one else {
        break;
      };
      total = total.saturating_add(u64::from(data)).saturating_add(1);
      let after = count
        .saturating_sub(u64::try_from(place).unwrap_or(u64::MAX))
        .saturating_sub(1);
      if total.saturating_add(after) > payload {
        return Err(self.places.sizes.saturating_add(place));
      }
    }
    let bytes = descriptor_bytes(self.statics, self.mixing);
    for (asset, &start) in assets.iter().zip(&self.places.descriptors) {
      let Some(stored) = asset.descriptor_size_minus_one else {
        break;
      };
      let declared = u32::from(stored).saturating_add(1).saturating_mul(u8::BITS);
      least.promise(declared.saturating_sub(bytes), start)?;
      if let Some(place) = descriptor_stop(asset, self.statics, self.mixing, self.size_bits) {
        return Err(start.saturating_add(place));
      }
    }
    Ok(())
  }
}
