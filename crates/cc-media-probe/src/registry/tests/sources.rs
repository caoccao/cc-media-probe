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

//! The sources of the registry's entries (plan section 5.5), which the crate does not compile without: each a
//! document that the coverage table's row of its registry names (`docs/specs/coverage.tsv`), so that a table cites no
//! document that the row of its deliverable lacks. The coverage table is a file of the repository, so the test runs in
//! repository builds alone.

#![cfg(cc_media_probe_repository)]

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::model::CodecNamespace;
use crate::registry::entry::{Entry, Meaning, Support, cited};
use crate::registry::iso_sample_entry::ISO_SAMPLE_ENTRIES;
use crate::registry::matroska::MATROSKA_CODEC_IDENTIFIERS;
use crate::registry::mpeg4_object_type::MPEG4_OBJECT_TYPES;
use crate::registry::quicktime::QUICKTIME_CODES;
use crate::registry::riff_video::RIFF_FOUR_CHARACTER_CODES;
use crate::registry::wave_format::WAVE_FORMAT_TAGS;
use crate::{Codec, StreamKind};

/// The documents that the coverage table's row of `key` names, each before its colon.
fn row_documents(key: &str) -> BTreeSet<String> {
  let coverage = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/specs/coverage.tsv");
  let text = fs::read_to_string(coverage).unwrap();
  let row = text.lines().find(|row| row.split('\t').next() == Some(key)).unwrap();
  let sources = row.split('\t').nth(4).unwrap();
  let documents = sources
    .split("; ")
    .map(|source| source.split_once(": ").unwrap().0.to_owned());
  documents.collect()
}

/// The documents that the entries of `entries` cite.
fn cited_documents<Code>(entries: &[Entry<Code>]) -> BTreeSet<String> {
  entries.iter().map(|entry| entry.source.0.to_owned()).collect()
}

#[test]
fn every_entry_cites_a_document_of_its_registrys_coverage_row() {
  for (key, cited_by_entries) in [
    (
      "registry.matroska-codec-ids",
      cited_documents(MATROSKA_CODEC_IDENTIFIERS),
    ),
    ("registry.riff-video-fourcc", cited_documents(RIFF_FOUR_CHARACTER_CODES)),
    ("registry.wave-format-tags", cited_documents(WAVE_FORMAT_TAGS)),
    ("registry.iso-sample-entries", cited_documents(ISO_SAMPLE_ENTRIES)),
    ("registry.mpeg4-object-types", cited_documents(MPEG4_OBJECT_TYPES)),
    ("registry.quicktime-codes", cited_documents(QUICKTIME_CODES)),
  ] {
    let row = row_documents(key);
    let missing: Vec<&String> = cited_by_entries.difference(&row).collect();
    assert!(missing.is_empty(), "{key} lacks {missing:?}");
  }
  // the rule of a SubFormat GUID follows the template of RFC 2361 and the extensible format's page
  let wave = row_documents("registry.wave-format-tags");
  assert!(wave.contains("rfc2361") && wave.contains("microsoft-waveformatextensible"));
}

#[test]
fn a_table_whose_entry_cites_no_source_is_refused() {
  let uncited = [Entry::alias("A_X", "A_Y", ("", "1"))];
  assert!(!cited(&uncited));
  let without_part = [Entry::alias("A_X", "A_Y", ("rfc2361", ""))];
  assert!(!cited(&without_part));
  assert!(cited(MATROSKA_CODEC_IDENTIFIERS));
  // each kind of entry, built as a table builds it
  let built = [
    Entry::codec(
      "A_FLAC",
      Codec::Flac,
      Support::Parsed,
      ("ietf-draft-cellar-codec", "3.4.20"),
    ),
    Entry::elsewhere(
      "A_MS/ACM",
      CodecNamespace::WaveFormatTag,
      ("ietf-draft-cellar-codec", "3.4.25"),
    ),
  ];
  assert!(cited(&built));
  assert_eq!(built[0].meaning, Meaning::Codec(Codec::Flac, Support::Parsed));
  assert_eq!(
    built[1].meaning,
    Meaning::Elsewhere(CodecNamespace::WaveFormatTag, None, Support::Parsed)
  );
  let codes = [
    Entry::elsewhere_for(
      *b"mp4a",
      CodecNamespace::Mpeg4ObjectType,
      StreamKind::Audio,
      ("apple-quicktime-file-format", "Sound sample descriptions"),
    ),
    Entry::configuration(*b"stpp", ("iso-iec-14496-30.md", "3")),
    Entry::elsewhere_identified(
      *b"m4ae",
      CodecNamespace::Mpeg4ObjectType,
      ("mp4ra-sample-entries", "Sample entries"),
    ),
  ];
  assert!(cited(&codes));
  let pointed = Meaning::Elsewhere(
    CodecNamespace::Mpeg4ObjectType,
    Some(StreamKind::Audio),
    Support::Parsed,
  );
  assert_eq!(codes[0].meaning, pointed);
  assert_eq!(codes[1].meaning, Meaning::Configuration);
  let limited = Meaning::Elsewhere(CodecNamespace::Mpeg4ObjectType, None, Support::IdentificationOnly);
  assert_eq!(codes[2].meaning, limited);
}
