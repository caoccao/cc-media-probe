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

//! `Definition`, a row of the schema: what an element is (RFC 8794, section 11.1.6, the attributes of `<element>`).

use super::occurrence::Occurrence;
use super::versions::Standing;

/// The type of an element's data (RFC 8794, section 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ElementType {
  /// Other elements (section 7.7).
  Master,
  /// An unsigned integer of at most 8 bytes (section 7.2).
  Unsigned,
  /// A signed integer of at most 8 bytes (section 7.1).
  Signed,
  /// A floating-point number of 4 or 8 bytes (section 7.3).
  Float,
  /// Printable ASCII, the String Element (section 7.4).
  Text,
  /// UTF-8 (section 7.5).
  UnicodeText,
  /// Nanoseconds since the start of 2001, UTC, of 8 bytes (section 7.6).
  Date,
  /// Bytes (section 7.8).
  Binary,
}

/// The value of an element that is not stored, or stored without data, where its row gives one (RFC 8794, sections 6.1
/// and 11.1.6.8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum DefaultValue {
  /// That of an unsigned integer.
  Unsigned(u64),
  /// That of a signed integer.
  Signed(i64),
  /// That of a floating-point number.
  Float(f64),
  /// That of a text.
  Text(&'static str),
  /// One that follows from other elements, by an implementation note that stands in the place of a literal default (RFC
  /// 8794, section 11.1.10.1).
  Derived(Derivation),
}

/// What gives the default of an element that has no literal one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Derivation {
  /// The `SamplingFrequency` of the same track (RFC 9559, section 5.1.4.1.29.2).
  SamplingFrequency,
  /// `PixelWidth` less `PixelCropLeft` and `PixelCropRight`, where the `DisplayUnit` of the track is 0, and nothing
  /// otherwise (section 5.1.4.1.28.12).
  VisibleWidth,
  /// `PixelHeight` less `PixelCropTop` and `PixelCropBottom`, by the same rule (section 5.1.4.1.28.13).
  VisibleHeight,
  /// The time from the block to the next one in display order, where the track has no `DefaultDuration` (section
  /// 5.1.3.5.3).
  NextBlock,
}

/// What an element's presence in its parent depends on, by an implementation note that stands in the place of its
/// `minOccurs` or `maxOccurs` (RFC 8794, section 11.1.10.1), or by what the text of the specification says of it, as
/// the review of plan revision 292 asked. An element that is read and then ignored beside another, as `Language` beside
/// `LanguageBCP47`, has none: which of two values counts is for what reads them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Condition {
  /// One of the elements of those IDs in the same parent makes it mandatory.
  Beside(&'static [u32]),
  /// An element of that ID in the same parent forbids it.
  NotBeside(u32),
  /// An ordered edition around it makes it mandatory (RFC 9559, sections 5.1.7.1.4.4 and 20.1.3) in a chapter without
  /// nested ones, which alone is played (section 20.2.4), and there in one that plays a stretch of another `Segment`
  /// too (section 17.2.1). In a chapter that links an edition of another `Segment`, by `ChapterSegmentEditionUID`, it
  /// is "OPTIONAL" (section 17.2.2).
  OrderedEdition,
  /// A chapter around it with a `ChapterSkipType` forbids it, unless its value is the same (the element schema).
  OuterSkipType,
  /// A `CodecID` of `V_UNCOMPRESSED` in its track makes it mandatory (section 5.1.4.1.28.15).
  UncompressedVideo,
  /// A `DefaultDuration` in the track of its block makes it mandatory (section 5.1.3.5.3).
  DefaultDuration,
  /// A `ContentEncAlgo` other than AES, 5, forbids it (sections 5.1.4.1.31.11 and 5.1.4.1.31.12).
  AdvancedEncryptionStandard,
  /// A `ContentEncodingType` of 0, a compression, makes it mandatory, and any other forbids it (section 5.1.4.1.31.5).
  CompressionEncoding,
  /// A `ContentEncodingType` of 1, an encryption, makes it mandatory, and beside any other it is ignored (section
  /// 5.1.4.1.31.8).
  EncryptionEncoding,
  /// A `ProjectionType` of 0, a rectangle, forbids it, and one of 1, 2 or 3 makes it mandatory. Of a type that the
  /// registry gained since, the text says nothing (section 5.1.4.1.28.43).
  Projection,
  /// One of its own with the value 0, which says that the block referred to is unknown, forbids every other in the same
  /// parent (section 5.1.3.5.5).
  UnknownReference,
}

