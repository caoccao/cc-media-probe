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

//! The Vorbis comment metadata block's part in a FLAC codec header (RFC 9639 sections 8.6 and 8.6.2): only its
//! `WAVEFORMATEXTENSIBLE_CHANNEL_MASK` fields, which can override the default channel layout. Its other fields are
//! tags, which the phase that reports a FLAC stream's tags reads.

use super::constants::{CHANNEL_MASK_FIELD, FIELD_SEPARATOR, MASK_PREFIX, MASK_RADIX};
use super::types::Continuation;
use crate::tags::comment_fields;

/// What a Vorbis comment field says of the channel mask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MaskField {
  /// The field is another one.
  Other,
  /// The field states this mask.
  Mask(u32),
  /// The field is a channel mask field whose value is no mask.
  Invalid,
  /// The field has no `=` between a name and contents, so whether it is a channel mask field is not known.
  Malformed,
}

/// Reads the Vorbis comment block `body`, held whole, into `state`: it counts the block, and keeps the first mask
/// that a channel mask field states, and whether a field holds no mask, fields differ, a field has no `=`, or the
/// block's lengths run past it.
pub(super) fn read_comment(body: &[u8], state: &mut Continuation) {
  let comments = &mut state.comments;
  comments.blocks = comments.blocks.saturating_add(1);
  let Ok(fields) = comment_fields(body) else {
    comments.damaged = true;
    return;
  };
  for field in fields {
    let Ok(field) = field else {
      comments.damaged = true;
      continue;
    };
    match (mask_field(field), state.values.channel_mask) {
      (MaskField::Other, _) => {}
      (MaskField::Invalid, _) => comments.fields.invalid_mask = true,
      (MaskField::Malformed, _) => comments.fields.malformed = true,
      (MaskField::Mask(mask), None) => state.values.channel_mask = Some(mask),
      (MaskField::Mask(mask), Some(first)) => comments.fields.differing_masks |= mask != first,
    }
  }
}

/// What `field` says of the channel mask: "Each field consists of a field name and field contents, separated by an =
/// character", and the name holds no `=` (RFC 9639 section 8.6), so a field without one is malformed, as the second
/// review of plan Phase 4, task 1, asked; "Parsing of `WAVEFORMATEXTENSIBLE_CHANNEL_MASK` fields MUST be
/// case-insensitive for both the field name and the field contents", the mask "is stored with a hexadecimal
/// representation preceded by 0x", and it "MAY be padded with zeros" (section 8.6.2), so a mask is `0x` and at least
/// one hexadecimal digit, of a value within the 32 bits of the WAVEFORMATEXTENSIBLE mask.
fn mask_field(field: &[u8]) -> MaskField {
  let separator = field.iter().position(|&byte| byte == FIELD_SEPARATOR);
  let Some((name, contents)) = separator.and_then(|separator| field.split_at_checked(separator)) else {
    return MaskField::Malformed;
  };
  if !name.eq_ignore_ascii_case(CHANNEL_MASK_FIELD) {
    return MaskField::Other;
  }
  let value = contents.strip_prefix(&[FIELD_SEPARATOR]).unwrap_or_default();
  mask_value(value).map_or(MaskField::Invalid, MaskField::Mask)
}

/// The mask of a channel mask field's contents, or `None` for contents that are no mask.
fn mask_value(value: &[u8]) -> Option<u32> {
  let (prefix, digits) = value.split_at_checked(MASK_PREFIX.len())?;
  if !prefix.eq_ignore_ascii_case(MASK_PREFIX) || digits.is_empty() {
    return None;
  }
  digits.iter().try_fold(0_u32, |mask, &digit| {
    let digit = char::from(digit).to_digit(MASK_RADIX)?;
    mask.checked_mul(MASK_RADIX)?.checked_add(digit)
  })
}

#[cfg(test)]
mod tests {
  use super::{MaskField, mask_field, read_comment};
  use crate::codecs::audio::flac::types::Continuation;

