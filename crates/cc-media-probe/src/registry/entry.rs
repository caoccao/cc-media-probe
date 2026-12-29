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

//! The shape of an entry of the codec registry (plan milestone 4D): a code as its namespace stores it, what the code
//! names, in one of the five states of an entry, and the source that gives it, which plan section 5.5 requires of
//! every entry of a registry table.

use crate::model::CodecNamespace;
use crate::{Codec, StreamKind};

/// A source that an entry follows: a document of the manifests, named as the coverage table names it, and the part
/// of it that gives the entry.
pub(crate) type Citation = (&'static str, &'static str);

/// What this version does with the header of a codec that an entry names, in the carriage of the entry's namespace,
/// by the pairs of plan section 4.3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Support {
  /// A pair of `0.1.0` parses it.
  Parsed,
  /// A pair of a later release parses it, so until then the codec is known and its header unsupported: the stream is
  /// identified, `Identification::PendingParser`, such as Theora in Matroska before Phase 9.
  PendingParser,
  /// No pair parses it, by design, for want of an approved source, or since no row of section 4.3 lists the carriage:
  /// the stream is identified, `Identification::IdentificationOnly`.
  IdentificationOnly,
}

impl Support {
  /// This support held to `most`, the lesser of the two: a parsed header is the most support, a parser of a later
  /// release less, and identification alone the least, so that a limit lowers what a code names and never raises it.
  pub(crate) fn within(self, most: Support) -> Support {
    match (self, most) {
      (Support::IdentificationOnly, _) | (_, Support::IdentificationOnly) => Support::IdentificationOnly,
      (Support::PendingParser, _) | (_, Support::PendingParser) => Support::PendingParser,
      (Support::Parsed, Support::Parsed) => Support::Parsed,
    }
  }
}

/// What a registered code names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Meaning<Code> {
  /// A codec, and what this version does with its header.
  Codec(Codec, Support),
  /// The code of another entry of the same table, which names what this one names in the same carriage: a code that
  /// the Matroska codec mapping reclaims. A superseded code whose carriage differs, such as `A_AAC/MPEG2/LC` without
  /// the private data of `A_AAC`, is an entry of its own (the maintainer's choice at the review of plan Phase 4, task
  /// 2).
  Alias(Code),
  /// Another code, which the container stores apart from this one in the namespace given, names the codec, such as
  /// the four-character code in the private data of a Matroska track whose `CodecID` is `V_MS/VFW/FOURCC`; the kind
  /// of stream for which the namespace registers the code, where it registers each code for one kind, as QuickTime's
  /// sources do; and the most support that the codec named there has in this carriage: any, `Parsed`, but for the
  /// MPEG-4 audio enhancement layer `m4ae`, identified alone whatever its object type names, since no pair parses an
  /// enhancement layer (plan section 4.3), as the maintainer chose at the third review of plan Phase 4, task 2.
  Elsewhere(CodecNamespace, Option<StreamKind>, Support),
  /// The codec's configuration, which the container stores with the code, names the codec, and the parser that reads
  /// the configuration reports it: object type 0x40 by the audio object type of its `AudioSpecificConfig`, the XML
  /// subtitle sample entry `stpp` by its namespace field (the maintainer's choice at the review of plan Phase 4, task
  /// 2), and the text entries `stxt` and `sbtt` by their `mime_format` (their choice at its second review).
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  Configuration,
}

/// An entry of a registry table.
pub(crate) struct Entry<Code> {
  /// The code, as its namespace stores it.
  pub(crate) code: Code,
  /// What the code names.
  pub(crate) meaning: Meaning<Code>,
  /// The source that gives the entry.
  pub(crate) source: Citation,
}

impl<Code> Entry<Code> {
  /// The entry of `code`, which means `meaning`.
  const fn new(code: Code, meaning: Meaning<Code>, source: Citation) -> Entry<Code> {
    Entry { code, meaning, source }
  }

  /// The entry of `code`, which names `codec` with the support given.
  pub(crate) const fn codec(code: Code, codec: Codec, support: Support, source: Citation) -> Entry<Code> {
    Entry::new(code, Meaning::Codec(codec, support), source)
  }

  /// The entry of `code`, which names what the entry of `target` names.
  pub(crate) const fn alias(code: Code, target: Code, source: Citation) -> Entry<Code> {
    Entry::new(code, Meaning::Alias(target), source)
  }

  /// The entry of `code`, whose codec a code of `namespace` names, in a stream of any kind.
  pub(crate) const fn elsewhere(code: Code, namespace: CodecNamespace, source: Citation) -> Entry<Code> {
    Entry::new(code, Meaning::Elsewhere(namespace, None, Support::Parsed), source)
  }

  /// The entry of `code`, whose codec a code of `namespace` names, in a stream of any kind, identified alone.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) const fn elsewhere_identified(code: Code, namespace: CodecNamespace, source: Citation) -> Entry<Code> {
    Entry::new(
      code,
      Meaning::Elsewhere(namespace, None, Support::IdentificationOnly),
      source,
    )
  }

  /// The entry of `code`, which its namespace registers for a stream of `kind`, whose codec a code of `namespace`
  /// names.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) const fn elsewhere_for(
    code: Code,
    namespace: CodecNamespace,
    kind: StreamKind,
    source: Citation,
  ) -> Entry<Code> {
    Entry::new(code, Meaning::Elsewhere(namespace, Some(kind), Support::Parsed), source)
  }

  /// The entry of `code`, whose codec its configuration names.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) const fn configuration(code: Code, source: Citation) -> Entry<Code> {
    Entry::new(code, Meaning::Configuration, source)
  }
}

/// Whether every entry of `entries` names its source, a document and the part of it, so that an entry without a
/// source does not compile, where each table asserts it (plan section 5.5).
pub(crate) const fn cited<Code>(entries: &[Entry<Code>]) -> bool {
  let mut rest = entries;
  while let [entry, others @ ..] = rest {
    if entry.source.0.is_empty() || entry.source.1.is_empty() {
      return false;
    }
    rest = others;
  }
  true
}
