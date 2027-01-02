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

//! The stored and normalized forms of PCM (JSON guide sections 5.4, 7.5 and 8.2), and what a stream can claim of it
//! (`consistency-check.md` sections 4 and 8.2).

use cc_media_probe::details::CodecDetails;
use cc_media_probe::model::{AudioInformation, SampleFormat};
use serde_json::{Value, json};

use crate::ac3::{parsed, truncated};
use crate::fixtures::with;
use crate::given::{Verdict, gives_a, gives_stream};
use crate::header_evidence::with_newer_statuses;
use crate::mixed_headers::check;
use crate::stream_records::{codec_header, reads_stream};
use crate::vp::without;

fn details(fields: &Value) -> Value {
  codec_header("pcm", &json!({"state": "parsed"}), fields)["codec_details"].take()
}

fn reads(fields: &Value) -> bool {
  serde_json::from_value::<CodecDetails>(details(fields)).is_ok()
}

/// Whether the parser of this version gives the details, which the reader has to take.
fn gives(fields: &Value) -> bool {
  gives_a::<CodecDetails>(&details(fields))
}

#[test]
fn the_wave_format_tag_alone_is_an_unsigned_sixteen_bit_identifier() {
  for (spelling, tag) in [("0", 0), ("1", 1), ("65534", 65534), ("65535", u16::MAX)] {
    let written = details(&json!({"format_tag": spelling, "channels": 2}));
    let read = serde_json::from_value::<CodecDetails>(written.clone()).unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap(), written);
    let CodecDetails::Pcm(header) = read else { panic!() };
    assert_eq!(header.format_tag(), Some(tag));
  }
  for tag in [
    json!(1),
    json!("-1"),
    json!("01"),
    json!("+1"),
    json!("65536"),
    json!(" 1"),
  ] {
    assert!(!reads(&json!({"format_tag": tag})));
  }
  assert!(!reads(&json!({"format_tag": "1", "channels": "2"})));
}

#[test]
fn the_last_extensible_field_completes_an_exactly_sized_extension() {
  let cut = json!({"state": "partially_parsed_for_lack_of_bytes", "reason": {"kind": "truncated_input"}});
  let mut fields = json!({
    "format_tag": "65534", "channels": 2, "samples_per_second": 48000, "average_bytes_per_second": 288_000,
    "block_alignment": 6, "bits_per_sample": 24, "extra_size": 22, "samples": 20, "channel_mask": 3
  });
  assert!(gives_stream(&codec_header("pcm", &cut, &fields)));
  fields["subformat"] = json!("0100000000001000800000aa00389b71");
  assert!(!gives(&fields));
  assert!(!gives_stream(&codec_header("pcm", &cut, &fields)));
  let extra = "1400030000000100000000001000800000aa00389b71";
  assert!(gives(&with(fields.clone(), "extra_format_bytes", json!(extra))));
  fields["extra_size"] = json!(23);
  assert!(gives_stream(&codec_header("pcm", &cut, &fields)));
  assert!(!gives(&with(fields.clone(), "extra_format_bytes", json!(extra))));
  fields["extra_format_bytes"] = json!(format!("{extra}ff"));
  assert!(gives_stream(&codec_header("pcm", &json!({"state": "parsed"}), &fields)));
}

#[test]
fn future_layouts_still_check_known_widths() {
  let configuration = json!({"configuration_version":1, "data_format":"6970636d", "configuration_flags":16_777_215});
  let mut description = json!({
    "sound_version":3, "data_format":"6c70636d", "audio_sample_rate":{"width":"double", "bits":"40e7700000000000"}
  });
  assert!(reads(&configuration));
  assert!(reads(&description));
  assert!(!reads(&with(configuration, "configuration_flags", json!(16_777_216))));
  description["audio_sample_rate"] = json!({"width":"single", "bits":"473b8000"});
  assert!(!reads(&description));
}

fn sound() -> Value {
  json!({
    "data_format": "6c70636d", "sound_version": 2, "revision_level": 0, "vendor": 0,
    "always_3": 3, "always_16": 16, "always_minus_2": -2, "always_0": 0, "always_65536": 65536,
    "structure_size": 72, "audio_sample_rate": {"width": "double", "bits": "40e7700000000000"},
    "audio_channels": 2, "always_7f000000": 2_130_706_432, "constant_bits_per_channel": 24,
    "format_specific_flags": 14, "constant_bytes_per_audio_packet": 6, "constant_frames_per_audio_packet": 1
  })
}

