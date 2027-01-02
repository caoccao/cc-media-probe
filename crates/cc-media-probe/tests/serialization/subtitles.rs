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

//! 3GPP timed text, WebVTT, VobSub, PGS and DVB subtitle details, JSON guide and `consistency-check.md` section 8.14.

use cc_media_probe::details::{ThreeGppTimedTextFont, VobSubSetting, WebVttRegion};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::ac3::{parsed, round_trip, truncated, unsupported};
use crate::fixtures::{stream, with};
use crate::given::Verdict::{self, Later};
use crate::given::{gives_stream, verdict_of};
use crate::stream_records::reads_stream;
use crate::vp::{malformed, without};

/// A subtitle stream of `codec` whose header has `status` and whose details have `members`.
fn header(codec: &str, status: &Value, members: &Value) -> Value {
  let mut details = json!({ "kind": codec, "conflicts": [], "observed_lower_bounds": [], "exact_values": [] });
  for (name, value) in members.as_object().unwrap() {
    details[name] = value.clone();
  }
  let mut stream = with(stream(0, "subtitle"), "header_status", status.clone());
  stream["codec"]["codec"] = json!(codec);
  with(stream, "codec_details", details)
}

/// Whether the reader takes these details beside that header state.
fn reads(codec: &str, status: &Value, members: &Value) -> bool {
  reads_stream(&header(codec, status, members))
}

/// Whether a probe of this version gives them, which the reader has to take.
fn gives(codec: &str, status: &Value, members: &Value) -> bool {
  gives_stream(&header(codec, status, members))
}

fn is<Record: DeserializeOwned>(value: &Value) -> bool {
  serde_json::from_value::<Record>(value.clone()).is_ok()
}

fn description() -> Value {
  json!({
    "display_flags": 262_144, "horizontal_justification": 1, "vertical_justification": -1,
    "background_color": "00000080", "text_box_top": 0, "text_box_left": 0, "text_box_bottom": 50, "text_box_right": 100,
    "start_character": 0, "end_character": 0, "font_identifier": "1", "face_style_flags": 4, "font_size": 18,
    "text_color": "ffffffff", "fonts": [{"identifier": "1", "name": "Serif"}, {"identifier": "2", "undecoded_name": "c3"}]
  })
}

#[test]
fn a_timed_text_description_reads_in_the_order_of_its_fields() {
  let codec = "three_gpp_timed_text";
  round_trip(&header(codec, &parsed(), &description()));
  // A fault after the fonts keeps them, and a cut, which leaves the boxes out, does not.
  round_trip(&header(codec, &malformed(), &description()));
  assert!(!gives(codec, &truncated(), &description()));
  let without_fonts = with(description(), "fonts", json!([]));
  for status in [parsed(), truncated(), malformed()] {
    round_trip(&header(codec, &status, &without_fonts));
  }
  let prefix = json!({"display_flags": 0, "horizontal_justification": 0, "fonts": []});
  round_trip(&header(codec, &truncated(), &prefix));
  assert!(!gives(codec, &parsed(), &prefix));
  assert!(!gives(codec, &unsupported(), &description()));
  // The fonts come after every field, and each field after those before it.
  assert!(!gives(codec, &truncated(), &without(description(), "text_color")));
  assert!(!gives(
    codec,
    &truncated(),
    &without(without_fonts.clone(), "font_size")
  ));
  assert!(!reads(codec, &parsed(), &without(description(), "fonts")));
  for (field, wrong) in [("background_color", json!("000000")), ("font_identifier", json!(1))] {
    assert!(!reads(codec, &parsed(), &with(description(), field, wrong)), "{field}");
  }
}

