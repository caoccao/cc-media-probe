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

//! The fields a codec header can give together, including a prefix left by a cut and the common
//! version rule for a newer writer (JSON guide section 8).

use crate::completeness::{HeaderState, HeaderStatus, Identification};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
  Invalid,
  Empty,
  Prefix,
  /// A valid prefix that a cut alone leaves: no malformed syntax ends a header where it ends, as no bound of an AV1
  /// sequence header stops its reader at its last field (the review of revision 204 of plan Phase 4, task 6, part 6b).
  Cut,
  /// A valid prefix whose last field already proves malformed syntax.
  Malformed,
  Complete,
  /// All currently supported fields are present. A later writer may read the deferred syntax.
  Partial,
  /// This writer stopped at deferred syntax before a known required field.
  Deferred,
  /// This writer stopped by design at deferred syntax after every field before it, which no cut leaves, as an H.264
  /// walk that gives a count of 0 does (the maintainer's choice at the review of revision 235 of plan Phase 4, task 8).
  DeferredWhole,
  /// The last field of a header was read, after which no lack of bytes stops this reader: the final word of a frame
  /// header, even if payload signaling is still unresolved, or the last part of a subtitle header (plan Phase 4, task
  /// 10).
  Frame {
    partial: bool,
    /// The stored fields can justify a stricter writer's damage report.
    forbidden: bool,
  },
  /// The parts of a WebVTT header text, each of which a whole header may lack, so that no part that is absent tells a
  /// header that was read whole from one that was not. A text that is cut gives no part, so that none stands beside a
  /// lack of bytes (plan Phase 4, task 10).
  Optional {
    /// Whether every part is absent.
    empty: bool,
  },
  /// A later version. Only a parser that stopped at its version may report `unsupported_version`.
  Future {
    stopped: bool,
  },
  /// A later version's prefix that lacks part of what its own fields declare: a parser that stopped at its version, a
  /// cut or malformed syntax leaves it, but no writer that parsed the header whole.
  FuturePrefix,
}

impl Shape {
  /// Whether a stored quantity fits its unsigned field, narrower than its Rust representation.
  pub(crate) fn fits_width(value: Option<impl Into<u32>>, width: u32) -> bool {
    value.is_none_or(|value| value.into().checked_shr(width).unwrap_or_default() == 0)
  }

  pub(crate) fn fits(self, status: &HeaderStatus) -> bool {
    if self == Self::Invalid {
      return false;
    }
    if let Self::Optional { empty } = self {
      let newer = matches!(status.state(), HeaderState::Unrecognized(_))
        || matches!(status.identification(), Some(Identification::Unrecognized(_)));
      return match status.state() {
        HeaderState::Parsed | HeaderState::Malformed => true,
        HeaderState::PartiallyParsedForLackOfBytes => false,
        _ => empty || newer,
      };
    }
    match (status.state(), status.identification()) {
      (HeaderState::Identified, Some(Identification::UnsupportedVersion)) => {
        matches!(self, Self::Future { stopped: true } | Self::FuturePrefix)
      }
      (HeaderState::Identified, Some(Identification::Unrecognized(_))) | (HeaderState::Unrecognized(_), _) => true,
      (HeaderState::Malformed, _) => !matches!(self, Self::Frame { forbidden: false, .. } | Self::Cut),
      (HeaderState::Parsed | HeaderState::PartiallyParsedByDesign, _) if matches!(self, Self::Future { .. }) => true,
      (HeaderState::PartiallyParsedByDesign, _) => {
        matches!(
          self,
          Self::Partial | Self::Deferred | Self::DeferredWhole | Self::Frame { partial: true, .. }
        )
      }
      (HeaderState::Parsed, _) => matches!(self, Self::Complete | Self::Partial | Self::Frame { .. }),
      (HeaderState::PartiallyParsedForLackOfBytes, _) => !matches!(
        self,
        Self::Empty | Self::Malformed | Self::DeferredWhole | Self::Frame { .. }
      ),
      _ => self == Self::Empty,
    }
  }