/// The values that a row allows beyond what the type says (RFC 8794, sections 11.1.6.6, 11.1.6.7 and 11.1.11).
///
/// A list of values is among them where nothing extends it, as the maintainer chose at the review of plan revision 290.
/// A list that an IANA registry (RFC 9559, section 27) or ITU-T H.273 extends is not: what reads the element knows the
/// values of today, and takes any other as one that it does not know.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Allowed {
  /// Every value of the type.
  Every,
  /// An unsigned integer from the first to the second, both among them.
  Integers(u64, u64),
  /// One of these unsigned integers.
  OneOf(&'static [u64]),
  /// A floating-point number from the first to the second, both among them.
  Floats(f64, f64),
  /// A floating-point number above 0.
  Positive,
  /// Data of a byte or more.
  NotEmpty,
  /// Data of that many bytes.
  Length(u64),
  /// The UUID of a `Segment`, 16 bytes, of which "at least one bit" is set (RFC 9559, section 5.1.2.1).
  SegmentIdentifier,
}

/// The version that stored an element with other values than later ones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Legacy {
  /// The version.
  pub(crate) version: u8,
  /// The values that it had.
  pub(crate) allowed: Allowed,
}

/// An element of the schema.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Definition {
  /// `id`, with its marker.
  pub(crate) identifier: u32,
  /// `name`, in the schema's spelling.
  pub(crate) name: &'static str,
  /// The ID of the master element that holds it, the last parent of its `path`.
  pub(crate) parent: u32,
  /// `type`.
  pub(crate) element_type: ElementType,
  /// `minOccurs` and `maxOccurs`.
  pub(crate) occurrence: Occurrence,
  /// `default`.
  pub(crate) default: Option<DefaultValue>,
  /// What makes the element mandatory or forbids it beyond that.
  pub(crate) condition: Option<Condition>,
  /// `range` and `length`.
  pub(crate) allowed: Allowed,
  /// `minver`, the first version of the document type that has the element, 1 for one of version 0, which no document
  /// has.
  pub(crate) first_version: u8,
  /// The version before `first_version` that stored the element with other values, where one did, and those values.
  pub(crate) legacy: Option<Legacy>,
  /// `maxver`, the last version that has it, absent for one that every later version has.
  pub(crate) last_version: Option<u8>,
  /// `unknownsizeallowed`.
  pub(crate) can_have_unknown_size: bool,
  /// `recursive`: the element can stand in another of its own.
  pub(crate) nests_in_itself: bool,
  /// `recurring`: a later occurrence repeats the first (RFC 8794, section 11.1.17).
  pub(crate) is_recurring: bool,
}

/// The row of an element that every version has, of any value of its type.
pub(crate) const fn element(
  identifier: u32,
  name: &'static str,
  parent: u32,
  element_type: ElementType,
  occurrence: Occurrence,
) -> Definition {
  Definition {
    identifier,
    name,
    parent,
    element_type,
    occurrence,
    condition: None,
    default: None,
    allowed: Allowed::Every,
    first_version: 1,
    legacy: None,
    last_version: None,
    can_have_unknown_size: false,
    nests_in_itself: false,
    is_recurring: false,
  }
}

impl Definition {
  /// The row with that default.
  pub(crate) const fn with_default(mut self, default: DefaultValue) -> Definition {
    self.default = Some(default);
    self
  }

  /// The row of an element whose presence depends on `condition` too.
  pub(crate) const fn depending_on(mut self, condition: Condition) -> Definition {
    self.condition = Some(condition);
    self
  }

  /// The row that allows those values alone.
  pub(crate) const fn allowing(mut self, allowed: Allowed) -> Definition {
    self.allowed = allowed;
    self
  }

  /// The row of an element that `version` added.
  pub(crate) const fn since(mut self, version: u8) -> Definition {
    self.first_version = version;
    self
  }

  /// The row of an element that `version` stored too, with those values, which later versions read otherwise.
  pub(crate) const fn with_other_values_in(mut self, version: u8, allowed: Allowed) -> Definition {
    self.legacy = Some(Legacy { version, allowed });
    self
  }

  /// The row of an element that no version after `version` has.
  pub(crate) const fn until(mut self, version: u8) -> Definition {
    self.last_version = Some(version);
    self
  }

  /// The row of a master element that can be of unknown size.
  pub(crate) const fn of_unknown_size(mut self) -> Definition {
    self.can_have_unknown_size = true;
    self
  }

  /// The row of a master element that can stand in itself.
  pub(crate) const fn nesting_in_itself(mut self) -> Definition {
    self.nests_in_itself = true;
    self
  }

  /// The row of an element whose later occurrences repeat the first.
  pub(crate) const fn recurring(mut self) -> Definition {
    self.is_recurring = true;
    self
  }

  /// The values that the row allows where the element stands so, those of the version that stored it with others among
  /// them. Where nothing tells the document's version, they are those of the later versions.
  pub(crate) fn allowed_as(&self, standing: Standing) -> Allowed {
    let legacy = self.legacy.filter(|_| standing == Standing::Legacy);
    legacy.map_or(self.allowed, |legacy| legacy.allowed)
  }

  /// Whether each parent holds the element, stored or by its default (RFC 8794, section 11.1.19).
  pub(crate) fn is_mandatory(&self) -> bool {
    self.occurrence.least > 0
  }
}