#[test]
fn a_contradictory_size_is_the_last_field_of_a_malformed_description() {
  let parsed = json!({"state": "parsed"});
  let fields = sound();
  assert!(gives_stream(&codec_header("pcm", &parsed, &fields)));
  for name in [
    "always_3",
    "always_16",
    "always_minus_2",
    "always_0",
    "always_65536",
    "always_7f000000",
  ] {
    let mut missing = fields.clone();
    missing.as_object_mut().unwrap().remove(name);
    assert!(!gives(&missing));
  }
  let broken = with(fields, "structure_size", json!(71));
  assert!(!gives(&broken));
  let broken = short_description();
  let malformed = json!({"state": "malformed", "reason": {"kind": "damaged_structure"}});
  let cut = json!({"state": "partially_parsed_for_lack_of_bytes", "reason": {"kind": "truncated_input"}});
  let wave = json!({
    "format_tag": "65534", "channels": 2, "samples_per_second": 48000, "average_bytes_per_second": 192_000,
    "block_alignment": 4, "bits_per_sample": 16, "extra_size": 21
  });
  let cookie = json!({
    "frame_length": 4096, "compatible_version": 0, "bit_depth": 16, "first_tuning_parameter": 40,
    "second_tuning_parameter": 10, "third_tuning_parameter": 14, "number_of_channels": 2, "maximum_run": 255,
    "maximum_frame_bytes": 0, "average_bit_rate": 0, "sample_rate": 48000, "channel_layout_size": 23
  });
  for (kind, prefix, name, size) in [
    ("pcm", broken, "structure_size", 72),
    ("pcm", wave, "extra_size", 22),
    ("alac", cookie, "channel_layout_size", 24),
  ] {
    assert!(gives_stream(&codec_header(kind, &malformed, &prefix)));
    assert!(!gives_stream(&codec_header(kind, &parsed, &prefix)));
    assert!(!gives_stream(&codec_header(kind, &cut, &prefix)));
    assert!(gives_stream(&codec_header(
      kind,
      &cut,
      &with(prefix, name, json!(size))
    )));
  }
}

fn short_description() -> Value {
  json!({
    "data_format":"6c70636d", "sound_version":2, "revision_level":0, "vendor":0,
    "always_3":3, "always_16":16, "always_minus_2":-2, "always_0":0, "always_65536":65536,
    "structure_size":71
  })
}

fn beyond(binary: f64, numerator: &str, denominator: &str) -> Value {
  let mut fields = sound();
  fields["audio_sample_rate"]["bits"] = json!(format!("{:016x}", binary.to_bits()));
  fields["exact_values"] = json!([{
    "field": "sample_rate", "owner": {"kind": "stream", "index": 4, "chapter_path": []}, "stream": 4,
    "numerator": numerator, "denominator": denominator,
    "inputs": [{"name": "audio_sample_rate_bits", "value": binary.to_bits().to_string()}]
  }]);
  fields
}

#[test]
fn a_standalone_description_checks_the_whole_binary_fraction_and_its_one_input() {
  let fields = beyond(2.0_f64.powi(64), "18446744073709551616", "1");
  assert!(gives(&fields));
  for (name, value) in [
    ("numerator", json!("18446744073709551617")),
    ("numerator", json!("-18446744073709551616")),
    ("denominator", json!("3")),
    ("inputs", json!([])),
  ] {
    let mut broken = fields.clone();
    broken["exact_values"][0][name] = value;
    assert!(!gives(&broken));
  }
  let mut broken = fields.clone();
  let input = &fields["exact_values"][0]["inputs"][0];
  broken["exact_values"][0]["inputs"] = json!([input, input]);
  assert!(!gives(&broken));
  for (name, value) in [("value", "1"), ("name", "sample_rate")] {
    let mut wrong = fields.clone();
    wrong["exact_values"][0]["inputs"][0][name] = json!(value);
    assert!(!gives(&wrong));
  }
  let clock = &fields["exact_values"][0];
  // The reader refuses a quantity given twice, whatever its value.
  assert!(!reads(&with(fields.clone(), "exact_values", json!([clock, clock]))));
  assert!(!gives(&with(fields.clone(), "exact_values", json!([]))));
  assert!(!gives(&with(sound(), "exact_values", json!([clock]))));
  let mut small = beyond(2.0_f64.powi(-128), "1", "340282366920938463463374607431768211456");
  assert!(gives(&small));
  small["exact_values"][0]["denominator"] = json!("340282366920938463463374607431768211457");
  assert!(!gives(&small));
}