#[test]
fn a_font_has_an_identifier_and_one_form_of_its_name() {
  for font in [
    json!({"identifier": "65535"}),
    json!({"identifier": "0", "name": "Sans-serif, Serif"}),
    json!({"identifier": "0", "undecoded_name": "ff"}),
    // The most that 255 bytes hold: of UTF-8, and of UTF-16 after its byte-order mark, 126 code units.
    json!({"identifier": "0", "name": "a".repeat(255)}),
    json!({"identifier": "0", "name": "\u{4e00}".repeat(126)}),
    json!({"identifier": "0", "name": "\u{1f600}".repeat(63)}),
    json!({"identifier": "0", "undecoded_name": "feffd800"}),
    json!({"identifier": "0", "undecoded_name": "fffe41"}),
  ] {
    assert!(is::<ThreeGppTimedTextFont>(&font), "{font}");
  }
  // The parser reads a font whole, with its identifier, which alone the reader does not ask for.
  for font in [json!({}), json!({"name": "Serif"})] {
    assert!(is::<ThreeGppTimedTextFont>(&font), "{font}");
    let fonts = with(description(), "fonts", json!([font]));
    assert!(!gives("three_gpp_timed_text", &parsed(), &fonts));
  }
  for font in [
    json!({"identifier": "65536"}),
    json!({"identifier": "1", "name": ""}),
    json!({"identifier": "1", "undecoded_name": ""}),
    json!({"identifier": "1", "undecoded_name": "ff".repeat(256)}),
    json!({"identifier": "1", "name": "a".repeat(256)}),
    json!({"identifier": "1", "name": "\u{4e00}".repeat(127)}),
    json!({"identifier": "1", "name": "\u{1f600}".repeat(64)}),
    // Bytes that decode, in UTF-8, in UTF-16 after its mark, and to no text at all.
    json!({"identifier": "1", "undecoded_name": "5365726966"}),
    json!({"identifier": "1", "undecoded_name": "feff0041"}),
    json!({"identifier": "1", "undecoded_name": "fffe"}),
    json!({"identifier": "1", "name": "Serif", "undecoded_name": "ff"}),
  ] {
    assert!(!is::<ThreeGppTimedTextFont>(&font), "{font}");
    assert!(!reads(
      "three_gpp_timed_text",
      &parsed(),
      &with(description(), "fonts", json!([font]))
    ));
  }
}

fn region() -> Value {
  json!({
    "identifier": "bill", "width": "40%", "lines": 3, "region_anchor": "0%,100%", "viewport_anchor": "10%,90.5%",
    "scroll_up": true
  })
}

#[test]
fn a_webvtt_header_can_hold_any_of_its_blocks() {
  let whole = json!({"signature_text": "Kind: captions", "style_blocks": ["a {}\nb {}"], "regions": [region(), {}]});
  let empty = json!({"style_blocks": [], "regions": []});
  for members in [&whole, &empty, &without(whole.clone(), "signature_text")] {
    for status in [parsed(), malformed()] {
      round_trip(&header("webvtt", &status, members));
    }
    // A text that is cut gives no part of it, and details without a part stand beside every state.
    for status in [truncated(), unsupported()] {
      let expected = if *members == empty { Verdict::Given } else { Later };
      assert_eq!(
        verdict_of(&header("webvtt", &status, members)),
        expected,
        "{status} {members}"
      );
    }
  }
  assert!(!reads("webvtt", &parsed(), &without(whole.clone(), "regions")));
  for text in ["", " a", "a ", "a\nb", "a\rb"] {
    assert!(
      !reads("webvtt", &parsed(), &with(whole.clone(), "signature_text", json!(text))),
      "{text:?}"
    );
  }
  for style in ["", "a\n\nb", "a\r\nb", "a --> b", "\na"] {
    assert!(
      !reads(
        "webvtt",
        &parsed(),
        &with(whole.clone(), "style_blocks", json!([style]))
      ),
      "{style:?}"
    );
  }
}

