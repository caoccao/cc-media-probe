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

//! What the reader of the AC-4 decoder specific information hands over as it reads: the header's fields, and the
//! fields of each record from its first. The parser keeps what the stream's fields need, and the details' builder,
//! which reads the same bytes again, keeps every record (`json-output.md` section 8.7).

use crate::codecs::reading::Stop;
use crate::details::ac4::{
  Ac4PresentationValues, Ac4SubstreamGroupValues, Ac4SubstreamValues, Ac4TargetValues, Ac4Values,
};

/// The kinds of record that the decoder specific information holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
  /// A presentation (TS 103 190-2 sections E.6, E.8 and E.10).
  Presentation,
  /// A substream group of a presentation of version 1 (TS 103 190-2 section E.11).
  Group,
  /// A substream of a group, or of a presentation of version 0 (TS 103 190-2 section E.11; TS 103 190-1 section
  /// E.4b).
  Substream,
  /// A target of a presentation's alternative information (TS 103 190-2 section E.12).
  Target,
}

/// The record that a content classifier and a language tag belong to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Owner {
  /// The substream group being read.
  Group,
  /// The substream of a presentation of version 0 being read.
  Substream,
}

/// A text of the decoder specific information.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Text {
  /// The `presentation_name` of the presentation being read (TS 103 190-2 section E.12).
  Name,
  /// The `language_tag_bytes` of a group or substream (TS 103 190-2 section E.11; TS 103 190-1 section E.4b).
  Language(Owner),
}

/// A finding of the bits that the details do not keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Observation {
  /// A `reserved_zero` field that is not 0 (TS 103 190-2 sections E.10.1 and E.11.1; TS 103 190-1 section E.4a.1).
  Reserved,
  /// The `n_language_tag_bytes` of a language tag, some of which are reserved (TS 103 190-2 section E.11.1; TS 103
  /// 190-1 section E.4b.1).
  LanguageTag(u8),
}

/// What receives the fields as the syntax reads them. A record of a kind begins before its first field and ends once
/// read whole, the records of other kinds that it holds between.
pub(super) trait Sink {
  /// The header's fields.
  fn header(&mut self) -> &mut Ac4Values;

  /// A record of `kind` begins.
  fn begin(&mut self, kind: Kind) -> Result<(), Stop>;

  /// The fields of the presentation being read.
  fn presentation(&mut self) -> &mut Ac4PresentationValues;

  /// The fields of the substream group being read.
  fn group(&mut self) -> &mut Ac4SubstreamGroupValues;

  /// The fields of the substream being read.
  fn substream(&mut self) -> &mut Ac4SubstreamValues;

  /// The fields of the target being read.
  fn target(&mut self) -> &mut Ac4TargetValues;

  /// The record of `kind` being read is read whole.
  fn end(&mut self, kind: Kind);

  /// A text of `length` bytes begins, its bytes to come through `byte`, all of them where the bytes read hold it
  /// `whole`.
  fn text(&mut self, text: Text, length: usize, whole: bool) -> Result<(), Stop>;

  /// The next byte of the text being read.
  fn byte(&mut self, byte: u8);

  /// The text being read is read whole.
  fn text_end(&mut self, text: Text);

  /// A finding of bits that the details do not keep.
  fn observe(&mut self, observation: Observation);

  /// The content classifier of the record of `owner` being read.
  fn classify(&mut self, owner: Owner, classifier: u8) {
    match owner {
      Owner::Group => self.group().content_classifier = Some(classifier),
      Owner::Substream => self.substream().content_classifier = Some(classifier),
    }
  }
}
