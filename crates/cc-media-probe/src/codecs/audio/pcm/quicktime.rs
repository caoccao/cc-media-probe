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

//! QuickTime File Format, Sound sample descriptions versions 0, 1 and 2, starting at version.
//! The container supplies the data format and reads extension atoms separately.

use super::PcmHeader;
use crate::codecs::reading::{Record, Stop};
use crate::details::pcm::constants::{CODE_BYTES, MINIMUM_SIZE, SECOND};

pub(super) fn read(header: &mut PcmHeader, record: &mut Record<'_>, code: [u8; CODE_BYTES]) -> Result<(), Stop> {
  let reader = &mut record.reader;
  let values = &mut header.values;
  let version = reader.big_endian()?; // version
  values.data_format = Some(code); // dataFormat
  values.sound_version = Some(version);
  if version > SECOND {
    return Err(Stop::Version);
  }
  values.revision_level = Some(reader.big_endian()?); // revisionLevel
  values.vendor = Some(reader.big_endian()?); // vendor
  if version == SECOND {
    values.always_3 = Some(reader.big_endian()?); // always3
    values.always_16 = Some(reader.big_endian()?); // always16
    values.always_minus_2 = Some(reader.big_endian()?); // alwaysMinus2
    values.always_0 = Some(reader.big_endian()?); // always0
    values.always_65536 = Some(reader.big_endian()?); // always65536
    let size = reader.big_endian()?; // sizeOfStructOnly
    values.structure_size = Some(size);
    if size < MINIMUM_SIZE {
      return Err(Stop::Malformed);
    }
    header.rate_bits = Some(reader.big_endian()?); // audioSampleRate
    values.audio_channels = Some(reader.big_endian()?); // numAudioChannels
    values.always_7f000000 = Some(reader.big_endian()?); // always7F000000
    values.constant_bits_per_channel = Some(reader.big_endian()?); // constBitsPerChannel
    values.format_specific_flags = Some(reader.big_endian()?); // formatSpecificFlags
    values.constant_bytes_per_audio_packet = Some(reader.big_endian()?); // constBytesPerAudioPacket
    values.constant_frames_per_audio_packet = Some(reader.big_endian()?); // constLPCMFramesPerAudioPacket
  } else {
    values.number_of_channels = Some(reader.big_endian()?); // numberOfChannels
    values.sample_size = Some(reader.big_endian()?); // sampleSize
    values.compression_identifier = Some(reader.big_endian()?); // compressionID
    values.packet_size = Some(reader.big_endian()?); // packetSize
    values.sample_rate = Some(reader.big_endian()?); // sampleRate
    if version == 1 {
      values.samples_per_packet = Some(reader.big_endian()?); // samplesPerPacket
      values.bytes_per_packet = Some(reader.big_endian()?); // bytesPerPacket
      values.bytes_per_frame = Some(reader.big_endian()?); // bytesPerFrame
      values.bytes_per_sample = Some(reader.big_endian()?); // bytesPerSample
    }
  }
  Ok(())
}
