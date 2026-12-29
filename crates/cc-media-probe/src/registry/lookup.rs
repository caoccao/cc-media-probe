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

//! What a stored code names (plan milestone 4D): the entry of its namespace's table, an alias read through to the
//! entry that it names, and a `SubFormat` GUID read through its WAVE format tag. A code in no entry takes the
//! fallback, an unknown codec whose raw identifier keeps the code, and nothing is guessed: a code whose codec its
//! configuration names names nothing until the parser that reads the configuration names it. Each namespace is its own
//! table, so the same value in two namespaces is read apart. A code that points to another carries the most support
//! that the codec named there may have, and the lookup of that code takes it, so that the limit of `m4ae` holds
//! wherever its chain ends, as the maintainer chose at the third review of plan Phase 4, task 2.

use super::code::Code;
use super::entry::{Entry, Meaning, Support};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::iso_sample_entry::ISO_SAMPLE_ENTRIES;
use super::matroska::MATROSKA_CODEC_IDENTIFIERS;
#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::mpeg4_object_type::MPEG4_OBJECT_TYPES;
#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::quicktime::QUICKTIME_CODES;
#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::riff_video::RIFF_FOUR_CHARACTER_CODES;
#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::wave_format::WAVE_FORMAT_TAGS;
#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::wave_subformat::wave_format_tag;
use crate::model::{CodecNamespace, RawCodecIdentifier};
use crate::{Codec, StreamKind};

/// What a code names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Found {
  /// A codec, and what this version does with its header.
  Codec(Codec, Support),
  /// A code of the namespace given, which the container stores apart, names the codec, with the most support that
  /// the codec named there may have, which the lookup of that code takes.
  Elsewhere(CodecNamespace, Support),
  /// The codec's configuration names the codec, which the parser that reads it reports, with no more support than the
  /// one given; without that parser, or when the configuration names no codec that this version knows, the fallback,
  /// `Codec::Unknown`.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  Configuration(Support),
  /// Nothing that this version knows: the fallback, `Codec::Unknown`.
  Unknown,
}

/// A code's raw identifier and what it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Identity {
  /// The code in the spelling of its namespace.
  pub(crate) raw_identifier: RawCodecIdentifier,
  /// What it names.
  pub(crate) found: Found,
}

/// What `code`, stored for a stream of `kind`, names, with no more support than `most`: `Parsed`, any, for a code
/// that a container's field stores, and for one that another code points to, the support of that code's
/// `Found::Elsewhere`. The kind counts only for a QuickTime code, which its sources register for one kind of media:
/// an entry names its codec only in a stream of the codec's own kind, so `raw ` is uncompressed video in a video
/// stream and 8-bit samples in a sound one, and an entry whose codec another code names points on only in a stream of
/// the kind registered, so `mp4v` in a sound stream names nothing.
pub(crate) fn identify(code: &Code<'_>, kind: &StreamKind, most: Support) -> Identity {
  #[cfg(not(any(fuzzing, cc_media_probe_repository)))]
  let _ = kind;
  let raw_identifier = code.raw_identifier();
  let found = match code {
    Code::Matroska(_) => {
      let entries: &[Entry<&str>] = MATROSKA_CODEC_IDENTIFIERS;
      resolve(entries, &raw_identifier.value(), None)
    }
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    Code::RiffVideo(stored) => resolve(RIFF_FOUR_CHARACTER_CODES, &stored.bytes(), None),
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    Code::WaveFormatTag(tag) => resolve(WAVE_FORMAT_TAGS, tag, None),
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    Code::WaveSubformat(guid) => match wave_format_tag(guid).map(|tag| resolve(WAVE_FORMAT_TAGS, &tag, None)) {
      Some(Found::Elsewhere(..)) | None => Found::Unknown,
      Some(found) => found,
    },
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    Code::IsoSampleEntry(stored) => resolve(ISO_SAMPLE_ENTRIES, &stored.bytes(), None),
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    Code::Mpeg4ObjectType(object_type) => resolve(MPEG4_OBJECT_TYPES, object_type, None),
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    Code::QuickTime(stored) => resolve(QUICKTIME_CODES, &stored.bytes(), Some(kind)),
  };
  Identity {
    raw_identifier,
    found: within(found, most),
  }
}

/// What `found` names, with no more support than `most`.
fn within(found: Found, most: Support) -> Found {
  match found {
    Found::Codec(codec, support) => Found::Codec(codec, support.within(most)),
    Found::Elsewhere(namespace, support) => Found::Elsewhere(namespace, support.within(most)),
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    Found::Configuration(support) => Found::Configuration(support.within(most)),
    Found::Unknown => Found::Unknown,
  }
}

/// Whether `meaning` holds in a stream of `kind`: a codec only in one of its own kind, a code that points on only in
/// one of the kind registered for it, if any, and anything else in any.
fn fits<Key>(meaning: &Meaning<Key>, kind: &StreamKind) -> bool {
  match meaning {
    Meaning::Codec(codec, _) => codec.kind().as_ref() == Some(kind),
    Meaning::Elsewhere(_, registered, _) => registered.as_ref().is_none_or(|registered| registered == kind),
    Meaning::Alias(_) => true,
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    Meaning::Configuration => true,
  }
}

/// The entry of `entries` for `code`, in a stream of `kind` where the namespace registers codes by kind.
fn find<'table, Key: PartialEq>(
  entries: &'table [Entry<Key>],
  code: &Key,
  kind: Option<&StreamKind>,
) -> Option<&'table Entry<Key>> {
  entries
    .iter()
    .find(|entry| entry.code == *code && kind.is_none_or(|kind| fits(&entry.meaning, kind)))
}

/// What `meaning` names, or `None` for an alias, which names what another entry does; a configuration, which no entry
/// limits, may name a codec with any support.
fn named<Key>(meaning: &Meaning<Key>) -> Option<Found> {
  match meaning {
    Meaning::Codec(codec, support) => Some(Found::Codec(codec.clone(), *support)),
    Meaning::Elsewhere(namespace, _, most) => Some(Found::Elsewhere(namespace.clone(), *most)),
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    Meaning::Configuration => Some(Found::Configuration(Support::Parsed)),
    Meaning::Alias(_) => None,
  }
}

/// What `code` names in `entries`, an alias read through to the entry that it names, which the registry's tests hold to
/// be no alias.
fn resolve<Key: PartialEq>(entries: &[Entry<Key>], code: &Key, kind: Option<&StreamKind>) -> Found {
  let entry = find(entries, code, kind);
  let found = entry.and_then(|entry| match &entry.meaning {
    Meaning::Alias(target) => find(entries, target, kind).and_then(|target| named(&target.meaning)),
    meaning => named(meaning),
  });
  found.unwrap_or(Found::Unknown)
}