  #[test]
  fn reads_a_mask_of_any_case_padded_with_zeros_within_32_bits() {
    // The examples of RFC 9639 section 8.6.2: a lone LFE channel, 0x8, padded as 0x0008, and 0x5003.
    assert_eq!(
      mask_field(b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x8"),
      MaskField::Mask(0x8)
    );
    assert_eq!(
      mask_field(b"waveformatextensible_channel_mask=0X0008"),
      MaskField::Mask(0x8)
    );
    assert_eq!(
      mask_field(b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x5003"),
      MaskField::Mask(0x5003)
    );
    assert_eq!(
      mask_field(b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0xffffffff"),
      MaskField::Mask(u32::MAX)
    );
    assert_eq!(
      mask_field(b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x00000000000ABC"),
      MaskField::Mask(0xabc)
    );
  }

  #[test]
  fn a_mask_field_without_a_mask_is_invalid_and_another_field_is_not_one() {
    for invalid in [
      &b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK="[..],
      b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x",
      b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=8",
      b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x8g",
      b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x100000000",
      b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK= 0x8",
    ] {
      assert_eq!(mask_field(invalid), MaskField::Invalid, "{invalid:?}");
    }
    for other in [
      &b"TITLE=0x8"[..],
      b"WAVEFORMATEXTENSIBLE_CHANNEL_MASKS=0x8",
      b"WAVEFORMATEXTENSIBLE_CHANNEL_MAS=0x8",
      b"=WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x8",
      b"TITLE=",
    ] {
      assert_eq!(mask_field(other), MaskField::Other, "{other:?}");
    }
    // A field without the = of RFC 9639 section 8.6 is malformed, whatever its text, the mask's bare name among them.
    for malformed in [
      &b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK"[..],
      b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK0x3",
      b"TITLE",
      b"",
    ] {
      assert_eq!(mask_field(malformed), MaskField::Malformed, "{malformed:?}");
    }
  }

  /// A Vorbis comment structure of an empty vendor string and `fields`.
  fn comment(fields: &[&[u8]]) -> Vec<u8> {
    let mut bytes = vec![0, 0, 0, 0];
    bytes.extend(u32::try_from(fields.len()).unwrap().to_le_bytes());
    for field in fields {
      bytes.extend(u32::try_from(field.len()).unwrap().to_le_bytes());
      bytes.extend(*field);
    }
    bytes
  }

  #[test]
  fn keeps_the_first_mask_and_what_the_fields_break() {
    let mut state = Continuation::default();
    read_comment(
      &comment(&[b"TITLE=a", b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x3"]),
      &mut state,
    );
    assert_eq!(state.values.channel_mask, Some(3));
    assert_eq!(state.comments.blocks, 1);
    assert!(!state.comments.fields.differing_masks && !state.comments.fields.invalid_mask && !state.comments.damaged);
    // The same mask again differs in nothing; another one does.
    read_comment(&comment(&[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x0003"]), &mut state);
    assert!(!state.comments.fields.differing_masks);
    read_comment(&comment(&[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x33"]), &mut state);
    assert_eq!((state.values.channel_mask, state.comments.blocks), (Some(3), 3));
    assert!(state.comments.fields.differing_masks);
    let mut invalid = Continuation::default();
    read_comment(&comment(&[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=three"]), &mut invalid);
    assert!(invalid.comments.fields.invalid_mask);
    assert_eq!(invalid.values.channel_mask, None);
    // A field without = marks the comment, and the mask beside it is still kept.
    let mut malformed = Continuation::default();
    read_comment(
      &comment(&[
        b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK",
        b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x3",
      ]),
      &mut malformed,
    );
    assert!(malformed.comments.fields.malformed && !malformed.comments.fields.invalid_mask);
    assert_eq!(malformed.values.channel_mask, Some(3));
  }

  #[test]
  fn a_block_whose_lengths_run_past_it_is_damaged() {
    let mut state = Continuation::default();
    read_comment(&[1, 0, 0], &mut state);
    assert!(state.comments.damaged);
    let mut cut = comment(&[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x3", b"A=b"]);
    cut.pop();
    let mut field = Continuation::default();
    read_comment(&cut, &mut field);
    assert!(field.comments.damaged);
    assert_eq!(field.values.channel_mask, Some(3));
  }
}
