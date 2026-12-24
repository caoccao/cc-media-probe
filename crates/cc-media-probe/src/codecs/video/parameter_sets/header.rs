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

//! What the header of a codec with parameter sets gives the shared traits, once for H.264 and H.265 (R36): its mapping,
//! which reads the sets of a configuration record of ISO/IEC 14496-15 again from the record's bytes, and its place
//! among the record's NAL units.

/// Gives, inside a header's `Fields`, its `build` through the mapping of its source alone, which reads the sets again
/// for the details first and maps the fields that they give; the room of the sets that its walk keeps outside itself,
/// its member `sets`, which a configuration record's walk does without, since the details read the record's sets again
/// from its bytes; and what a sample and a packet are to it: a sample is the header of no stream alone, since its
/// stream has a configuration record, so that the step of `combine` tells how the header ended, and marks the limit
/// that ended it, and a packet's walk starts afresh from its first byte, whatever the last packet left, as a parameter
/// set that its end cut, since units are never concatenated across packets (the review of revision 216 of plan Phase 4,
/// task 8).
macro_rules! built_from_sets {
  () => {
    fn build(
      &self,
      ending: &$crate::codecs::Assembled<Self, ()>,
      bytes: &[u8],
      budget: &mut $crate::input::Budget,
      _stream: usize,
    ) -> Result<$crate::codecs::reading::Mapped, $crate::Limit> {
      $crate::codecs::video::parameter_sets::source::mapped(self, ending, bytes, budget)
    }

    fn reserve(&mut self, budget: &mut $crate::input::Budget) -> Result<(), $crate::Limit> {
      match self.format {
        Some(Format::ConfigurationRecord(_)) => Ok(()),
        _ => self.sets.reserve(budget),
      }
    }

    fn release(&mut self, budget: &mut $crate::input::Budget) {
      self.sets.release(budget);
    }

    fn hand_over(&mut self, to: &mut Self) {
      self.sets.hand_over(&mut to.sets);
    }

    fn concludes(format: Format) -> bool {
      !matches!(format, Format::LengthPrefixed { .. })
    }

    fn next_packet(&self) -> Self {
      self.format.map_or_else(|| self.clone(), Self::initial)
    }
  };
}

/// Gives `$header` its place among a record's units, from its members `remaining`, `judged`, `begun` and `resume`, each
/// unit's header a `$unit` of `$bytes` bytes; and a mapping without its details that gives no field, since the fields
/// come from the sets that the details read again, through `build`.
macro_rules! header_of_sets {
  ($header:ident, $unit:ty, $bytes:expr) => {
    impl $crate::codecs::video::parameter_sets::record::UnitWalk for $header {
      type Header = $unit;
      const HEADER_BYTES: usize = $bytes;

      fn place(&mut self) -> $crate::codecs::video::parameter_sets::record::Place<'_, $unit> {
        $crate::codecs::video::parameter_sets::record::Place {
          remaining: &mut self.remaining,
          judged: &mut self.judged,
          begun: &mut self.begun,
          resume: &mut self.resume,
        }
      }
    }

    impl $crate::codecs::reading::MapHeader for $header {
      type Output = $crate::codecs::VideoHeader;

      fn map(
        &self,
        _complete: bool,
        _findings: &mut Vec<$crate::codecs::CodecFinding>,
        _budget: Option<&mut $crate::input::Budget>,
      ) -> Result<Self::Output, $crate::Limit> {
        Ok(Self::Output::default())
      }
    }
  };
}

/// Gives, inside a header's `FromSets`, the representation of its `format` and its mapping, `$mapped`.
macro_rules! joined_from_sets {
  ($mapped:path) => {
    fn representation(&self) -> Option<$crate::codecs::video::parameter_sets::source::Representation> {
      use $crate::codecs::video::parameter_sets::source::Representation;
      self.format.map(|format| match format {
        Format::ConfigurationRecord(_) => Representation::Record,
        Format::LengthPrefixed { .. } => Representation::Sample,
        Format::ByteStream => Representation::Stream,
      })
    }

    fn source_mapped(
      source: &Source<'_>,
      resolution: &Resolution,
      ending: &$crate::codecs::Assembled<Self, ()>,
      budget: &mut $crate::input::Budget,
    ) -> Result<$crate::codecs::reading::Mapped, $crate::Limit> {
      $mapped(source, resolution, ending, budget)
    }
  };
}

pub(crate) use {built_from_sets, header_of_sets, joined_from_sets};
