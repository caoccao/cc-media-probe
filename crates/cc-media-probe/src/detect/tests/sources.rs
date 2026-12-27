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

//! The sources of the inventory's rules (plan section 5.5), which the crate does not compile without: each a
//! document of the manifests of `docs/specs/`, as the coverage table names it, with the parts that the rule follows.
//! The manifests are files of the repository, so the test runs in repository builds alone.

#![cfg(cc_media_probe_repository)]

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::Format;
use crate::detect::entry::{Citation, Entry, Family, FamilyEntry, Rule, sourced};
use crate::detect::evaluation::Evaluation;
use crate::detect::inventory::{FAMILIES, INVENTORY};
use crate::detect::view::View;

/// The documents that a source may name: each identifier of the manifest of documents, `rfcNNNN` for each RFC of the
/// manifest of RFCs, and the file name of each description of a paid standard.
fn documents() -> BTreeSet<String> {
  let specifications = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/specs");
  let first_cells = |manifest: &Path| -> Vec<String> {
    let text = fs::read_to_string(manifest).unwrap();
    let rows = text.lines().skip(1);
    rows.map(|row| row.split('\t').next().unwrap().to_owned()).collect()
  };
  let mut documents: BTreeSet<String> = first_cells(&specifications.join("manifest.tsv")).into_iter().collect();
  let rfcs = first_cells(&specifications.join("rfc").join("manifest.tsv"));
  documents.extend(rfcs.iter().map(|number| format!("rfc{number}")));
  for entry in fs::read_dir(specifications.join("iso-iec")).unwrap() {
    let name = entry.unwrap().file_name().into_string().unwrap();
    if name != "README.md" {
      documents.insert(name);
    }
  }
  documents
}

#[test]
fn every_rule_names_documents_of_the_manifests() {
  let documents = documents();
  let entries = INVENTORY.iter().flat_map(|entry| entry.sources);
  for (document, parts) in entries.chain(FAMILIES.iter().flat_map(|family| family.sources)) {
    assert!(documents.contains(*document), "{document} is in no manifest");
    assert!(!parts.is_empty(), "{document} names no part");
  }
  // VobButtons alone matches nothing but its file name (R22), so it alone names no source.
  let unsourced: Vec<Format> = INVENTORY
    .iter()
    .filter(|entry| entry.sources.is_empty())
    .map(|entry| entry.format.clone())
    .collect();
  assert_eq!(unsourced, [Format::VobButtons]);
}

/// A rule that matches nothing.
fn nothing(_: &View) -> Evaluation {
  Evaluation::NoMatch
}

#[test]
fn a_rule_without_a_source_is_refused() {
  // The assertion of the inventory runs as the crate compiles; the same function, run here, refuses an entry with a
  // rule and no source, and a family without one, while an entry of a hint alone needs none.
  assert!(sourced(&INVENTORY, &FAMILIES));
  let entry = |rule: Option<Rule>, sources: &'static [Citation]| Entry {
    format: Format::Ogg,
    extensions: &[],
    rule,
    after_tag: false,
    sources,
  };
  let family = |sources: &'static [Citation]| FamilyEntry {
    family: Family::Riff,
    format: Format::Riff,
    rule: nothing,
    sources,
  };
  let cited: &'static [Citation] = &[("rfc3533", "6")];
  assert!(sourced(
    &[entry(None, &[]), entry(Some(nothing), cited)],
    &[family(cited)]
  ));
  assert!(!sourced(&[entry(Some(nothing), &[])], &[family(cited)]));
  assert!(!sourced(&[entry(Some(nothing), cited)], &[family(&[])]));
}
