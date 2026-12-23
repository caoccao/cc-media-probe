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

/// Gives, inside a header's `Fields`, its `build` through `$mapped`, which reads the sets again for the details first
/// and maps the fields that they give.
macro_rules! built_from_sets {
  ($mapped:path) => {
    fn build(
      &self,
      ending: &$crate::codecs::Assembled<Self, ()>,
      bytes: &[u8],
      budget: &mut $crate::input::Budget,
      _stream: usize,
    ) -> Result<$crate::codecs::reading::Mapped, $crate::Limit> {
      $mapped(self, ending, bytes, budget)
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

pub(crate) use {built_from_sets, header_of_sets};
