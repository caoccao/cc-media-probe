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

//! `VideoHeader`, the normalized video fields that a codec header states (field guide sections 3.1 and 5): each
//! absent where the header does not state it or where a rule withheld it. A codec record such as `vpcC` states its
//! fields as the bitstream does (field guide section 5), so every field here has the bitstream's provenance, and the
//! container sets them beside its own declarations by the field guide's precedence (plan Phase 4, task 6), except those
//! that `declared` marks, which a configuration states for the stream, as an H.264 record's profile and level beside
//! parameter sets that establish none (`api.md` section 11.5).

use super::Declared;
use crate::model::{
  ChromaFormat, ColorDescription, ContentLightLevel, FieldOrder, Level, MasteringDisplay, Profile, Rational, ScanType,
  Size, Tier,
};

/// The normalized video fields that a codec header states.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct VideoHeader {
  /// The codec that the header establishes where its syntax tells it apart from a codec that the container may name,
  /// as a sequence extension tells MPEG-2 video from MPEG-1 (the maintainer's choice at plan Phase 4, task 7).
  pub(crate) codec: Option<crate::Codec>,
  /// The coded profile and, where specified, its name.
  pub(crate) profile: Option<Profile>,
  /// The coded level and, where specified, its name.
  pub(crate) level: Option<Level>,
  /// The coded tier and, where specified, its name.
  pub(crate) tier: Option<Tier>,
  /// The dimensions of the coded frame, in pixels, where the header describes a whole frame.
  pub(crate) coded_size: Option<Size>,
  /// The dimensions of the frame that the decoder outputs before any container cropping, in pixels.
  pub(crate) visible_size: Option<Size>,
  /// The shape of a visible pixel, width over height, where the header states it.
  pub(crate) pixel_aspect_ratio: Option<Rational>,
  /// The shape of the displayed picture, width over height, where the header states it.
  pub(crate) display_aspect_ratio: Option<Rational>,
  /// The bits of every component, where all components share one precision.
  pub(crate) bit_depth: Option<u64>,
  /// How the chroma is subsampled.
  pub(crate) chroma_format: Option<ChromaFormat>,
  /// Whether the pictures are progressive or interlaced.
  pub(crate) scan_type: Option<ScanType>,
  /// Which field of an interlaced picture is displayed first.
  pub(crate) field_order: Option<FieldOrder>,
  /// The ITU-T H.273 code points and the range that the header states.
  pub(crate) color: Option<ColorDescription>,
  /// The display on which the video was mastered, each value of the provenance `Bitstream`.
  pub(crate) mastering_display: Option<MasteringDisplay>,
  /// The bounds of the content's light level, each of the provenance `Bitstream`.
  pub(crate) content_light_level: Option<ContentLightLevel>,
  /// The constant frame rate that the header states, in frames per second.
  pub(crate) frame_rate: Option<Rational>,
  /// Whether the pictures carry an alpha channel of their own.
  pub(crate) embedded_alpha: Option<bool>,
  /// The fields whose value a configuration declares rather than the bitstream states, with the provenance `Declared`.
  pub(crate) declared: Declared,
}
