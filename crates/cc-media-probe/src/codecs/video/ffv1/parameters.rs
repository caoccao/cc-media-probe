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

//! RFC 9043, sections 4.1 and 4.2: the parameters of FFV1, in the order of section 4.2, each kept as decoded. They take
//! one context of their own, which every value and flag of theirs shares ("has its own initial states, all set to
//! 128"), and a flag takes its context's first state, as a nonbinary value's first decision does (Figure 21); each
//! quantization table of a set takes a context of its own, and a custom state transition table moves the slices' states
//! alone, not those of the parameters after it, as the records and frames that the spike of plan Phase 4, task 7,
//! decoded showed, which the RFC leaves unsaid. A version that this representation cannot carry is malformed at
//! it, and a version that this version does not read, or a development variant of version 3, stops there. A run of a
//! quantization table past its 128 entries, a set's context count past 32,768 and a set count of 0 or past 8 are
//! malformed (sections 4.1.2 and 4.2.13).

use super::constants::{
  CONTEXT_INPUTS, CONTEXT_SIZE, CONTEXTS_PER_SCALE, CUSTOM_TABLE, INITIAL_STATE, MOST_CONTEXTS, STATES, TABLE_HALF,
};
use super::range::{Bytes, RangeDecoder, Transitions};
use crate::codecs::reading::Stop;
use crate::details::ffv1::Ffv1Values;
use crate::details::ffv1::constants::{FRAME_VERSIONS, MOST_TABLE_SETS, RECORD_VERSION, STABLE_MICRO_VERSION};

/// Decodes the parameters of a configuration record, `record`, or of a key frame, with `decoder`.
pub(super) fn parameters<Source: Bytes>(
  values: &mut Ffv1Values,
  decoder: &mut RangeDecoder<Source>,
  record: bool,
) -> Result<(), Stop> {
  let mut states = [INITIAL_STATE; CONTEXT_SIZE];
  let version = decoder.unsigned(&mut states)?; // version
  values.version = Some(version);
  match version {
    RECORD_VERSION if !record => return Err(Stop::Malformed),
    _ if FRAME_VERSIONS.contains(&version) && record => return Err(Stop::Malformed),
    _ if version != RECORD_VERSION && !FRAME_VERSIONS.contains(&version) => return Err(Stop::Version),
    _ => {}
  }
  if record {
    let micro = decoder.unsigned(&mut states)?; // micro_version
    values.micro_version = Some(micro);
    if micro < STABLE_MICRO_VERSION {
      return Err(Stop::Version);
    }
  }
  let coder = decoder.unsigned(&mut states)?; // coder_type
  values.coder_type = Some(coder);
  if coder >= CUSTOM_TABLE {
    let mut deltas = [0; STATES];
    for delta in deltas.iter_mut().skip(1) {
      *delta = decoder.value(&mut states, true)?; // state_transition_delta
    }
    // The custom table moves the slices' states alone: the parameters after it keep the default one (the spike of plan
    // Phase 4, task 7). A delta that moves a state out of a byte's range gives no table.
    Transitions::new(deltas.get(1..)).ok_or(Stop::Malformed)?;
  }
  values.colorspace_type = Some(decoder.unsigned(&mut states)?); // colorspace_type
  if version >= 1 {
    values.bits_per_raw_sample = Some(decoder.unsigned(&mut states)?); // bits_per_raw_sample
  }
  values.chroma_planes = Some(decoder.flag(&mut states)?); // chroma_planes
  values.log2_horizontal_chroma_subsample = Some(decoder.unsigned(&mut states)?); // log2_h_chroma_subsample
  values.log2_vertical_chroma_subsample = Some(decoder.unsigned(&mut states)?); // log2_v_chroma_subsample
  values.extra_plane = Some(decoder.flag(&mut states)?); // extra_plane
  let mut sets = 1;
  if record {
    values.horizontal_slices_minus_one = Some(decoder.unsigned(&mut states)?); // num_h_slices - 1
    values.vertical_slices_minus_one = Some(decoder.unsigned(&mut states)?); // num_v_slices - 1
    let count = decoder.unsigned(&mut states)?; // quant_table_set_count
    values.quantization_table_set_count = Some(count);
    sets = usize::try_from(count).unwrap_or(usize::MAX);
    if sets == 0 || sets > MOST_TABLE_SETS {
      return Err(Stop::Malformed);
    }
  }
  // At most 8 sets, whose context counts take storage of a fixed size, which the budgets need not count (plan section
  // 7.5; the review of revision 206 of plan Phase 4, task 7).
  let mut contexts = [0; MOST_TABLE_SETS];
  for slot in contexts.iter_mut().take(sets) {
    *slot = table_set(decoder)?;
  }
  if record {
    let mut initial = [[INITIAL_STATE; CONTEXT_SIZE]; CONTEXT_SIZE];
    for &count in contexts.iter().take(sets) {
      if decoder.flag(&mut states)? {
        // states_coded: each initial state's delta, its index's context of the range coder (section 4.2.15).
        for _ in 0..count {
          for context in &mut initial {
            decoder.value(context, true)?; // initial_state_delta
          }
        }
      }
    }
    values.error_correction = Some(decoder.unsigned(&mut states)?); // ec
    values.intra = Some(decoder.unsigned(&mut states)?); // intra
  }
  Ok(())
}

/// Decodes a quantization table set, each table with a context of its own, and gives its context count (section 4.1).
fn table_set<Source: Bytes>(decoder: &mut RangeDecoder<Source>) -> Result<u64, Stop> {
  let mut scale: u64 = 1;
  for _ in 0..CONTEXT_INPUTS {
    let mut states = [INITIAL_STATE; CONTEXT_SIZE];
    let mut filled: u64 = 0;
    let mut runs: u64 = 0;
    while filled < TABLE_HALF {
      let length = u64::from(decoder.unsigned(&mut states)?).saturating_add(1); // len - 1
      filled = filled.saturating_add(length);
      runs = runs.saturating_add(1);
    }
    if filled > TABLE_HALF {
      return Err(Stop::Malformed);
    }
    scale = scale.saturating_mul(runs.saturating_add(runs).saturating_sub(1));
  }
  let contexts = scale.div_ceil(CONTEXTS_PER_SCALE);
  if contexts > MOST_CONTEXTS {
    return Err(Stop::Malformed);
  }
  Ok(contexts)
}
