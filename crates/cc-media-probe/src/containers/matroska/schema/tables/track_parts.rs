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

//! What the other master elements of a track hold: its audio, its operations, its content encodings, its block addition
//! mappings and its translations (RFC 9559, sections 5.1.4.1.17, 5.1.4.1.27 and 5.1.4.1.29 to 5.1.4.1.31), as the
//! element schema that RFC 9559 was written from gives each, `matroska-elements` of the manifest, with the elements
//! that the schema gained since. The rows stand in the order of their Element IDs, by which the schema is searched. A
//! data table, it counts as a constants module (R33).

use crate::containers::matroska::schema::constants::{
  ANY, AUDIO, BLOCK_ADDITION_MAPPING, CONTENT_COMPRESSION, CONTENT_ENCODING, CONTENT_ENCODINGS, CONTENT_ENCRYPTION,
  CONTENT_ENCRYPTION_AES_SETTINGS, NOT_ZERO, ONE, OPTIONAL, SOME, TRACK_COMBINE_PLANES, TRACK_JOIN_BLOCKS,
  TRACK_OPERATION, TRACK_PLANE, TRACK_TRANSLATE,
};
use crate::containers::matroska::schema::definition::ElementType::{Binary, Float, Master, Text, Unsigned};
use crate::containers::matroska::schema::definition::{
  Allowed, Condition, DefaultValue, Definition, Derivation, element,
};

/// The elements of the group.
pub(crate) static TRACK_PART_ELEMENTS: &[Definition] = &[
  element(0x9F, "Channels", AUDIO, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(NOT_ZERO),
  element(0xB5, "SamplingFrequency", AUDIO, Float, ONE)
    .with_default(DefaultValue::Float(8_000.0))
    .allowing(Allowed::Positive),
  element(0xE3, "TrackCombinePlanes", TRACK_OPERATION, Master, OPTIONAL).since(3),
  element(0xE4, "TrackPlane", TRACK_COMBINE_PLANES, Master, SOME).since(3),
  element(0xE5, "TrackPlaneUID", TRACK_PLANE, Unsigned, ONE)
    .allowing(NOT_ZERO)
    .since(3),
  element(0xE6, "TrackPlaneType", TRACK_PLANE, Unsigned, ONE).since(3),
  element(0xE9, "TrackJoinBlocks", TRACK_OPERATION, Master, OPTIONAL).since(3),
  element(0xED, "TrackJoinUID", TRACK_JOIN_BLOCKS, Unsigned, SOME)
    .allowing(NOT_ZERO)
    .since(3),
  element(0x41A4, "BlockAddIDName", BLOCK_ADDITION_MAPPING, Text, OPTIONAL).since(4),
  element(0x41E7, "BlockAddIDType", BLOCK_ADDITION_MAPPING, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(0))
    .since(4),
  element(0x41ED, "BlockAddIDExtraData", BLOCK_ADDITION_MAPPING, Binary, OPTIONAL).since(4),
  element(0x41F0, "BlockAddIDValue", BLOCK_ADDITION_MAPPING, Unsigned, OPTIONAL)
    .allowing(Allowed::Integers(2, u64::MAX))
    .since(4),
  element(0x4254, "ContentCompAlgo", CONTENT_COMPRESSION, Unsigned, ONE).with_default(DefaultValue::Unsigned(0)),
  element(0x4255, "ContentCompSettings", CONTENT_COMPRESSION, Binary, OPTIONAL),
  element(0x47E1, "ContentEncAlgo", CONTENT_ENCRYPTION, Unsigned, ONE).with_default(DefaultValue::Unsigned(0)),
  element(0x47E2, "ContentEncKeyID", CONTENT_ENCRYPTION, Binary, OPTIONAL),
  element(0x47E3, "ContentSignature", CONTENT_ENCRYPTION, Binary, OPTIONAL).until(0),
  element(0x47E4, "ContentSigKeyID", CONTENT_ENCRYPTION, Binary, OPTIONAL).until(0),
  element(0x47E5, "ContentSigAlgo", CONTENT_ENCRYPTION, Unsigned, OPTIONAL)
    .allowing(Allowed::Integers(0, 1))
    .with_default(DefaultValue::Unsigned(0))
    .until(0),
  element(0x47E6, "ContentSigHashAlgo", CONTENT_ENCRYPTION, Unsigned, OPTIONAL)
    .allowing(Allowed::Integers(0, 2))
    .with_default(DefaultValue::Unsigned(0))
    .until(0),
  element(0x47E7, "ContentEncAESSettings", CONTENT_ENCRYPTION, Master, OPTIONAL)
    .depending_on(Condition::AdvancedEncryptionStandard)
    .since(4),
  element(
    0x47E8,
    "AESSettingsCipherMode",
    CONTENT_ENCRYPTION_AES_SETTINGS,
    Unsigned,
    ONE,
  )
  .depending_on(Condition::AdvancedEncryptionStandard)
  .allowing(NOT_ZERO)
  .since(4),
  element(0x5031, "ContentEncodingOrder", CONTENT_ENCODING, Unsigned, ONE).with_default(DefaultValue::Unsigned(0)),
  element(0x5032, "ContentEncodingScope", CONTENT_ENCODING, Unsigned, ONE)
    .with_default(DefaultValue::Unsigned(1))
    .allowing(NOT_ZERO),
  element(0x5033, "ContentEncodingType", CONTENT_ENCODING, Unsigned, ONE).with_default(DefaultValue::Unsigned(0)),
  element(0x5034, "ContentCompression", CONTENT_ENCODING, Master, OPTIONAL)
    .depending_on(Condition::CompressionEncoding),
  element(0x5035, "ContentEncryption", CONTENT_ENCODING, Master, OPTIONAL).depending_on(Condition::EncryptionEncoding),
  element(0x52F1, "Emphasis", AUDIO, Unsigned, ONE)
    .allowing(Allowed::OneOf(&[0, 1, 2, 3, 4, 5, 10, 11, 12, 13, 14, 15, 16]))
    .with_default(DefaultValue::Unsigned(0))
    .since(5),
  element(0x6240, "ContentEncoding", CONTENT_ENCODINGS, Master, SOME),
  element(0x6264, "BitDepth", AUDIO, Unsigned, OPTIONAL).allowing(NOT_ZERO),
  element(0x66A5, "TrackTranslateTrackID", TRACK_TRANSLATE, Binary, ONE),
  element(0x66BF, "TrackTranslateCodec", TRACK_TRANSLATE, Unsigned, ONE),
  element(0x66FC, "TrackTranslateEditionUID", TRACK_TRANSLATE, Unsigned, ANY),
  element(0x78B5, "OutputSamplingFrequency", AUDIO, Float, OPTIONAL)
    .with_default(DefaultValue::Derived(Derivation::SamplingFrequency))
    .allowing(Allowed::Positive),
  element(0x7D7B, "ChannelPositions", AUDIO, Binary, OPTIONAL).until(0),
];
