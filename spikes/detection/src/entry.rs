/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The shape of an entry of the detection inventory and of a family's rule.

use crate::evaluation::Evaluation;
use crate::outcome::Family;
use crate::view::View;

/// The rule of an entry, over the bytes seen from where its format starts.
pub type Rule = fn(&View) -> Evaluation;

/// An entry of the detection inventory.
pub struct Entry {
  /// The format's name.
  pub name: &'static str,
  /// The release that first detects it.
  pub detected_from: &'static str,
  /// The release that first probes it.
  pub probed_from: &'static str,
  /// The file-name extensions that name it, in lowercase.
  pub extensions: &'static [&'static str],
  /// Its rule, or none for an entry of the file-name hint alone.
  pub rule: Option<Rule>,
  /// Whether its format may start after a leading ID3v2 tag.
  pub after_tag: bool,
}

/// A family's rule, which gives the family where no entry lists the specific type.
pub struct FamilyEntry {
  /// The family.
  pub family: Family,
  /// Its rule.
  pub rule: Rule,
  /// Whether its walker does not depend on the specific type, so that a probe continues as the family (section 7 of
  /// the proposal).
  pub walked: bool,
}
