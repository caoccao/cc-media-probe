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

//! The values of the SEI messages that the H.264 reader reads, the first of an access unit's first SEI NAL unit, a
//! buffering-period or recovery-point message (ITU-T H.264, sections 7.3.2.3, 7.3.2.3.1, 7.3.2.11, 7.4.2.1.1, D.1.1,
//! D.1.2, D.1.8, D.2.8, E.1.2 and E.2.2).

use super::super::delays::any_set_delays;
use std::sync::LazyLock;

/// `payloadType` of a buffering-period message (section D.1.1).
pub(crate) const BUFFERING_PERIOD: u64 = 0;
/// `payloadType` of a recovery-point message (section D.1.1).
pub(crate) const RECOVERY_POINT: u64 = 6;
/// The fewest bytes of the payload of a buffering-period or a recovery-point message, whose first field, an
/// Exp-Golomb code, takes a bit at least (sections 9.1, D.1.2 and D.1.8).
pub(crate) const FEWEST_PAYLOAD_BYTES: u64 = 1;
/// `ff_byte`, which adds 255 to a message's `payloadType` or `payloadSize` and continues it (section 7.3.2.3.1).
pub(crate) const EXTENDING_BYTE: u64 = 0xff;
/// The fewest bytes of an SEI NAL unit: its header, a message's `last_payload_type_byte` and `last_payload_size_byte`,
/// and the byte of its `rbsp_stop_one_bit` (sections 7.3.2.3 and 7.3.2.3.1).
pub(crate) const FEWEST_MESSAGE_BYTES: usize = 4;
/// The runs of zero bytes that an emulation prevention byte tells apart: none, one, and two or more (section 7.4.1).
pub(crate) const ZERO_RUNS: usize = 3;
/// The fewest bytes after an SEI message that another follows: that message's two fields and the stop bit's byte.
pub(crate) const FEWEST_FOLLOWING_BYTES: u64 = 3;
/// The last byte of a NAL unit whose stop bit starts it, after SEI messages of whole bytes: `rbsp_stop_one_bit` and
/// seven `rbsp_alignment_zero_bit`s (section 7.3.2.11).
pub(crate) const STOP_BYTE: u8 = 0x80;
/// The bits of a recovery-point message after `recovery_frame_cnt`: `exact_match_flag`, `broken_link_flag` and
/// `changing_slice_group_idc` (section D.1.8).
pub(crate) const RECOVERY_FLAG_BITS: u64 = 4;
/// The bits of `changing_slice_group_idc`, `u(2)`, the last of a recovery-point message's flags (section D.1.8).
pub(crate) const CHANGING_SLICE_GROUP_BITS: u64 = 2;
/// The largest `changing_slice_group_idc` (section D.2.8).
pub(crate) const LARGEST_CHANGING_SLICE_GROUP: u8 = 2;
/// The most frame numbers of a sequence parameter set, `MaxFrameNum` where `log2_max_frame_num_minus4` is 12, its
/// largest (equation 7-10, section 7.4.2.1.1), at or beyond which no set lets `recovery_frame_cnt` lie (section D.2.8).
pub(crate) const MOST_FRAME_NUMBERS: u64 = 65_536;
/// The bits that `MaxFrameNum` takes beyond `log2_max_frame_num_minus4`: it is 2 to their sum (equation 7-10).
pub(crate) const FRAME_NUMBER_BITS_OFFSET: u32 = 4;
/// The most alignment bits at the end of an SEI message's payload, `bit_equal_to_one` and the `bit_equal_to_zero`s
/// after it to the end of its byte (section D.1.1).
pub(crate) const PAYLOAD_ALIGNMENT_BITS: u64 = 7;
/// The fields of an SEI message before its payload, `payloadType` and `payloadSize`, each of its `ff_byte`s and a last
/// byte (section 7.3.2.3.1).
pub(crate) const MESSAGE_HEADER_FIELDS: u8 = 2;
/// The delay fields of each coded picture buffer in a buffering-period message, `initial_cpb_removal_delay` and
/// `initial_cpb_removal_delay_offset` (section D.1.2).
pub(crate) const DELAY_FIELDS: u64 = 2;
/// The lengths of the fields of the buffering-period and picture-timing messages that an `hrd_parameters()` gives,
/// which section E.2.2 calls for equal in both of a set's VUI: `initial_cpb_removal_delay_length_minus1`,
/// `cpb_removal_delay_length_minus1`, `dpb_output_delay_length_minus1` and `time_offset_length`.
pub(crate) const DECODER_LENGTHS: usize = 4;
/// The bits of the delay fields of an HRD whose `hrd_parameters()` are not present: one buffer, `cpb_cnt_minus1`
/// inferred 0, with two fields of 24 bits, `initial_cpb_removal_delay_length_minus1` inferred 23 (section E.2.2), which
/// a buffering-period message beside a set without HRD parameters holds where an application signals an HRD (section
/// D.2.2).
pub(crate) const INFERRED_DELAY_BITS: u64 = 48;
/// The most bits of a buffering-period message's delay fields: two conformance points of 32 buffers each, with two
/// fields of 32 bits (`cpb_cnt_minus1` and `initial_cpb_removal_delay_length_minus1` at most 31; sections E.1.2, E.2.2).
pub(crate) const MOST_DELAY_BITS: u64 = 4_096;
/// The conformance points of an HRD, of the NAL and of the VCL, whose HRD parameters a set's VUI may give (section
/// E.1.1).
pub(crate) const CONFORMANCE_POINTS: u64 = 2;
/// The halves of the counts of delay bits that a buffering-period message may hold, 0 to 2,048, half of
/// `MOST_DELAY_BITS` (sections D.1.2 and E.2.2).
pub(crate) const DELAY_HALVES: usize = 2_049;
/// Whether each half of a count of delay bits, of `DELAY_HALVES`, is that of a reading that some set allows, computed
/// once (sections D.1.2, E.1.2 and E.2.2).
pub(crate) static ANY_SET_DELAYS: LazyLock<[bool; DELAY_HALVES]> = LazyLock::new(any_set_delays);
