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

//! One copy of `Info` or `Tracks` while the walk can still meet another (RFC 9559 sections 5.1.2 and 5.1.4; RFC 8794
//! section 11.1.17, by which a copy replaces another whole and never field by field).
//!
//! **What a copy keeps waits in the working memory,** where all that the walk holds is, until a report takes the copy
//! that was chosen (plan section 7.5, "Changing owner"). The review of plan revision 307 measured two titles of 1 MB
//! nearly 1 MB above the probe's usage, since a copy that was given up returned its charge as if it had never been.
//!
//! **All of it is charged,** the record around a malformed text beside its bytes: the review of plan revision 308
//! measured 2,049 malformed names, which a second copy replaced, 156,272 bytes above the usage.
//!
//! **It reserves its room in the retained data as it is read,** so that the limit refuses a field where the walk reads
//! it, and handing the copy over cannot fail. Of two copies one alone reaches the report, so the later one has the room
//! that the other reserved, and only what it needs beyond that is charged.

use super::constants::{
  CODEC_IDENTIFIER, CODEC_NAME, MUXING_APPLICATION, NEXT_FILENAME, PREVIOUS_FILENAME, STORAGE_LIMITS, TITLE,
  TRACK_NUMBER, WRITING_APPLICATION,
};
use super::ebml::before_null;
use super::numbers::Number;
use super::schema::constants::PREVIOUS_SEGMENT;
use crate::Limit;
use crate::completeness::{Reason, ReasonKind};
use crate::details::{LinkedSegment, MatroskaDetails, MatroskaTrackDetails, StoredValue};
use crate::input::{
  Budget, MATROSKA_TRACK_CHARGE, RAW_CODEC_IDENTIFIER_CHARGE, Room, STREAM_CHARGE, UNDECODED_TEXT_CHARGE,
};
use crate::model::{FloatingPointValue, Identifier, TextEncoding, UndecodedText};
use crate::utilities::widen;

/// Unread fields of an accepted declaration. `ContentEncodings` also leaves
/// protection unresolved (RFC 9559 section 5.1.4.1.31).
#[derive(PartialEq, Eq)]
pub(super) enum Deferred {
  None,
  Fields,
  ContentEncodings,
}

/// The limits that refused a field, each once, in the order in which they did. A report names each cause (API section
/// 5.3), so that the first hides no other (the review of plan revision 308).
#[derive(Default)]
pub(super) struct Refusals {
  limits: [Option<Limit>; STORAGE_LIMITS],
}

impl Refusals {
  pub(super) fn add(&mut self, limit: Limit) {
    let is_known = self.limits.iter().flatten().any(|known| *known == limit);
    if let Some(free) = self.limits.iter_mut().find(|known| known.is_none() && !is_known) {
      *free = Some(limit);
    }
  }

  pub(super) fn reasons(self) -> impl Iterator<Item = Reason> {
    self.limits.into_iter().flatten().map(Reason::exhausted)
  }
}

/// What a stream says that its track's details say too, held apart so that neither is copied at the end.
#[derive(Default)]
pub(super) struct Twin {
  pub(super) number: Option<Identifier>,
  pub(super) unique: Option<Identifier>,
  pub(super) codec: Option<String>,
}

pub(super) struct Track {
  pub(super) details: MatroskaTrackDetails,
  pub(super) twin: Twin,
  pub(super) deferred: Deferred,
  pub(super) refused: Refusals,
  pub(super) private: bool,
  pub(super) closed: bool,
  /// Whether it lacks an identity, stores an invalid identity or flag, or has the number of another
  /// track. Its stream is found all the same, so this is damage of the stream alone (the review of
  /// plan revision 308).
  pub(super) damaged: bool,
  pub(super) number: Option<Number>,
  pub(super) interruption: Option<Reason>,
  pub(super) missing_codec: Option<Limit>,
  pub(super) position: u64,
}

#[derive(Default)]
pub(super) struct CopyStatus {
  pub(super) chosen: bool,
  pub(super) whole: bool,
  pub(super) complete: bool,
  pub(super) declarations: u64,
}

#[derive(Default)]
pub(super) struct InvalidTiming {
  pub(super) scale: bool,
  pub(super) duration: bool,
}

/// A link to another segment as its copy holds it.
struct Link {
  fields: LinkedSegment,
  /// Whether the file names a segment by it, whatever the storage kept of that: an identifier with a bit set, or a
  /// filename (RFC 9559 sections 5.1.2.3 to 5.1.2.6).
  names_a_segment: bool,
}

