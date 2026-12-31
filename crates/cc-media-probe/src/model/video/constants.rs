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

//! The serialized names of the video types (`json-output.md` sections 6.1 and 6.2), and the message of a precision
//! that a component does not share.

/// The serialized name of `FrameRateMode::Constant`.
pub const CONSTANT_NAME: &str = "constant";
/// The serialized name of `FrameRateMode::Variable`.
pub const VARIABLE_NAME: &str = "variable";
/// The serialized name of `FrameRateMode::Unknown`.
pub const UNKNOWN_NAME: &str = "unknown";

/// The serialized name of `Component::Luma`.
pub const LUMA_NAME: &str = "luma";
/// The serialized name of `Component::Chroma`.
pub const CHROMA_NAME: &str = "chroma";
/// The serialized name of `Component::Red`.
pub const RED_NAME: &str = "red";
/// The serialized name of `Component::Green`.
pub const GREEN_NAME: &str = "green";
/// The serialized name of `Component::Blue`.
pub const BLUE_NAME: &str = "blue";
/// The serialized name of `Component::Alpha`.
pub const ALPHA_NAME: &str = "alpha";

/// The serialized kind of `ChromaFormat::Monochrome`.
pub const MONOCHROME_KIND: &str = "monochrome";
/// The serialized kind of `ChromaFormat::Chroma420`.
pub const CHROMA_420_KIND: &str = "chroma_420";
/// The serialized kind of `ChromaFormat::Chroma422`.
pub const CHROMA_422_KIND: &str = "chroma_422";
/// The serialized kind of `ChromaFormat::Chroma444`.
pub const CHROMA_444_KIND: &str = "chroma_444";
/// The serialized kind of `ChromaFormat::Chroma411`.
pub const CHROMA_411_KIND: &str = "chroma_411";
/// The serialized kind of `ChromaFormat::Other`, also the name of the member that holds the subsampling.
pub const OTHER_KIND: &str = "other";

/// A progressive picture has no fields to put in display order (field guide section 3.4).
#[cfg(feature = "serde")]
pub const PROGRESSIVE_ORDER_MESSAGE: &str = "progressive video has a field order";

/// A bitstream depth for alpha implies an embedded plane (field guide section 3.4).
#[cfg(feature = "serde")]
pub const ALPHA_DEPTH_MESSAGE: &str = "the bitstream gives an alpha depth without embedded alpha";

/// A monochrome bitstream has no chroma plane (field guide section 3.4).
#[cfg(feature = "serde")]
pub const MONOCHROME_DEPTH_MESSAGE: &str = "the bitstream gives a chroma depth for monochrome video";

/// The serialized kind and member of `ChromaFormat::Asymmetric`.
pub const ASYMMETRIC_KIND: &str = "asymmetric";

/// The luma intervals per sample at half resolution (field guide section 3.4).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub const HALF_RESOLUTION: u64 = 2;

/// The luma intervals per sample at quarter resolution.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub const QUARTER_RESOLUTION: u64 = 4;

/// The factors are positive and the form distinguishes named, other shared and unequal pairs.
#[cfg(feature = "serde")]
pub const CHROMA_MESSAGE: &str = "the subsampling factors do not describe the stated chroma format";

/// The serialized name of `ScanType::Progressive`.
pub const PROGRESSIVE_NAME: &str = "progressive";
/// The serialized name of `ScanType::Interlaced`.
pub const INTERLACED_NAME: &str = "interlaced";
/// The serialized name of `FieldOrder::TopFieldFirst`.
pub const TOP_FIELD_FIRST_NAME: &str = "top_field_first";
/// The serialized name of `FieldOrder::BottomFieldFirst`.
pub const BOTTOM_FIELD_FIRST_NAME: &str = "bottom_field_first";

/// The serialized name of `ColorRange::Limited`.
pub const LIMITED_NAME: &str = "limited";
/// The serialized name of `ColorRange::Full`.
pub const FULL_NAME: &str = "full";

