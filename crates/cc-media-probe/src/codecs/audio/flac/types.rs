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

//! The FLAC codec's types of the parsing contract (plan section 7.4): the parser's input of framing mode and
//! representation, and the continuation value, which is also the header once parsed.

use crate::codecs::Framing;
use crate::details::FlacValues;

/// The representation of a FLAC codec header's bytes (plan section 4.3, the two rows of FLAC).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Representation {
  /// Metadata blocks, the first a streaminfo block, without the `fLaC` signature (RFC 9639 section 8): the row
  /// "STREAMINFO block", which Matroska's private data, the Ogg mapping's header and the native file carry after
  /// their own prefixes.
  MetadataBlocks,
  /// The payload of the FLAC-specific box `dfLa` after its box header: the full box's version and flags, then the
  /// metadata blocks that fill the rest (`xiph-flac-in-isobmff` 3.3.2), the row "Configuration box".
  ConfigurationBox,
}

/// What the container states about a stream for all of its calls (plan section 7.4, "Input" and "Framing mode").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Input {
  /// How the container delivers the stream's bytes.
  pub(crate) framing: Framing,
  /// The form of those bytes.
  pub(crate) representation: Representation,
}

/// What the Vorbis comment blocks read whole state of the channel mask (RFC 9639 sections 8.6 and 8.6.2), beside the
/// first mask that a field states, which the values keep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Comments {
  /// The Vorbis comment blocks read whole, counted up to 255; what a call established counts the one whose first byte
  /// it read too, so that a header that ends in a second block knows of it, as the review of plan Phase 4, task 1,
  /// asked.
  pub(crate) blocks: u8,
  /// A block whose lengths run past it was read.
  pub(crate) damaged: bool,
  /// What the fields of the blocks read broke.
  pub(crate) fields: FieldFlaws,
}

/// What the fields of the Vorbis comment blocks read whole broke (RFC 9639 sections 8.6 and 8.6.2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FieldFlaws {
  /// A field has no `=` between its name and contents, as the second review of plan Phase 4, task 1, read.
  pub(crate) malformed: bool,
  /// A channel mask field holds no mask.
  pub(crate) invalid_mask: bool,
  /// Channel mask fields state different masks.
  pub(crate) differing_masks: bool,
}

/// What the parser established so far, in a fixed-size form: the assembler keeps it between calls, after it has
/// dropped the bytes that gave it (plan section 7.4, "Continuation"), and a header once parsed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Continuation {
  /// The fields read.
  pub(crate) values: FlacValues,
  /// What the Vorbis comment blocks stated of the channel mask.
  pub(crate) comments: Comments,
  /// In stream mode, the bytes of a block's body that the header does not need and the calls before did not pass
  /// over yet, so that the stream holds none of them, as the review of plan Phase 4, task 1, asked; at most a block's
  /// length, which 24 bits code (RFC 9639 section 8.1).
  pub(crate) passing: u32,
  /// In stream mode, the FLAC-specific box's last block was read, and the box's end, which the stream's end tells,
  /// is awaited, since the last block ends the box (`xiph-flac-in-isobmff` 3.3.2), as the second review of plan
  /// Phase 4, task 1, asked: a byte after it is malformed.
  pub(crate) awaiting_box_end: bool,
}

/// The outcome of one call of the FLAC codec's parser: a header is parsed once the last metadata block is reached,
/// and nothing lies behind decoding, so no header is partially parsed by design.
pub(crate) type Outcome = crate::codecs::Outcome<Continuation, ()>;
/// What one call of the FLAC codec's parser gives.
pub(crate) type ParseResult = crate::codecs::ParseResult<Continuation, (), Continuation>;
