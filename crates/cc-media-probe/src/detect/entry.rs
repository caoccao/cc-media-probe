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

//! The shape of an entry of the detection inventory and of a family's rule (`docs/design/detection.md` sections 3
//! and 7), each with the sources of its rule, which plan section 5.5 requires of every entry of the signature table:
//! the inventory asserts as it compiles that every rule names one.

use super::evaluation::Evaluation;
use super::view::View;
use crate::Format;

/// The rule of an entry, over the bytes seen from where its format starts.
pub(crate) type Rule = fn(&View) -> Evaluation;

/// A source that a rule follows: a document of the manifests, named as the coverage table names it, `rfc8794` for an
/// RFC and `iso-iec-13818-7.md` for the description of a paid standard, and the parts of it that the rule follows.
pub(crate) type Citation = (&'static str, &'static str);

/// A family that detection is certain of when no entry lists the specific type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Family {
  /// The ISO base media family.
  IsoBaseMedia,
  /// The RIFF family.
  Riff,
}

impl Family {
  /// The format that names the family.
  pub(crate) fn format(self) -> Format {
    let known = super::inventory::FAMILIES.iter().find(|known| known.family == self);
    known.map_or(Format::IsoBaseMedia, |known| known.format.clone())
  }
}

/// An entry of the detection inventory.
pub(crate) struct Entry {
  /// The format.
  pub(crate) format: Format,
  /// The file-name extensions that name it, in lowercase.
  pub(crate) extensions: &'static [&'static str],
  /// Its rule, or none for an entry of the file-name hint alone.
  pub(crate) rule: Option<Rule>,
  /// Whether its format may start after a leading ID3v2 tag.
  pub(crate) after_tag: bool,
  /// The sources of its rule, none for an entry of the file-name hint alone.
  pub(crate) sources: &'static [Citation],
}

/// A family's rule, which gives the family where no entry lists the specific type.
pub(crate) struct FamilyEntry {
  /// The family.
  pub(crate) family: Family,
  /// The format that names it.
  pub(crate) format: Format,
  /// Its rule.
  pub(crate) rule: Rule,
  /// The sources of its rule.
  pub(crate) sources: &'static [Citation],
}

/// Whether every rule names its sources, each entry's that has a rule and each family's, so that a rule without a
/// source does not compile, where the inventory asserts it (plan section 5.5).
pub(crate) const fn sourced(entries: &[Entry], families: &[FamilyEntry]) -> bool {
  let (mut entries, mut families) = (entries, families);
  while let [entry, rest @ ..] = entries {
    if entry.rule.is_some() && entry.sources.is_empty() {
      return false;
    }
    entries = rest;
  }
  while let [family, rest @ ..] = families {
    if family.sources.is_empty() {
      return false;
    }
    families = rest;
  }
  true
}
