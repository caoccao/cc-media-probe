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

//! The values that a loop of a parameter set reads, in their order, in storage of a fixed size that a parser's
//! continuation can copy, as the maintainer chose at plan Phase 4, task 8, for the coded picture buffers of an H.264
//! HRD, which are at most 32 since `cpb_cnt_minus1` lies in 0 to 31 (ITU-T H.264, section E.2.2), and which the
//! temporal sub-layers of an H.265 HRD take too, at most 7 (ITU-T H.265, section 7.4.3.2.1); written as a JSON array.

/// The values read of a loop, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Entries<Item, const MOST: usize> {
  /// The values, those after `length` left at their default.
  items: [Item; MOST],
  /// The values read.
  length: u8,
}

impl<Item: Copy + Default, const MOST: usize> Default for Entries<Item, MOST> {
  fn default() -> Self {
    Self {
      items: [Item::default(); MOST],
      length: 0,
    }
  }
}

impl<Item: Copy + Default, const MOST: usize> Entries<Item, MOST> {
  /// The values read, in order.
  pub(crate) fn as_slice(&self) -> &[Item] {
    self.items.get(..usize::from(self.length)).unwrap_or_default()
  }

  /// Adds `value` after the values read; none is added once the storage is full.
  #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
  pub(crate) fn push(&mut self, value: Item) {
    if let Some(slot) = self.items.get_mut(usize::from(self.length)) {
      *slot = value;
      self.length = self.length.saturating_add(1);
    }
  }

  /// Puts `value` in the place of the last value read, whose fields a reader keeps as it reads them.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn replace_last(&mut self, value: Item) {
    let last = usize::from(self.length).checked_sub(1);
    if let Some(slot) = last.and_then(|last| self.items.get_mut(last)) {
      *slot = value;
    }
  }

  /// The entries of `values`, none where they are more than the storage holds.
  #[cfg(feature = "serde")]
  fn of(values: &[Item]) -> Option<Self> {
    let mut entries = Self::default();
    if values.len() > MOST {
      return None;
    }
    for &value in values {
      entries.push(value);
    }
    Some(entries)
  }
}

#[cfg(feature = "serde")]
impl<Item: Copy + Default + serde::Serialize, const MOST: usize> serde::Serialize for Entries<Item, MOST> {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    serializer.collect_seq(self.as_slice())
  }
}

#[cfg(feature = "serde")]
impl<'input, Item: Copy + Default + serde::Deserialize<'input>, const MOST: usize> serde::Deserialize<'input>
  for Entries<Item, MOST>
{
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    let values = Vec::<Item>::deserialize(deserializer)?;
    Self::of(&values).ok_or_else(|| <Input::Error as serde::de::Error>::custom(super::constants::ENTRIES_MESSAGE))
  }
}
