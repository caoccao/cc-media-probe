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

//! The stored fields of a DV frame's DIF header block and of the auxiliary packs of its first DIF sequence
//! (`iec-61834-2.md` sections 3 to 7; SMPTE ST 314 tables 6, 13, 14 and 16). Each completed structure survives
//! truncation.

#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::details::Shape;
#[cfg(feature = "serde")]
use crate::details::detail_value::DecimalIdentifier;
use crate::details::header::header_details;

header_details! {
  /// The fields of a DV frame's DIF header block, which identify its system, with those of the video source pack, the
  /// video source control pack and the audio source pack of its first DIF sequence, each the first pack of its kind
  /// among the sequence's video and audio auxiliary packs (`iec-61834-2.md` sections 3 to 7; SMPTE ST 314 sections 4.3
  /// to 4.6). A pack that the sequence lacks leaves its fields absent, a cut leaves the structures after it absent, and
  /// a frame of a system that this version does not read keeps the fields through the structure that names it. The
  /// subcode, the video and the audio data are not read, and of each pack only the fields below.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, DvDetails};
  ///
  /// fn header(details: &CodecDetails) -> Option<&DvDetails> {
  ///     match details {
  ///         CodecDetails::Dv(header) => Some(header),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  DvDetails, DvValues {
    /// `DSF`, the DIF sequence flag: 0 for 10 DIF sequences in a channel, the 525/60 system, 1 for 12, the 625/50.
    sequence_flag: bool,
    /// `APT`, the track application identifier: 000 for consumer DV, 001 for the SMPTE formats, 111 unknown.
    track_application_identifier: u8 => DecimalIdentifier,
    /// `AP1`, the audio application identifier.
    audio_application_identifier: u8 => DecimalIdentifier,
    /// `AP2`, the video application identifier.
    video_application_identifier: u8 => DecimalIdentifier,
    /// `AP3`, the subcode application identifier.
    subcode_application_identifier: u8 => DecimalIdentifier,
    /// `TF1`: whether the audio DIF blocks' data are invalid.
    audio_transmitting_flag: bool,
    /// `TF2`: whether the VAUX and video DIF blocks' data are invalid.
    video_transmitting_flag: bool,
    /// `TF3`: whether the subcode DIF blocks' data are invalid.
    subcode_transmitting_flag: bool,
    /// The video source pack's `50/60`: whether the system has 50 fields a second.
    fifty_field_system: bool,
    /// The video source pack's `STYPE`: 00000 for 4:1:1 and 00100 for 4:2:2 compression in the SMPTE formats.
    video_signal_type: u8,
    /// The video source control pack's `DISP`, the display mode: 000 for 4:3 and 010 for 16:9 in the SMPTE formats.
    display_mode: u8,
    /// `FF`: whether both fields are delivered, rather than one field twice.
    frame_field_flag: bool,
    /// `FS`: whether field 1 is delivered first, rather than field 2.
    first_field_flag: bool,
    /// `FC`: whether the picture differs from the previous frame's.
    frame_change_flag: bool,
    /// `IL`: whether the video is interlaced.
    interlace_flag: bool,
    /// The audio source pack's `LF`: 0 when the audio's sampling is locked to the video.
    locked_mode_flag: bool,
    /// `AF SIZE`: the audio samples in the frame, as a code.
    audio_frame_size: u8,
    /// The channel mode of bits 7 to 5 of `PC2`: the consumer channel mode, 0 for 2 channels and 1 for 4, or the
    /// SMPTE formats' 0 and `CHN`, 00 for one channel in an audio block.
    channel_mode: u8,
    /// `AUDIO MODE`: the contents of each channel.
    audio_mode: u8,
    /// The audio source pack's `50/60`.
    audio_fifty_field_system: bool,
    /// The audio source pack's `STYPE`: in the SMPTE formats, 00000 for 2 audio blocks a frame and 00010 for 4.
    audio_signal_type: u8,
    /// `SMP`, the sampling frequency: 0 for 48 kHz, and in consumer DV 1 for 44.1 kHz and 2 for 32 kHz.
    sampling_frequency: u8,
    /// `QU`, the quantization: 0 for 16-bit linear, and in consumer DV 1 for 12-bit nonlinear.
    quantization: u8,
  }
  fits = DvDetails::fits;
}

#[cfg(feature = "serde")]
impl DvDetails {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl DvDetails {
  fn shape(&self) -> Shape {
    super::validation::shape(&self.kept.values)
  }
}