#[derive(Default)]
pub(super) struct Group {
  pub(super) copy: CopyStatus,
  /// Damage of this copy: a part of it was not read, which can hold more than what was found.
  pub(super) damaged: bool,
  pub(super) refused: Refusals,
  pub(super) unsupported: bool,
  pub(super) entries: Vec<Track>,

  pub(super) scale: Option<StoredValue<u64>>,
  pub(super) invalid: InvalidTiming,
  pub(super) duration: Option<FloatingPointValue>,
  pub(super) date: Option<i64>,
  pub(super) unique: Option<Identifier>,
  previous: Option<Link>,
  next: Option<Link>,
  pub(super) families: Vec<Identifier>,
  title: Option<String>,
  undecoded_title: Option<Box<UndecodedText>>,
  muxing: Option<String>,
  undecoded_muxing: Option<Box<UndecodedText>>,
  writing: Option<String>,
  undecoded_writing: Option<Box<UndecodedText>>,

  /// The retained data that the report would charge for this copy.
  pub(super) charged: u64,
  /// The part of it that the copy which this one can replace reserved.
  pub(super) shared: u64,
  /// The working memory of its texts and version notes.
  pub(super) held: u64,
}

impl Group {
  /// A copy that can take the place of `chosen`.
  pub(super) fn beside(chosen: &Group) -> Group {
    Group {
      shared: chosen.charged,
      ..Group::default()
    }
  }

  pub(super) fn charge(&mut self, budget: &mut Budget, amount: u64) -> Result<(), Limit> {
    let total = self.charged.saturating_add(amount);
    budget.try_charge_retained(total.saturating_sub(self.charged.max(self.shared)))?;
    self.charged = total;
    Ok(())
  }

  /// `COUNT` equal texts of `length` bytes, which `fill` writes, held until the report takes them, with `entry`
  /// reserved beside them. All of it fits, or none is kept.
  pub(super) fn hold<const COUNT: usize>(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    (length, entry): (usize, u64),
    fill: impl Fn(&mut String),
  ) -> Result<[String; COUNT], Limit> {
    let mut held = 0_u64;
    let mut texts = std::array::from_fn(|_| String::new());
    let filled = texts.iter_mut().try_for_each(|text: &mut String| {
      *text = budget.giving_way(Some(&mut *room), |budget| budget.try_allocate(length))?;
      held = held.saturating_add(widen(text.capacity()));
      fill(text);
      Ok(())
    });
    if let Err(limit) = filled.and_then(|()| self.charge(budget, entry.saturating_add(held))) {
      budget.release_memory(held);
      return Err(limit);
    }
    self.held = self.held.saturating_add(held);
    Ok(texts)
  }

  /// `COUNT` copies of a short `text`, held as `hold` says.
  pub(super) fn copies<const COUNT: usize>(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    text: &str,
    entry: u64,
  ) -> Result<[String; COUNT], Limit> {
    self.hold(budget, room, (text.len(), entry), |copy| copy.push_str(text))
  }

  pub(super) fn begin_track(&mut self, budget: &mut Budget, room: &mut dyn Room, position: u64) -> Result<(), Limit> {
    let stream_index = self.entries.len();
    budget.require(Some(room), |budget| budget.try_reserve_one(&mut self.entries))?;
    self.charge(budget, STREAM_CHARGE.saturating_add(MATROSKA_TRACK_CHARGE))?;
    let details = MatroskaTrackDetails {
      stream_index,
      track_number: None,
      track_unique_identifier: None,
      track_type: None,
      codec_identifier: None,
      codec_identifier_data: None,
      codec_name: None,
      undecoded_codec_name: None,
      flag_enabled: None,
      flag_default: None,
      flag_forced: None,
      flag_hearing_impaired: None,
      flag_visual_impaired: None,
      flag_text_descriptions: None,
      flag_original: None,
      flag_commentary: None,
      flag_lacing: None,
      version_notes: Vec::new(),
    };
    self.entries.push(Track {
      details,
      twin: Twin::default(),
      deferred: Deferred::None,
      refused: Refusals::default(),
      private: false,
      closed: false,
      damaged: false,
      number: None,
      interruption: None,
      missing_codec: None,
      position,
    });
    Ok(())
  }

  /// Leaves the last entry. One that lacks an identity by the schema is damaged, and one whose identity a limit refused
  /// is not (the review of plan revision 307).
  pub(super) fn end_track(&mut self, whole: bool, lacks_an_identity: bool) {
    if !whole {
      self.cut_track(&Reason::of_kind(ReasonKind::DamagedStructure));
    }
    if let Some(track) = self.entries.last_mut() {
      track.closed = true;
      track.damaged |= lacks_an_identity;
    }
  }

