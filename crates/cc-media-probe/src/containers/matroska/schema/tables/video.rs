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

//! What the `Video` element of a track holds, its color and its projection (RFC 9559, section 5.1.4.1.28), as the
//! element schema that RFC 9559 was written from gives each, `matroska-elements` of the manifest, with the elements
//! that the schema gained since. The rows stand in the order of their Element IDs, by which the schema is searched. A
//! data table, it counts as a constants module (R33).

use crate::containers::matroska::schema::constants::{
  COLOR, MASTERING_METADATA, NOT_ZERO, ONE, OPTIONAL, PROJECTION, VIDEO,
};
use crate::containers::matroska::schema::definition::ElementType::{Binary, Float, Master, Unsigned};
use crate::containers::matroska::schema::definition::{
  Allowed, Condition, DefaultValue, Definition, Derivation, element,
};

/// The elements of the group.
pub(crate) static VIDEO_ELEMENTS: &[Definition] = &[
  element(0x9A, "FlagInterlaced", VIDEO, Unsigned, ONE)
    .allowing(Allowed::Integers(0, 2))
    .with_default(DefaultValue::Unsigned(0))
    .since(2),
  element(0x9D, "FieldOrder", VIDEO, Unsigned, ONE)
    .allowing(Allowed::OneOf(&[0, 1, 2, 6, 9, 14]))
    .with_default(DefaultValue::Unsigned(2))
    .since(4),
  element(0xB0, "PixelWidth", VIDEO, Unsigned, ONE).allowing(NOT_ZERO),
  element(0xBA, "PixelHeight", VIDEO, Unsigned, ONE).allowing(NOT_ZERO),
  element(0x53B8, "StereoMode", VIDEO, Unsigned, ONE)
    .with_other_values_in(2, Allowed::Integers(0, 3))
    .with_default(DefaultValue::Unsigned(0))
    .since(3),
  element(0x53B9, "OldStereoMode", VIDEO, Unsigned, OPTIONAL)
    .allowing(Allowed::Integers(0, 3))
    .until(2),
  element(0x53C0, "AlphaMode", VIDEO, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .since(3),
  element(0x54AA, "PixelCropBottom", VIDEO, Unsigned, ONE).with_default(DefaultValue::Unsigned(0)),
  element(0x54B0, "DisplayWidth", VIDEO, Unsigned, OPTIONAL)
    .with_default(DefaultValue::Derived(Derivation::VisibleWidth))
    .allowing(NOT_ZERO),
  element(0x54B2, "DisplayUnit", VIDEO, Unsigned, ONE).with_default(DefaultValue::Unsigned(0)),
  element(0x54B3, "AspectRatioType", VIDEO, Unsigned, OPTIONAL)
    .allowing(Allowed::Integers(0, 2))
    .with_default(DefaultValue::Unsigned(0))
    .until(0),
  element(0x54BA, "DisplayHeight", VIDEO, Unsigned, OPTIONAL)
    .with_default(DefaultValue::Derived(Derivation::VisibleHeight))
    .allowing(NOT_ZERO),
  element(0x54BB, "PixelCropTop", VIDEO, Unsigned, ONE).with_default(DefaultValue::Unsigned(0)),
  element(0x54CC, "PixelCropLeft", VIDEO, Unsigned, ONE).with_default(DefaultValue::Unsigned(0)),
  element(0x54DD, "PixelCropRight", VIDEO, Unsigned, ONE).with_default(DefaultValue::Unsigned(0)),
  element(0x55B0, "Colour", VIDEO, Master, OPTIONAL).since(4),
  element(0x55B1, "MatrixCoefficients", COLOR, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(2))
    .since(4),
  element(0x55B2, "BitsPerChannel", COLOR, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .since(4),
  element(0x55B3, "ChromaSubsamplingHorz", COLOR, Unsigned, OPTIONAL).since(4),
  element(0x55B4, "ChromaSubsamplingVert", COLOR, Unsigned, OPTIONAL).since(4),
  element(0x55B5, "CbSubsamplingHorz", COLOR, Unsigned, OPTIONAL).since(4),
  element(0x55B6, "CbSubsamplingVert", COLOR, Unsigned, OPTIONAL).since(4),
  element(0x55B7, "ChromaSitingHorz", COLOR, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .since(4),
  element(0x55B8, "ChromaSitingVert", COLOR, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .since(4),
  element(0x55B9, "Range", COLOR, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .since(4),
  element(0x55BA, "TransferCharacteristics", COLOR, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(2))
    .since(4),
  element(0x55BB, "Primaries", COLOR, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(2))
    .since(4),
  element(0x55BC, "MaxCLL", COLOR, Unsigned, OPTIONAL).since(4),
  element(0x55BD, "MaxFALL", COLOR, Unsigned, OPTIONAL).since(4),
  element(0x55D0, "MasteringMetadata", COLOR, Master, OPTIONAL).since(4),
  element(0x55D1, "PrimaryRChromaticityX", MASTERING_METADATA, Float, OPTIONAL)
    .allowing(Allowed::Floats(0.0, 1.0))
    .since(4),
  element(0x55D2, "PrimaryRChromaticityY", MASTERING_METADATA, Float, OPTIONAL)
    .allowing(Allowed::Floats(0.0, 1.0))
    .since(4),
  element(0x55D3, "PrimaryGChromaticityX", MASTERING_METADATA, Float, OPTIONAL)
    .allowing(Allowed::Floats(0.0, 1.0))
    .since(4),
  element(0x55D4, "PrimaryGChromaticityY", MASTERING_METADATA, Float, OPTIONAL)
    .allowing(Allowed::Floats(0.0, 1.0))
    .since(4),
  element(0x55D5, "PrimaryBChromaticityX", MASTERING_METADATA, Float, OPTIONAL)
    .allowing(Allowed::Floats(0.0, 1.0))
    .since(4),
  element(0x55D6, "PrimaryBChromaticityY", MASTERING_METADATA, Float, OPTIONAL)
    .allowing(Allowed::Floats(0.0, 1.0))
    .since(4),
  element(0x55D7, "WhitePointChromaticityX", MASTERING_METADATA, Float, OPTIONAL)
    .allowing(Allowed::Floats(0.0, 1.0))
    .since(4),
  element(0x55D8, "WhitePointChromaticityY", MASTERING_METADATA, Float, OPTIONAL)
    .allowing(Allowed::Floats(0.0, 1.0))
    .since(4),
  element(0x55D9, "LuminanceMax", MASTERING_METADATA, Float, OPTIONAL)
    .allowing(Allowed::Floats(0.0, f64::INFINITY))
    .since(4),
  element(0x55DA, "LuminanceMin", MASTERING_METADATA, Float, OPTIONAL)
    .allowing(Allowed::Floats(0.0, f64::INFINITY))
    .since(4),
  element(0x7670, "Projection", VIDEO, Master, OPTIONAL).since(4),
  element(0x7671, "ProjectionType", PROJECTION, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .since(4),
  element(0x7672, "ProjectionPrivate", PROJECTION, Binary, OPTIONAL)
    .depending_on(Condition::Projection)
    .since(4),
  element(0x7673, "ProjectionPoseYaw", PROJECTION, Float, ONE)
    .with_default(DefaultValue::Float(0.0))
    .allowing(Allowed::Floats(-180.0, 180.0))
    .since(4),
  element(0x7674, "ProjectionPosePitch", PROJECTION, Float, ONE)
    .with_default(DefaultValue::Float(0.0))
    .allowing(Allowed::Floats(-90.0, 90.0))
    .since(4),
  element(0x7675, "ProjectionPoseRoll", PROJECTION, Float, ONE)
    .with_default(DefaultValue::Float(0.0))
    .allowing(Allowed::Floats(-180.0, 180.0))
    .since(4),
  element(0x0023_83E3, "FrameRate", VIDEO, Float, OPTIONAL)
    .allowing(Allowed::Positive)
    .until(0),
  element(0x002E_B524, "UncompressedFourCC", VIDEO, Binary, OPTIONAL)
    .depending_on(Condition::UncompressedVideo)
    .allowing(Allowed::Length(4)),
  element(0x002F_B523, "GammaValue", VIDEO, Float, OPTIONAL)
    .allowing(Allowed::Positive)
    .until(0),
];
