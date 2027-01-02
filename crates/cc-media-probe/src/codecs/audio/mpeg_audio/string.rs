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

//! RFC 6381 section 3.3. Only a container with an mp4a indication calls this builder.

use super::constants::{CONFIGURATION, INDICATIONS, MPEG4_AUDIO};
use crate::Codec;
use crate::details::audio_specific_configuration::form::valid_object;
use crate::registry::{Found, Support};
use crate::utilities::decimal;

/// Complete the registry's configuration lookup without raising the enclosing entry's support.
pub(crate) fn resolve(object: Option<u8>, most: Support) -> Found {
  match object.map(crate::details::audio_specific_configuration::codec) {
    None | Some(Codec::Unknown) => Found::Unknown,
    Some(codec) => Found::Codec(codec, Support::Parsed.within(most)),
  }
}

/// The outer object type selects the string, even when the underlying object is another type.
pub(crate) fn codec_string(indication: u8, object: Option<u8>) -> Option<String> {
  if indication == CONFIGURATION {
    let value = decimal(u64::from(object.filter(|&value| valid_object(value))?));
    return Some([MPEG4_AUDIO, &value].concat());
  }
  INDICATIONS
    .iter()
    .find_map(|&(code, text)| (code == indication).then(|| text.to_owned()))
}
