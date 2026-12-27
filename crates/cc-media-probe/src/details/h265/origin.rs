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

//! `H265ParameterSetOrigin`, where an H.265 parameter set was read.

use super::constants::{CONFIGURATION_RECORD_NAME, SAMPLE_NAME};
use crate::string_enumeration::string_enumeration;

string_enumeration! {
  /// Where an H.265 parameter set was read: the configuration record or the stream's own data, with the catch-all of a
  /// newer version.
  ///
  /// ```
  /// use cc_media_probe::details::{H265Details, H265ParameterSetOrigin};
  ///
  /// fn sets_in_the_record(details: &H265Details) -> usize {
  ///     details
  ///         .sequence_parameter_sets()
  ///         .iter()
  ///         .filter(|set| matches!(set.origin(), H265ParameterSetOrigin::ConfigurationRecord))
  ///         .count()
  /// }
  ///
  /// assert_eq!(H265ParameterSetOrigin::Sample.as_str(), "sample");
  /// ```
  H265ParameterSetOrigin {
    /// The decoder configuration record: an `hvcC` box, Matroska's private data or an FLV sequence header.
    ConfigurationRecord => CONFIGURATION_RECORD_NAME,
    /// The stream's own data: a sample, a frame or packet, or the byte stream, as `hev1`, Matroska and the start-code
    /// stream let parameter sets sit there.
    Sample => SAMPLE_NAME,
  }
}
