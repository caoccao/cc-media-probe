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

//! `iec-61834-2.md` sections 3 to 7 and SMPTE ST 314 sections 4.3 to 4.6: the fields that a DV frame's header block
//! and auxiliary packs can give together, as the reader keeps them. Each structure's fields come together; the packs
//! follow the header block, the audio source pack after the video packs, and a pack that the sequence lacks leaves a
//! result partial by design, as do the packs that a transmitting flag marks invalid, which the reader passes over: the
//! video packs where `TF2` is set and the audio source pack where `TF1` is (the review of revision 206 of plan Phase 4,
//! task 7). A header block of an application identifier other than consumer DV's or the SMPTE formats', and an SMPTE
//! video source pack of a signal type other than 4:1:1 or 4:2:2, end the fields at themselves, of a system that this
//! version does not read.

use super::DvValues;
use super::constants::{CONSUMER, FOUR_ONE_ONE, FOUR_TWO_TWO, SMPTE};
use crate::details::Shape;

/// The shape of a DV frame's header block and packs.
pub(super) fn shape(values: &DvValues) -> Shape {
  let header = [
    values.sequence_flag.is_some(),
    values.track_application_identifier.is_some(),
    values.audio_application_identifier.is_some(),
    values.video_application_identifier.is_some(),
    values.subcode_application_identifier.is_some(),
    values.audio_transmitting_flag.is_some(),
    values.video_transmitting_flag.is_some(),
    values.subcode_transmitting_flag.is_some(),
  ];
  let source = [values.fifty_field_system.is_some(), values.video_signal_type.is_some()];
  let control = [
    values.display_mode.is_some(),
    values.frame_field_flag.is_some(),
    values.first_field_flag.is_some(),
    values.frame_change_flag.is_some(),
    values.interlace_flag.is_some(),
  ];
  let audio = [
    values.locked_mode_flag.is_some(),
    values.audio_frame_size.is_some(),
    values.channel_mode.is_some(),
    values.audio_mode.is_some(),
    values.audio_fifty_field_system.is_some(),
    values.audio_signal_type.is_some(),
    values.sampling_frequency.is_some(),
    values.quantization.is_some(),
  ];
  let groups = [&header[..], &source, &control, &audio];
  if !super::form::fits(values)
    || groups
      .iter()
      .any(|group| group.contains(&true) && group.contains(&false))
  {
    return Shape::Invalid;
  }
  let [header, source, control, audio] = groups.map(|group| group.first() == Some(&true));
  let invalid_video = values.video_transmitting_flag == Some(true);
  if (invalid_video && (source || control)) || (values.audio_transmitting_flag == Some(true) && audio) {
    return Shape::Invalid;
  }
  if !header {
    return if source || control || audio {
      Shape::Invalid
    } else {
      Shape::Empty
    };
  }
  match values.track_application_identifier {
    Some(CONSUMER) => {}
    Some(SMPTE)
      if values
        .video_signal_type
        .is_none_or(|kind| kind == FOUR_ONE_ONE || kind == FOUR_TWO_TWO) => {}
    // At an application identifier that it does not read, the parser stops at the header block, and at an SMPTE signal
    // type at pack 39, before the source control pack 40 and the audio blocks (the review of revision 209 of plan Phase
    // 4, task 7).
    application => {
      return Shape::Future {
        stopped: !control && !audio && (!source || application == Some(SMPTE)),
      };
    }
  }
  if source && control && audio {
    Shape::Complete
  } else {
    Shape::Partial
  }
}
