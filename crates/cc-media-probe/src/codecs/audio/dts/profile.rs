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

//! ETSI TS 102 114 V1.6.1, sections 5.4.2 and 7.5.3.4, tables 7-14 and 7-15, annex E table E-2: the profile, the
//! coding components joined in table 7-15's bit order, such as `Core+XLL`, with the coded value of
//! `nuCoreExtensionMask`, of the coding mode where there is no mask, or of the box's `StreamConstruction`; a core frame
//! alone has the name only (the maintainer's choice at plan Phase 4, task 5, part 5c).

use super::constants::{
  COMPONENT_SEPARATOR, COMPONENTS, CORE_SUBSTREAM_CENTER_SURROUND, CORE_SUBSTREAM_CHANNELS, CORE_SUBSTREAM_CORE,
  CORE_SUBSTREAM_X96, LOSSLESS_NAME, LOW_BIT_RATE_NAME,
};
use super::layout::{Extension, extension};
use crate::details::dts::constants::{LOSSLESS_MODE, LOW_BIT_RATE_MODE};
use crate::details::dts::{DtsAssetValues, DtsValues};

/// A profile's name and its coded value.
pub(super) struct Named {
  pub(super) name: String,
  pub(super) code: Option<u64>,
}

/// The names of the components of `mask` in table 7-15's bit order, each once, joined; none for no component.
pub(super) fn components(mask: u16) -> Option<String> {
  let mut names: Vec<&str> = Vec::new();
  for &(bit, name) in &COMPONENTS {
    if mask & bit != 0 && !names.contains(&name) {
      names.push(name);
    }
  }
  (!names.is_empty()).then(|| names.join(COMPONENT_SEPARATOR))
}

/// A core frame alone: its core with the extension that `EXT_AUDIO` names in the core substream (table 5-11), the
/// name only; none for a reserved extension.
pub(super) fn core(values: &DtsValues) -> Option<Named> {
  let extension = match extension(values)? {
    Extension::Absent => 0,
    Extension::CenterSurround => CORE_SUBSTREAM_CENTER_SURROUND,
    Extension::X96 => CORE_SUBSTREAM_X96,
    Extension::Channels => CORE_SUBSTREAM_CHANNELS,
    Extension::Reserved => return None,
  };
  Some(Named {
    name: components(CORE_SUBSTREAM_CORE | extension)?,
    code: None,
  })
}

/// An asset's coding components: those of `nuCoreExtensionMask` in mode 0, XLL in mode 1 and LBR in mode 2 (table
/// 7-14); the auxiliary mode names none.
pub(super) fn asset(asset: &DtsAssetValues) -> Option<Named> {
  let mode = asset.coding_mode?;
  let (name, code) = match mode {
    LOSSLESS_MODE => (LOSSLESS_NAME.to_owned(), u64::from(mode)),
    LOW_BIT_RATE_MODE => (LOW_BIT_RATE_NAME.to_owned(), u64::from(mode)),
    _ => {
      let mask = asset.core_extension_mask?;
      (components(mask)?, u64::from(mask))
    }
  };
  Some(Named { name, code: Some(code) })
}