#[test]
fn companded_codes_have_no_linear_sample_properties() {
  for encoding in ["a_law", "mu_law"] {
    let format = json!({"encoding": encoding});
    assert!(serde_json::from_value::<SampleFormat>(format.clone()).is_ok());
    for (name, value) in [
      ("signed", json!(false)),
      ("signed", json!(true)),
      ("byte_order", json!("big_endian")),
    ] {
      assert!(serde_json::from_value::<SampleFormat>(with(format.clone(), name, value)).is_err());
    }
    let audio = json!({"sample_format": format, "sample_format_provenance": "declared", "bit_depth": 8, "bit_depth_provenance": "declared"});
    assert!(serde_json::from_value::<AudioInformation>(audio).is_err());
  }
  let future = json!({"encoding": "future", "signed": false, "byte_order": "little_endian"});
  assert!(serde_json::from_value::<SampleFormat>(future).is_ok());
}

#[test]
fn an_exact_audio_clock_belongs_to_the_stream_and_excludes_a_normalized_rate() {
  let cut = json!({ "state": "partially_parsed_for_lack_of_bytes", "reason": { "kind": "truncated_input" } });
  let fields = json!({
    "data_format": "6c70636d", "sound_version": 2, "revision_level": 0, "vendor": 0,
    "always_3": 3, "always_16": 16, "always_minus_2": -2, "always_0": 0, "always_65536": 65536,
    "structure_size": 72, "audio_sample_rate": {"width": "double", "bits": "4340000000000000"},
    "exact_values": [{
      "field": "sample_rate", "owner": {"kind": "stream", "index": 0, "chapter_path": []}, "stream": 0,
      "numerator": "9007199254740992", "denominator": "1",
      "inputs": [{"name": "audio_sample_rate_bits", "value": "4845873199050653696"}]
    }]
  });
  let mut value = codec_header("pcm", &cut, &fields);
  assert!(gives_stream(&value));
  value["index"] = json!(1);
  assert!(!reads_stream(&value));
  value["index"] = json!(0);
  value["audio"] = json!({"sample_rate": {"numerator": 48000, "denominator": 1}, "sample_rate_provenance": "declared"});
  assert!(!reads_stream(&value));
  let mut malformed = value.clone();
  malformed["header_status"] = crate::vp::malformed();
  assert!(gives_stream(&malformed));
  malformed["audio"]["sample_rate_provenance"] = json!("bitstream");
  assert!(!reads_stream(&malformed));
  value["codec_details"]["exact_values"] = json!([]);
  assert!(!gives_stream(&value));
  value["codec_details"]["audio_sample_rate"]["bits"] = json!("40e7700000000000");
  assert!(gives_stream(&value));
}

#[test]
fn an_unfamiliar_encoding_still_requires_the_quicktime_format_flags() {
  let through_flags = without(
    without(sound(), "constant_frames_per_audio_packet"),
    "constant_bytes_per_audio_packet",
  );
  let before_flags = without(through_flags.clone(), "format_specific_flags");
  for status in with_newer_statuses(truncated()) {
    for (fields, established) in [(&through_flags, true), (&before_flags, false)] {
      let mut stream = codec_header("pcm", &status, fields);
      for encoding in ["integer", "future_encoding"] {
        for (signed, order) in [(true, "big_endian"), (true, "little_endian"), (false, "big_endian")] {
          stream["audio"] = json!({
            "sample_format":{"encoding":encoding, "signed":signed, "byte_order":order},
            "sample_format_provenance":"bitstream"
          });
          check(&stream, established && signed && order == "big_endian");
          stream["audio"]["sample_format_provenance"] = json!("declared");
          check(&stream, true);
        }
      }
    }
  }
}

#[test]
fn the_format_and_exact_rate_have_one_header_status() {
  let mut fields = beyond(2.0_f64.powi(53), "9007199254740992", "1");
  fields["exact_values"][0]["owner"]["index"] = json!(0);
  fields["exact_values"][0]["stream"] = json!(0);
  for status in with_newer_statuses(parsed()) {
    let mut wave = wave_integer();
    wave["exact_values"] = fields["exact_values"].clone();
    check(&codec_header("pcm", &status, &wave), false);
    let mut stream = codec_header("pcm", &status, &fields);
    stream["audio"] = json!({
      "sample_format":{"encoding":"integer","signed":true,"byte_order":"big_endian"},
      "sample_format_provenance":"bitstream"
    });
    check(&stream, true);
    stream["audio"]["sample_rate"] = json!({"numerator":48000, "denominator":1});
    stream["audio"]["sample_rate_provenance"] = json!("declared");
    check(&stream, Verdict::Malformed);
    stream["audio"]["sample_format_provenance"] = json!("declared");
    let is_eligible = status == parsed();
    check(&stream, Verdict::given_unless(is_eligible));
    stream["audio"]["sample_rate_provenance"] = json!("bitstream");
    check(&stream, Verdict::Malformed);
  }
}

