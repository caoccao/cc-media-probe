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
//! Scenario 10: read format-specific and codec-specific details.
//!
//! Each format and codec adds its own variant of `FormatDetails` and `CodecDetails` in the release that reads it,
//! and a caller matches the variants it knows. What every kind shares is read without matching on a variant: its
//! stable name, and the three lists that each kind keeps beside its own fields. A kind that a newer version wrote
//! keeps its name, and keeps its members as written but unread, its lists among them: its three lists are always
//! empty, which says nothing about what it recorded. The H.264 part, which plan Phase 4 adds, reads the set that
//! supplied the normalized profile and level, and what the first picture's activation named.

use cc_media_probe::details::{
  CodecDetails, Conflict, ExactValue, FormatDetails, H264Details, ObservedBound, ObservedValue,
};
use cc_media_probe::{Error, probe_file};

fn main() -> Result<(), Error> {
  let report = probe_file("movie.mkv")?;
  // The container's own facts.
  if let Some(details) = report.format_details() {
    println!("format details: {}", details.as_str());
    if let FormatDetails::Matroska(segment) | FormatDetails::WebM(segment) = details {
      println!("  document type: {}", segment.document_type());
      if let Some(writer) = segment.writing_application() {
        println!("  writing application: {writer}");
      }
      for stream in report.streams() {
        if let Some(track) = segment.track(stream.index()) {
          let flag = match track.flag_default() {
            Some(flag) if flag.is_stored() => format!("{} (stored)", flag.value()),
            Some(flag) => format!("{} (default)", flag.value()),
            None => "unknown".to_owned(),
          };
          println!(
            "#{}: track {:?}, codec {:?}, FlagDefault {flag}",
            stream.index(),
            track.track_number(),
            track.codec_identifier()
          );
        }
      }
    }
    if matches!(details, FormatDetails::Unrecognized(_)) {
      println!("  a kind of a newer version, whose lists this version does not read");
    } else {
      print_lists(
        details.conflicts(),
        details.observed_lower_bounds(),
        details.exact_values(),
      );
    }
  }
  // The coded values of each stream's codec.
  for stream in report.streams() {
    if let Some(details) = stream.codec_details() {
      println!("#{}: codec details {}", stream.index(), details.as_str());
      if matches!(details, CodecDetails::Unrecognized(_)) {
        println!("  a kind of a newer version, whose lists this version does not read");
      } else {
        print_lists(
          details.conflicts(),
          details.observed_lower_bounds(),
          details.exact_values(),
        );
      }
      if let CodecDetails::H264(h264) = details {
        print_h264(stream.index(), h264);
      }
    }
  }
  Ok(())
}

/// The coded values of the H.264 set that supplied the normalized profile and level, which are in `stream.codec()`,
/// and the identifiers that the first picture's activation named.
fn print_h264(index: usize, h264: &H264Details) {
  // The primary set was read up to its identifier, which follows `profile_idc` and `level_idc`, so a cut falls after
  // them. A set cut short keeps the fields read before the cut.
  if let Some(set) = h264.primary_sequence_parameter_set() {
    match set.picture_width_in_macroblocks_minus_one() {
      Some(width) => println!("#{index}: primary set, pic_width_in_mbs_minus1 {width}"),
      None => println!("#{index}: primary set, cut before pic_width_in_mbs_minus1"),
    }
  }
  // Any set read can be cut before its profile or its level; such a set is never primary.
  for set in h264.sequence_parameter_sets() {
    match (set.profile_indication(), set.level_indication()) {
      (Some(profile), Some(level)) => println!("#{index}: profile_idc {profile}, level_idc {level}"),
      (Some(profile), None) => println!("#{index}: profile_idc {profile}, cut before level_idc"),
      _ => println!("#{index}: cut before profile_idc"),
    }
  }
  // A link that resolved to nothing, or that the probe could not follow, shows in what the activation named. An
  // activation may hold the buffering-period message's link alone, where the probe read no slice header as far as its
  // picture parameter set, whether no slice came or one was cut.
  if let Some(activation) = h264.activation() {
    match activation.picture_parameter_set_identifier() {
      Some(picture) => println!("#{index}: the first slice names picture parameter set {picture}"),
      None => println!("#{index}: no slice header read names a picture parameter set"),
    }
    if let Some(sequence) = activation.buffering_period_sequence_parameter_set_identifier() {
      println!("#{index}: the buffering-period message names sequence parameter set {sequence}");
    }
  }
}

/// The three lists that every kind of details keeps, the same for formats and codecs.
fn print_lists(conflicts: &[Conflict], bounds: &[ObservedBound], exact_values: &[ExactValue]) {
  // Two sources that disagree keep their raw values.
  for conflict in conflicts {
    let values: Vec<String> = conflict
      .values()
      .iter()
      .map(|value| format!("{} says {}", value.source(), value.value()))
      .collect();
    println!("  {} disagrees: {}", conflict.field(), values.join("; "));
  }
  // A count or a time observed while its total was not established: a partial count is never a total.
  for bound in bounds {
    match bound.value() {
      ObservedValue::Count(count) => println!("  {} is at least {count}", bound.field()),
      ObservedValue::Time(time) => println!("  {} is at least {time}", bound.field()),
      // A value of a kind that a newer version wrote: its name is known, its value is not read.
      other => println!("  {} has a lower bound of the kind {}", bound.field(), other.as_str()),
    }
  }
  // A value beyond the exact range of the serialized form, kept as decimal text.
  for value in exact_values {
    match value.denominator() {
      Some(denominator) => println!("  {} is exactly {}/{denominator}", value.field(), value.numerator()),
      None => println!("  {} is exactly {}", value.field(), value.numerator()),
    }
  }
}
