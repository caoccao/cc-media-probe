/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! ITU-T H.264, sections 7.4.1.2.1, 7.4.1.2.3 and D.2.2: what the walk of a stream's own data read of the first
//! picture's activation, in its access unit: the buffering-period message that the first SEI NAL unit starts with,
//! where the sets that the walk read before it stand, or the recovery-point message that it starts with instead, the
//! first slice header's `pic_parameter_set_id`, and whether the picture is an IDR picture, whose access unit alone lets
//! the message activate a set (`api.md` section 11.5; the reviews of revisions 224 and 227 of plan Phase 4, task 8). An
//! access unit delimiter, and in a byte stream a coded slice passed over, starts another access unit, whose message is
//! that of the first picture only where no other unit of either kind comes before its slice. A byte stream whose first
//! start code follows other bytes than zero bytes began within a unit, and its first access unit may lack its first
//! units, so that the rules of the message's presence are not judged there (section D.2.2; the review of revision 226),
//! nor where its first unit is one that section 7.4.1.2.3 places after another of its access unit, until, after the
//! first VCL NAL unit of the primary coded picture, the first unit that starts an access unit after a primary coded
//! picture (the reviews of revisions 231 and 232). A buffering-period message counts once its identifier is read, cut
//! until its payload is read whole, another message once its `payloadSize` is, and each of the slice header's fields
//! once a bit of 1 follows it, whatever bytes come after them, the byte that completes them among them (the reviews of
//! revisions 231 to 233).

use super::identifiers::Identifiers;
use super::message::{BufferingPeriod, Message};
use super::storage::Sets;

/// What the walk read of the first picture's activation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Activation {
  /// The first message of the access unit's first SEI NAL unit, as far as the walk read it, after which it reads no
  /// other unit: a buffering-period message once its `seq_parameter_set_id` is read, with the bits of its payload after
  /// it, which hold its delay fields (section D.1.2), or a recovery-point message, whose access unit calls for a
  /// buffering-period message beside HRD parameters (section D.2.2).
  pub(super) message: Option<Message>,
  /// The sequence parameter sets kept before the message, which the message's link resolves among.
  pub(crate) sequences_before: u8,
  /// The identifiers of the sequence parameter sets read before the message and not kept.
  pub(crate) omitted_before: Identifiers,
  /// The first slice header's `pic_parameter_set_id`, once read: the walk read the first picture's activation.
  pub(crate) picture: Option<u32>,
  /// Whether the first picture is an IDR picture, so that its access unit's buffering-period message activates the set
  /// that it names: a message of another access unit refers to the set already active (section 7.4.1.2.1, NOTE 3).
  pub(crate) refresh: bool,
  /// The first slice header's `slice_type`, which holds once the identifier does.
  pub(crate) slice_type: Option<u32>,
  /// The first slice header's `first_mb_in_slice`, which holds once the identifier does.
  pub(crate) first_macroblock: Option<u32>,
  /// Whether the walk may have begun within the access unit, after its first units: a byte stream whose first start
  /// code follows other bytes than zero bytes, or whose first unit is one that section 7.4.1.2.3 places after another
  /// of its access unit, until an access unit delimiter or a coded slice passed over starts another access unit, or,
  /// after the first VCL NAL unit of the primary coded picture, a parameter set, an SEI NAL unit or a unit of types 14
  /// to 18 does.
  pub(crate) partial: bool,
  /// Whether the walk's first units are those that section 7.4.1.2.3 places after the first VCL NAL unit of the
  /// primary coded picture of the access unit that the walk began within, after which the first unit that starts an
  /// access unit after a primary coded picture starts another (the reviews of revisions 231 and 232 of plan Phase 4,
  /// task 8).
  pub(super) past_picture: bool,
}

impl Activation {
  /// Notes `message`, the first message of the access unit's first SEI NAL unit, read whole, or as far as the bytes
  /// read hold it, which a later note of more of it replaces: a buffering-period message, after the sets of `sets`
  /// read before it, or a recovery-point message.
  pub(super) fn note(&mut self, message: Message, sets: &Sets) {
    self.message = Some(message);
    if let Message::BufferingPeriod(_) = message {
      self.sequences_before = sets.sequence_count;
      self.omitted_before = sets.omitted_sequence_identifiers;
    }
  }

  /// Whether the walk read the first message of the access unit's first SEI NAL unit, after which it reads no other
  /// unit.
  pub(super) fn supplemental_read(&self) -> bool {
    self.message.is_some()
  }

  /// The buffering-period message that the first SEI NAL unit starts with, where it does.
  pub(super) fn buffering_period(&self) -> Option<BufferingPeriod> {
    match self.message {
      Some(Message::BufferingPeriod(period)) => Some(period),
      _ => None,
    }
  }
}