  /// Takes that the walk reads no more of the last entry, if it is inside one, for `reason`. The first one stands: what
  /// ends the walk behind damage takes nothing more of the entry (the review of plan revision 310).
  pub(super) fn cut_track(&mut self, reason: &Reason) {
    if let Some(track) = self.entries.last_mut().filter(|track| !track.closed) {
      track.interruption.get_or_insert_with(|| reason.clone());
    }
  }

  /// Takes that the last entry stores an identity or flag with a value that it cannot have.
  pub(super) fn spoil_track(&mut self) {
    if let Some(track) = self.entries.last_mut() {
      track.damaged = true;
    }
  }

  /// Moves the fields of the chosen `Info` into `details`, and gives how many links name a segment by nothing that was
  /// kept. An identifier without a bit set stays in the details and names none, so it stands for no filename that the
  /// storage refused (the review of plan revision 313).
  pub(super) fn fill(&mut self, budget: &mut Budget, details: &mut MatroskaDetails) -> u64 {
    let mut omitted = 0_u64;
    let mut kept = |link: Option<Link>| {
      let Link {
        fields,
        names_a_segment,
      } = link?;
      if names_a_segment && !fields.names_a_segment() {
        omitted = omitted.saturating_add(1);
      }
      fields.is_stated().then_some(fields)
    };
    details.timestamp_scale = self.scale.take();
    details.stored_duration = self.duration.take();
    details.date_utc = self.date;
    details.segment_unique_identifier = self.unique.take();
    details.previous_segment = kept(self.previous.take());
    details.next_segment = kept(self.next.take());
    details.title = self.title.take();
    details.undecoded_title = self.undecoded_title.take();
    details.muxing_application = self.muxing.take();
    details.undecoded_muxing_application = self.undecoded_muxing.take();
    details.writing_application = self.writing.take();
    details.undecoded_writing_application = self.undecoded_writing.take();
    self.hand_over(budget);
    omitted
  }

  /// Gives the working memory of the texts and version notes back, which the report holds from now on.
  pub(super) fn hand_over(&mut self, budget: &mut Budget) {
    budget.release_memory(std::mem::take(&mut self.held));
  }

  /// Gives the copy up beside `chosen`, whose room stays reserved.
  pub(super) fn discard(&mut self, budget: &mut Budget, chosen: Option<&Group>) {
    let kept = chosen.map_or(0, |chosen| chosen.charged);
    budget.free(std::mem::take(&mut self.entries));
    budget.free(std::mem::take(&mut self.families));
    budget.release_retained(self.charged.saturating_sub(kept));
    self.hand_over(budget);
    *self = Self::default();
  }

  /// Takes that the link to which the element `identifier` belongs names a segment, ahead of any try to keep what
  /// names it.
  pub(super) fn name_a_segment(&mut self, identifier: u32) {
    self.link(identifier).names_a_segment = true;
  }

  /// Keeps the `stored` identifier of the link of the element `identifier`.
  pub(super) fn link_to(&mut self, identifier: u32, stored: Identifier) {
    self.link(identifier).fields.unique_identifier = Some(stored);
  }

  fn link(&mut self, identifier: u32) -> &mut Link {
    let link = if matches!(identifier, PREVIOUS_SEGMENT | PREVIOUS_FILENAME) {
      &mut self.previous
    } else {
      &mut self.next
    };
    link.get_or_insert(Link {
      fields: LinkedSegment {
        unique_identifier: None,
        filename: None,
        undecoded_filename: None,
      },
      names_a_segment: false,
    })
  }

  /// Keeps the number of the last entry that the element `identifier` stores: one spelling for the details and, of a
  /// number that the element can have, one for the normalized stream.
  pub(super) fn number(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    identifier: u32,
    number: u64,
  ) -> Result<(), Limit> {
    let text = number.to_string();
    let (kept, twin) = if number > 0 {
      let [kept, twin] = self.copies(budget, room, &text, 0)?;
      (kept, Some(Identifier::new(twin)))
    } else {
      let [kept] = self.copies(budget, room, &text, 0)?;
      (kept, None)
    };
    if let Some(track) = self.entries.last_mut() {
      let (field, own) = if identifier == TRACK_NUMBER {
        (&mut track.details.track_number, &mut track.twin.number)
      } else {
        (&mut track.details.track_unique_identifier, &mut track.twin.unique)
      };
      (*field, *own) = (Some(Identifier::new(kept)), twin);
    }
    Ok(())
  }

