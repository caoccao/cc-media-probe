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

//! `Consistent`, the check of each record that the tests read.

use crate::details::{CodecDetails, ElementVersionNote, FormatDetails, MatroskaDetails, MatroskaTrackDetails};
use crate::error::ErrorRecord;
use crate::model::{AudioInformation, Protection, VideoInformation};
use crate::{MediaReport, Stream};

/// A record that a probe of this version can be asked about.
pub trait Consistent {
  /// Checks that a probe of this version gives the record for some input, as far as its bounds allow.
  ///
  /// # Errors
  ///
  /// What no input gives.
  fn check_consistency(&self) -> Result<(), &'static str>;
}

/// Gives each record its own check.
macro_rules! consistent {
  ($($record:ty => $check:path),+ $(,)?) => {
    $(impl Consistent for $record {
      fn check_consistency(&self) -> Result<(), &'static str> {
        $check(self)
      }
    })+
  };
}

consistent! {
  MediaReport => MediaReport::check_consistency,
  ErrorRecord => ErrorRecord::check_consistency,
  Stream => Stream::check_consistency,
  Protection => Protection::check_consistency,
  VideoInformation => VideoInformation::check_origins,
  AudioInformation => AudioInformation::check_origins,
  CodecDetails => CodecDetails::check_alone,
  FormatDetails => FormatDetails::check_alone,
  MatroskaDetails => MatroskaDetails::check_alone,
  MatroskaTrackDetails => MatroskaTrackDetails::check_alone,
  ElementVersionNote => ElementVersionNote::check_bound,
}