/// The serialized name of `DynamicRangeTransfer::Standard`.
pub const STANDARD_NAME: &str = "standard";
/// The serialized name of `DynamicRangeTransfer::PerceptualQuantizer`.
pub const PERCEPTUAL_QUANTIZER_NAME: &str = "perceptual_quantizer";
/// The serialized name of `DynamicRangeTransfer::HybridLogGamma`.
pub const HYBRID_LOG_GAMMA_NAME: &str = "hybrid_log_gamma";
/// The serialized name of `DynamicRangeMark::DolbyVision`.
pub const DOLBY_VISION_NAME: &str = "dolby_vision";

/// The serialized name of `Rotation::Upright`.
pub const UPRIGHT_NAME: &str = "upright";
/// The serialized name of `Rotation::Clockwise90`.
pub const CLOCKWISE_90_NAME: &str = "clockwise_90";
/// The serialized name of `Rotation::Clockwise180`.
pub const CLOCKWISE_180_NAME: &str = "clockwise_180";
/// The serialized name of `Rotation::Clockwise270`.
pub const CLOCKWISE_270_NAME: &str = "clockwise_270";
/// The clockwise angle of `Rotation::Clockwise90`, in degrees.
pub const CLOCKWISE_90_DEGREES: u16 = 90;
/// The clockwise angle of `Rotation::Clockwise180`, in degrees.
pub const CLOCKWISE_180_DEGREES: u16 = 180;
/// The clockwise angle of `Rotation::Clockwise270`, in degrees.
pub const CLOCKWISE_270_DEGREES: u16 = 270;

/// The serialized name of `ProjectionKind::Rectangular`.
pub const RECTANGULAR_NAME: &str = "rectangular";
/// The serialized name of `ProjectionKind::Equirectangular`.
pub const EQUIRECTANGULAR_NAME: &str = "equirectangular";
/// The serialized name of `ProjectionKind::Cubemap`.
pub const CUBEMAP_NAME: &str = "cubemap";
/// The serialized name of `ProjectionKind::Mesh`.
pub const MESH_NAME: &str = "mesh";

/// The message of a common precision that a component does not share (field guide section 3.4).
#[cfg(feature = "serde")]
pub const BIT_DEPTH_MESSAGE: &str = "a component's precision differs from the common precision";

/// Each named component has one precision (field guide section 3.4).
#[cfg(feature = "serde")]
pub const COMPONENT_DEPTH_MESSAGE: &str = "conflicting precisions for the same component";

/// An unspecified H.273 component has no normalized value (field guide section 3.4).
#[cfg(feature = "serde")]
pub const UNSPECIFIED_COLOR_MESSAGE: &str = "an unspecified color component must be absent";

/// The code point "Unspecified" of each table of ITU-T H.273 (07/2024), Tables 2 to 4: "Image characteristics are
/// unknown or are determined by the application".
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub const UNSPECIFIED_CODE_POINT: u8 = 2;
/// The code points of `ColourPrimaries` that ITU-T H.273 (07/2024), Table 2, reserves "for future use by ITU-T |
/// ISO/IEC".
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const RESERVED_PRIMARIES: [std::ops::RangeInclusive<u8>; 4] = [0..=0, 3..=3, 13..=21, 23..=255];
/// The code points of `TransferCharacteristics` that ITU-T H.273 (07/2024), Table 3, reserves.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const RESERVED_TRANSFER_CHARACTERISTICS: [std::ops::RangeInclusive<u8>; 3] = [0..=0, 3..=3, 19..=255];
/// The code points of `MatrixCoefficients` that ITU-T H.273 (07/2024), Table 4, reserves; 0 is the identity matrix.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub const RESERVED_MATRIX_COEFFICIENTS: [std::ops::RangeInclusive<u8>; 2] = [3..=3, 18..=255];
/// The `TransferCharacteristics` of SMPTE ST 2084, the perceptual quantizer (ITU-T H.273 (07/2024), Table 3; F6).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const PERCEPTUAL_QUANTIZER_TRANSFER: u8 = 16;
/// The `TransferCharacteristics` of ARIB STD-B67, hybrid log-gamma (ITU-T H.273 (07/2024), Table 3; F6).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const HYBRID_LOG_GAMMA_TRANSFER: u8 = 18;
/// The components of a color description that ITU-T H.273 code points give: the primaries, the transfer
/// characteristics and the matrix coefficients.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const COLOR_CODE_POINTS: usize = 3;