  /// Pay for both spellings of `CodecID` before constructing either. A damaged byte can expand
  /// to a three-byte replacement, so the input length alone cannot bound the decoded string. The bytes of a damaged one
  /// are kept beside it, and paid for with it, so that its text never stands without them (the review of plan revision
  /// 312).
  pub(super) fn codec(&mut self, budget: &mut Budget, room: &mut dyn Room, bytes: &[u8]) -> Result<(), Limit> {
    let bytes = before_null(bytes);
    let characters = crate::registry::matroska_characters(bytes);
    let length = characters.clone().map(char::len_utf8).fold(0, usize::saturating_add);
    let is_damaged = characters
      .clone()
      .any(|character| character == char::REPLACEMENT_CHARACTER);
    let data = is_damaged.then(|| budget.giving_way(Some(&mut *room), |budget| budget.try_allocate(bytes.len())));
    let data: Option<Vec<u8>> = data.transpose()?;
    let own = data.as_ref().map_or(0, |data| widen(data.capacity()));
    let entry = RAW_CODEC_IDENTIFIER_CHARGE.saturating_add(own);
    let texts = self.hold(budget, room, (length, entry), |text| text.extend(characters.clone()));
    let [text, twin] = match texts {
      Ok(texts) => texts,
      Err(limit) => {
        budget.release_memory(own);
        return Err(limit);
      }
    };
    self.held = self.held.saturating_add(own);
    if let Some(track) = self.entries.last_mut() {
      track.details.codec_identifier = Some(text);
      track.details.codec_identifier_data = data.map(|mut data| {
        data.extend_from_slice(bytes);
        data
      });
      track.twin.codec = Some(twin);
    }
    Ok(())
  }

  pub(super) fn refused_value(&mut self, identifier: u32, limit: Limit) {
    // Recurring masters compete for selection. Only a selected copy can lose a field.
    if let Some(track) = self.entries.last_mut() {
      track.refused.add(limit.clone());
      if identifier == CODEC_IDENTIFIER {
        track.missing_codec = Some(limit);
      }
    } else {
      self.refused.add(limit);
    }
  }

  /// Keeps the first `length` bytes of `payload`, a buffer of the working memory, as the UTF-8 text of a field or,
  /// where they are none, as they are. The buffer itself is kept where it holds no more, so that a long text is never
  /// there twice.
  pub(super) fn text(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    identifier: u32,
    (payload, length): (Vec<u8>, usize),
  ) -> Result<(), Limit> {
    let bytes = if payload.capacity() == length {
      payload
    } else {
      let start = budget.giving_way(Some(room), |budget| budget.try_allocate::<Vec<u8>>(length));
      let start = start.map(|mut start| {
        start.extend_from_slice(payload.get(..length).unwrap_or_default());
        start
      });
      budget.free(payload);
      start?
    };
    let is_text = std::str::from_utf8(&bytes).is_ok();
    let entry = if is_text { 0 } else { UNDECODED_TEXT_CHARGE };
    let held = entry.saturating_add(widen(bytes.capacity()));
    // The bytes are charged already, and the record around them is not.
    let charged = budget
      .giving_way(Some(room), |budget| budget.try_charge_memory(entry))
      .and_then(|()| self.charge(budget, held).inspect_err(|_| budget.release_memory(entry)));
    if let Err(limit) = charged {
      budget.free(bytes);
      return Err(limit);
    }
    self.held = self.held.saturating_add(held);
    let kept = match String::from_utf8(bytes) {
      Ok(text) => (Some(text), None),
      Err(error) => {
        let raw = UndecodedText::new(TextEncoding::Utf8, error.into_bytes());
        (None, Some(Box::new(raw)))
      }
    };
    match identifier {
      TITLE => (self.title, self.undecoded_title) = kept,
      MUXING_APPLICATION => (self.muxing, self.undecoded_muxing) = kept,
      WRITING_APPLICATION => (self.writing, self.undecoded_writing) = kept,
      PREVIOUS_FILENAME | NEXT_FILENAME => {
        let fields = &mut self.link(identifier).fields;
        (fields.filename, fields.undecoded_filename) = kept;
      }
      CODEC_NAME => {
        if let Some(track) = self.entries.last_mut() {
          (track.details.codec_name, track.details.undecoded_codec_name) = kept;
        }
      }
      _ => {}
    }
    Ok(())
  }
}