#[test]
fn a_region_holds_the_values_that_its_settings_can_have() {
  assert!(is::<WebVttRegion>(&region()) && is::<WebVttRegion>(&json!({})));
  for (setting, wrong) in [
    ("identifier", json!("")),
    ("identifier", json!("a b")),
    ("identifier", json!("a-->b")),
    ("width", json!("101%")),
    ("width", json!("40")),
    ("lines", json!(-1)),
    ("region_anchor", json!("0%")),
    ("viewport_anchor", json!("0%,100.01%")),
    ("scroll_up", json!(false)),
  ] {
    let wrong = with(region(), setting, wrong);
    assert!(!is::<WebVttRegion>(&wrong), "{wrong}");
    let members = json!({"style_blocks": [], "regions": [wrong]});
    assert!(!reads("webvtt", &parsed(), &members));
  }
}

#[test]
fn a_vobsub_index_with_a_line_was_read_whole() {
  let palette: Vec<String> = (0..16).map(|color| format!("{color:06x}")).collect();
  let whole = json!({
    "frame_width": 720, "frame_height": 480, "palette": palette,
    "settings": [{"name": "forced subs", "value": "OFF"}, {"name": "langidx"}]
  });
  let settings = json!({"palette": [], "settings": [{"name": "alpha", "value": "100%"}]});
  for members in [&whole, &settings] {
    round_trip(&header("vobsub", &parsed(), members));
    for status in [truncated(), malformed(), unsupported()] {
      assert_eq!(
        verdict_of(&header("vobsub", &status, members)),
        Later,
        "{status} {members}"
      );
    }
  }
  // A text without a line that has a name is no index, and one that is cut gives none; a later version can have read a
  // header of another form.
  let empty = with(settings.clone(), "settings", json!([]));
  for status in [malformed(), parsed(), truncated()] {
    round_trip(&header("vobsub", &status, &empty));
  }
  // The first line that states a size, or a palette, gives the field, and a later one stays text, as does one that
  // states none.
  let line = |name: &str, value: &str| json!({ "name": name, "value": value });
  let colors = vec!["7e7e7E"; 16].join(", ");
  for (name, value, stays) in [
    ("size", "720x480", false),
    ("size", "0x0", false),
    ("size", "720 x 480", true),
    ("Size", "720x480", true),
    ("palette", &colors, false),
    ("palette", "000000", true),
    ("alpha", &colors, true),
  ] {
    let alone = with(settings.clone(), "settings", json!([line(name, value)]));
    assert_eq!(gives("vobsub", &parsed(), &alone), stays, "{name} {value}");
    let later = with(whole.clone(), "settings", json!([line(name, value)]));
    assert!(gives("vobsub", &parsed(), &later), "{name} {value}");
  }
  assert!(!gives("vobsub", &parsed(), &without(whole.clone(), "frame_height")));
  for wrong in [
    without(whole.clone(), "palette"),
    with(whole.clone(), "palette", json!(["000000"])),
    with(whole.clone(), "palette", json!(vec!["0000"; 16])),
    with(whole.clone(), "palette", json!(vec![0; 16])),
  ] {
    assert!(!reads("vobsub", &parsed(), &wrong), "{wrong}");
  }
  let nameless = json!({"value": "1"});
  assert!(is::<VobSubSetting>(&nameless));
  assert!(!gives(
    "vobsub",
    &parsed(),
    &with(whole.clone(), "settings", json!([nameless]))
  ));
  for setting in [
    json!({"name": ""}),
    json!({"name": "#alpha"}),
    json!({"name": "a:b"}),
    json!({"name": " a"}),
    json!({"name": "a", "value": ""}),
    json!({"name": "a", "value": "1\n2"}),
  ] {
    assert!(!is::<VobSubSetting>(&setting), "{setting}");
    assert!(!reads(
      "vobsub",
      &parsed(),
      &with(whole.clone(), "settings", json!([setting]))
    ));
  }
}

