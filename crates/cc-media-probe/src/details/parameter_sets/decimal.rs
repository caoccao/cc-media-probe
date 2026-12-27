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

//! A number of an H.264 or H.265 record that the form writes as a canonical decimal string: an identifier at its coded
//! width, such as `seq_parameter_set_id` (R24; `json-output.md` section 5.4), or a count of 64 bits, which the details
//! write as a string whatever its value (`api.md` section 12, "Wide fields are strings").

/// A number that the form writes as a canonical decimal string.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Decimal<Number>(pub(crate) Number);

#[cfg(feature = "serde")]
impl<Number: std::fmt::Display> serde::Serialize for Decimal<Number> {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    serializer.collect_str(&self.0)
  }
}

#[cfg(feature = "serde")]
impl<'input, Number: std::fmt::Display + std::str::FromStr> serde::Deserialize<'input> for Decimal<Number> {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    let text = String::deserialize(deserializer)?;
    crate::form::canonical(&text)
      .map(Self)
      .ok_or_else(|| <Input::Error as serde::de::Error>::custom(super::constants::DECIMAL_MESSAGE))
  }
}
