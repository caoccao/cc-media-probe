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

//! `H264ParameterSetOrigin`, where an H.264 parameter set was read (`api.md` section 11.5).

use super::constants::{CONFIGURATION_RECORD_NAME, PARAMETER_SET_TRACK_NAME, SAMPLE_NAME};
use crate::string_enumeration::string_enumeration;

string_enumeration! {
  /// Where an H.264 parameter set was read: the configuration record, the stream's own data, or a parameter-set track
  /// that an ISO track links (`api.md` section 11.5), with the catch-all of a newer version.
  ///
  /// ```
  /// use cc_media_probe::details::{H264Details, H264ParameterSetOrigin};
  ///
  /// fn sets_in_the_record(details: &H264Details) -> usize {
  ///     details
  ///         .sequence_parameter_sets()
  ///         .iter()
  ///         .filter(|set| matches!(set.origin(), H264ParameterSetOrigin::ConfigurationRecord))
  ///         .count()
  /// }
  ///
  /// assert_eq!(H264ParameterSetOrigin::Sample.as_str(), "sample");
  /// ```
  H264ParameterSetOrigin {
    /// The decoder configuration record: an `avcC` box, Matroska's private data or an FLV sequence header.
    ConfigurationRecord => CONFIGURATION_RECORD_NAME,
    /// The stream's own data: a sample, a frame or packet, or the byte stream, as `avc3`, Matroska and the start-code
    /// stream let parameter sets sit there (the maintainer's choice at plan Phase 4, task 8).
    Sample => SAMPLE_NAME,
    /// A sample of a parameter-set track, `avcp`, that an ISO track links (plan Phase 6).
    ParameterSetTrack => PARAMETER_SET_TRACK_NAME,
  }
}