  /// The shape of a configuration record's fields, `Empty` where the details hold none, beside those of a header that
  /// follows it, a VP8 or VP9 frame beside its `vpcC` box or an AV1 sequence header after its configuration record:
  /// either alone, or the header's after a record read whole, which a newer reader may have done with a record of a
  /// newer version, whatever members this version knows of it (`json-output.md` section 9). A header after a newer
  /// record keeps the completeness that it has alone, as an E-AC-3 record after a newer one does: whole, it reads as the
  /// newer version does, and cut, or stopped at a later version of its own, as it does alone (the review of revision
  /// 200 of plan Phase 4, task 6, part 6a).
  pub(crate) fn beside_configuration(configuration: Self, header: Self) -> Self {
    match (configuration, header) {
      (Self::Invalid, _) | (_, Self::Invalid) => Self::Invalid,
      (configuration, Self::Empty) => configuration,
      (Self::Future { .. }, Self::Complete) => Self::Future { stopped: false },
      // A header cut, malformed or of a later version keeps that completeness after any record read whole (the review
      // of revision 202 of plan Phase 4, task 6, part 6b).
      (Self::Empty | Self::Complete | Self::Future { .. }, header) => header,
      _ => Self::Invalid,
    }
  }

  /// Whether a record whose fields have this shape follows the rules of its own members, alone as inside its details,
  /// or else `message` (`json-output.md` section 2, "Alone or nested").
  #[cfg(feature = "serde")]
  pub(crate) fn alone(self, message: &'static str) -> Result<(), &'static str> {
    (self != Self::Invalid).then_some(()).ok_or(message)
  }

  /// An impossible declared size must be the last field of an otherwise valid prefix.
  pub(crate) fn at_bad_size(self, following_field: bool) -> Self {
    if self == Self::Prefix && !following_field {
      Self::Malformed
    } else {
      Self::Invalid
    }
  }

  /// Check a field sequence at byte boundaries, starting after any synchronization bits.
  /// A zero width excludes the field on the selected branch. A missing required field
  /// must need another byte, even if its first bits share the byte just read.
  pub(crate) fn bit_sequence(start: u32, fields: &[(u32, bool)]) -> Self {
    Self::bit_sequence_with_suffix(start, fields, &[], false)
  }

  /// A later writer may reach a suffix across a variable-length element this reader
  /// does not describe. Check the known fields in order without assuming a bit offset
  /// for the first field after that element.
  pub(crate) fn bit_sequence_with_suffix(
    start: u32,
    fields: &[(u32, bool)],
    suffix: &[(u32, bool)],
    gap: bool,
  ) -> Self {
    let mut end = start;
    let mut cut = false;
    for (index, &(width, present)) in fields.iter().chain(suffix).enumerate() {
      if present {
        if width == 0 || cut {
          return Self::Invalid;
        }
        end = end.saturating_add(width);
      } else if width != 0 && !cut {
        // With no fields, the cut can be inside the synchronization bits themselves.
        let aligned = !gap || index < fields.len();
        if aligned && end != start && end.saturating_add(width).div_ceil(u8::BITS) == end.div_ceil(u8::BITS) {
          return Self::Invalid;
        }
        cut = true;
      }
    }
    if end == start {
      Self::Empty
    } else if cut {
      Self::Prefix
    } else {
      Self::Complete
    }
  }

  /// A complete sequence, a leading prefix, or no fields. An isolated later field is never a prefix.
  pub(crate) fn sequence(read: &[bool]) -> Self {
    if read.iter().skip_while(|&&field| field).any(|&field| field) {
      Self::Invalid
    } else if read.first() != Some(&true) {
      Self::Empty
    } else if read.last() == Some(&true) {
      Self::Complete
    } else {
      Self::Prefix
    }
  }
}
