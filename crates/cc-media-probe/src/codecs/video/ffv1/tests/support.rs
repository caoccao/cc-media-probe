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

//! The parameters that the tests encode, in a configuration record with its CRC parity or in a key frame, and the
//! helpers that read them.

use super::encoder::Encoder;
use crate::codecs::reading::Mapped;
use crate::details::{CodecDetails, Ffv1Details};
use crate::utilities::{Crc32, FFV1_CRC};

/// The fields of the parameters that the tests encode, in the order of RFC 9043 section 4.2.
#[derive(Clone)]
pub(super) struct Parameters {
  pub(super) version: i64,
  pub(super) micro_version: i64,
  pub(super) coder_type: i64,
  pub(super) deltas: Vec<i64>,
  pub(super) colorspace_type: i64,
  pub(super) bits_per_raw_sample: i64,
  pub(super) chroma_planes: bool,
  pub(super) log2_subsamples: (i64, i64),
  pub(super) extra_plane: bool,
  pub(super) slices_minus_one: (i64, i64),
  /// Each set's five tables, each the `len - 1` of its runs.
  pub(super) sets: Vec<[Vec<i64>; 5]>,
  /// Each set's initial state deltas, where coded.
  pub(super) states: Vec<Option<Vec<i64>>>,
  pub(super) error_correction: i64,
  pub(super) intra: i64,
}

impl Parameters {
  /// The parameters of a version 3 record of 8-bit 4:2:0 YCbCr in 2 by 2 slices, with one quantization table set of 8
  /// contexts, no initial states, a CRC in each slice and frames of both kinds.
  pub(super) fn record() -> Self {
    Self {
      version: 3,
      micro_version: 4,
      coder_type: 1,
      deltas: Vec::new(),
      colorspace_type: 0,
      bits_per_raw_sample: 8,
      chroma_planes: true,
      log2_subsamples: (1, 1),
      extra_plane: false,
      slices_minus_one: (1, 1),
      sets: vec![[vec![0, 2, 123], vec![0, 126], vec![127], vec![127], vec![127]]],
      states: vec![None],
      error_correction: 1,
      intra: 0,
    }
  }

  /// The parameters of a version 1 key frame of 10-bit 4:2:2 YCbCr with alpha.
  pub(super) fn frame() -> Self {
    Self {
      version: 1,
      bits_per_raw_sample: 10,
      log2_subsamples: (1, 0),
      extra_plane: true,
      ..Self::record()
    }
  }

  /// Encodes the parameters with `encoder`, as a record does where `record`, as a key frame does otherwise.
  fn encode(&self, encoder: &mut Encoder, record: bool) {
    let mut states = [128; 32];
    encoder.value(&mut states, self.version, false);
    if record {
      encoder.value(&mut states, self.micro_version, false);
    }
    encoder.value(&mut states, self.coder_type, false);
    for &delta in &self.deltas {
      encoder.value(&mut states, delta, true);
    }
    encoder.value(&mut states, self.colorspace_type, false);
    if self.version >= 1 {
      encoder.value(&mut states, self.bits_per_raw_sample, false);
    }
    encoder.bit(&mut states[0], self.chroma_planes);
    encoder.value(&mut states, self.log2_subsamples.0, false);
    encoder.value(&mut states, self.log2_subsamples.1, false);
    encoder.bit(&mut states[0], self.extra_plane);
    if record {
      encoder.value(&mut states, self.slices_minus_one.0, false);
      encoder.value(&mut states, self.slices_minus_one.1, false);
      encoder.value(&mut states, i64::try_from(self.sets.len()).unwrap(), false);
    }
    for set in &self.sets {
      for table in set {
        let mut table_states = [128; 32];
        for &run in table {
          encoder.value(&mut table_states, run, false);
        }
      }
    }
    if record {
      let mut initial = [[128; 32]; 32];
      for coded in &self.states {
        encoder.bit(&mut states[0], coded.is_some());
        for (index, &delta) in coded.iter().flatten().enumerate() {
          encoder.value(&mut initial[index % 32], delta, true);
        }
      }
      encoder.value(&mut states, self.error_correction, false);
      encoder.value(&mut states, self.intra, false);
    }
  }

  /// A configuration record of the parameters, with the CRC parity that leaves its remainder 0 (section 4.3.2).
  pub(super) fn record_bytes(&self) -> Vec<u8> {
    let mut encoder = Encoder::new();
    self.encode(&mut encoder, true);
    let mut bytes = encoder.finish();
    let mut checksum = Crc32::new(&FFV1_CRC);
    checksum.update(&bytes);
    bytes.extend(checksum.value().to_be_bytes());
    bytes
  }

  /// A key frame of the parameters, then `slices` bytes of slices, which are not read.
  pub(super) fn frame_bytes(&self, slices: usize) -> Vec<u8> {
    let mut encoder = Encoder::new();
    let mut keyframe = 128;
    encoder.bit(&mut keyframe, true);
    self.encode(&mut encoder, false);
    let mut bytes = encoder.finish();
    bytes.resize(bytes.len().checked_add(slices).unwrap(), 0x5a);
    bytes
  }
}

pub(super) fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

pub(super) fn details(mapped: &Mapped) -> &Ffv1Details {
  let CodecDetails::Ffv1(details) = &mapped.details else {
    panic!("{:?}", mapped.details);
  };
  details
}