#[test]
fn a_pgs_composition_reads_in_the_order_of_its_fields() {
  let whole = json!({
    "video_width": 1920, "video_height": 1080, "frame_rate_code": 16, "composition_number": 430,
    "composition_state": 128, "palette_update_flag": 0, "palette_identifier": "0", "composition_object_count": 1
  });
  round_trip(&header("pgs", &parsed(), &whole));
  round_trip(&header("pgs", &malformed(), &whole));
  // Nothing after the last field is missing, and nothing before it can be malformed.
  assert!(!gives("pgs", &truncated(), &whole));
  let prefix = json!({"video_width": 1920});
  round_trip(&header("pgs", &truncated(), &prefix));
  assert!(!gives("pgs", &parsed(), &prefix));
  assert!(!gives("pgs", &malformed(), &prefix));
  round_trip(&header("pgs", &malformed(), &json!({})));
  assert!(!gives("pgs", &truncated(), &without(whole.clone(), "frame_rate_code")));
  assert!(!reads("pgs", &parsed(), &with(whole, "palette_identifier", json!(0))));
}

#[test]
fn a_dvb_page_stands_after_a_whole_display_definition_or_none() {
  let codec = "dvb_subtitle";
  let page = json!({
    "composition_page_identifier": "1", "page_time_out": 30, "page_version_number": 1, "page_state": 2
  });
  let display = json!({
    "display_definition_version_number": 2, "display_window_flag": false, "display_width": 1919, "display_height": 1079
  });
  let joined = |first: &Value, second: &Value| {
    let mut members = first.clone();
    let more = second.as_object().unwrap().clone();
    members.as_object_mut().unwrap().extend(more);
    members
  };
  let window = json!({
    "display_window_horizontal_position_minimum": 600, "display_window_horizontal_position_maximum": 1319,
    "display_window_vertical_position_minimum": 504, "display_window_vertical_position_maximum": 1079
  });
  let windowed = with(joined(&display, &window), "display_window_flag", json!(true));
  for members in [page.clone(), joined(&display, &page), joined(&windowed, &page)] {
    round_trip(&header(codec, &parsed(), &members));
    // Nothing follows the page's fields that could be malformed or missing.
    for status in [truncated(), malformed()] {
      assert!(!gives(codec, &status, &members), "{members}");
    }
    let cut = without(without(members, "page_state"), "page_version_number");
    round_trip(&header(codec, &truncated(), &cut));
    assert!(!gives(codec, &malformed(), &cut));
  }
  // A fault stands after a whole display, or at a window that the segment is too short for, and never within either.
  let window_alone = json!({"display_definition_version_number": 2, "display_window_flag": true});
  for (members, faulty) in [
    (&display, true),
    (&windowed, true),
    (&window_alone, true),
    (&json!({}), true),
    (&with(window_alone.clone(), "display_window_flag", json!(false)), false),
    (&without(display.clone(), "display_height"), false),
    (&with(display.clone(), "display_window_flag", json!(true)), false),
  ] {
    assert_eq!(gives(codec, &malformed(), members), faulty, "{members}");
  }
  // A walk that ended before the page keeps the display, whole or cut.
  for members in [&display, &windowed, &without(display.clone(), "display_height")] {
    round_trip(&header(codec, &truncated(), members));
    assert!(!gives(codec, &parsed(), members));
  }
  for wrong in [
    joined(&without(display.clone(), "display_height"), &page),
    joined(&without(windowed, "display_window_vertical_position_maximum"), &page),
    joined(&joined(&display, &window), &page),
    without(joined(&display, &page), "display_window_flag"),
    without(page.clone(), "page_state"),
    without(page.clone(), "page_time_out"),
  ] {
    assert!(!gives(codec, &parsed(), &wrong), "{wrong}");
    assert!(!gives(codec, &truncated(), &wrong), "{wrong}");
  }
  for wrong in [
    with(page.clone(), "page_state", json!(4)),
    with(page.clone(), "page_version_number", json!(16)),
    with(joined(&display, &page), "display_definition_version_number", json!(16)),
  ] {
    assert!(!reads(codec, &parsed(), &wrong), "{wrong}");
    assert!(!reads(codec, &truncated(), &wrong), "{wrong}");
  }
}