pub(super) fn wave_integer() -> Value {
  json!({
    "format_tag":"1", "channels":2, "samples_per_second":48_000, "average_bytes_per_second":192_000,
    "block_alignment":4, "bits_per_sample":16
  })
}

#[test]
fn a_bitstream_claim_must_agree_with_the_wave_format() {
  let fields = wave_integer();
  for status in with_newer_statuses(parsed()) {
    let mut audio = codec_header("pcm", &status, &fields);
    audio["audio"]["sample_format_provenance"] = json!("bitstream");
    for encoding in ["integer", "future_encoding"] {
      for (signed, order, accepted) in [
        (true, "little_endian", true),
        (true, "big_endian", false),
        (false, "little_endian", false),
        (true, "future_order", true),
        (false, "future_order", false),
      ] {
        audio["audio"]["sample_format"] = json!({"encoding":encoding, "signed":signed, "byte_order":order});
        check(&audio, accepted);
      }
    }
    audio["audio"]["sample_format"] = json!({"encoding":"a_law"});
    check(&audio, false);
    audio["audio"]["sample_format_provenance"] = json!("declared");
    check(&audio, true);
  }
}

#[test]
fn an_unfamiliar_byte_order_still_requires_the_iso_flags() {
  for (code, encoding) in [("6970636d", "integer"), ("6670636d", "floating_point")] {
    let fields = json!({"data_format":code, "configuration_version":0, "configuration_flags":0});
    for status in with_newer_statuses(truncated()) {
      for name in [encoding, "future_encoding"] {
        let mut stream = codec_header("pcm", &status, &fields);
        stream["audio"] = json!({"sample_format":{"encoding":name}, "sample_format_provenance":"bitstream"});
        if encoding == "integer" {
          stream["audio"]["sample_format"]["signed"] = json!(true);
        }
        check(&stream, true);
        for order in ["big_endian", "little_endian", "future_order"] {
          stream["audio"]["sample_format"]["byte_order"] = json!(order);
          check(&stream, false);
          for flags in [0, 1] {
            let mut established = stream.clone();
            established["codec_details"]["format_flags"] = json!(flags);
            check(
              &established,
              order == "future_order" || (order == "little_endian") == (flags == 1),
            );
          }
        }
        stream["audio"]["sample_format_provenance"] = json!("declared");
        check(&stream, true);
      }
    }
  }
}

#[test]
fn a_companded_wave_tag_cannot_establish_any_byte_order() {
  for tag in ["6", "7"] {
    let fields = json!({
      "format_tag":tag, "channels":2, "samples_per_second":8000, "average_bytes_per_second":16000,
      "block_alignment":2, "bits_per_sample":8, "extra_size":0
    });
    for status in with_newer_statuses(parsed()) {
      let mut stream = codec_header("pcm", &status, &fields);
      stream["audio"] = json!({"sample_format":{"encoding":"future_encoding"}, "sample_format_provenance":"bitstream"});
      check(&stream, true);
      for order in ["big_endian", "little_endian", "future_order"] {
        stream["audio"]["sample_format"]["byte_order"] = json!(order);
        check(&stream, false);
      }
    }
  }
}

#[test]
fn a_future_version_cannot_change_the_pcm_representation() {
  for fields in [
    with(wave_integer(), "sound_version", json!(3)),
    with(wave_integer(), "configuration_version", json!(1)),
    with(short_description(), "configuration_version", json!(1)),
    with(sound(), "configuration_version", json!(1)),
  ] {
    for status in with_newer_statuses(parsed()) {
      let mut stream = codec_header("pcm", &status, &fields);
      for encoding in ["integer", "future_encoding"] {
        stream["audio"] = json!({
          "sample_format":{"encoding":encoding, "signed":false, "byte_order":"big_endian"},
          "sample_format_provenance":"bitstream"
        });
        check(&stream, Verdict::Later);
      }
    }
    assert!(!gives(&fields));
  }
}

#[test]
fn only_one_pcm_layout_can_contribute_fields_even_without_a_normalized_claim() {
  for (version, member, value) in [
    ("sound_version", "configuration_flags", json!(0)),
    (
      "configuration_version",
      "audio_sample_rate",
      json!({"width":"double", "bits":"40e7700000000000"}),
    ),
    ("configuration_version", "format_tag", json!("1")),
    ("sound_version", "extra_size", json!(0)),
    ("sound_version", "configuration_version", json!(1)),
  ] {
    let mut fields = json!({"data_format":"6c70636d", version:3});
    assert!(reads(&fields));
    fields[member] = value;
    check(&codec_header("pcm", &parsed(), &fields), Verdict::Later);
    assert!(!gives(&fields));
  }
}
