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

//! The values of an element's data (RFC 8794, sections 6.1, 7 and 13).

use crate::containers::matroska::ebml::value::{Value, ValueFault, read_value};
use crate::containers::matroska::schema::{Definition, Derivation, Standing, find};
use crate::model::FloatingPointWidth;

/// The row of the element with that ID.
fn row(identifier: u32) -> &'static Definition {
  find(identifier).unwrap().definition
}

/// The value that `data` give the element with that ID.
fn value(identifier: u32, data: &[u8]) -> Result<Value<'_>, ValueFault> {
  read_value(row(identifier), Standing::Present, data)
}

#[test]
fn reads_integers_of_at_most_eight_bytes() {
  // TrackNumber, which cannot be 0, CodecDelay, and DiscardPadding, which has a sign.
  assert_eq!(value(0xD7, &[1, 0]), Ok(Value::Unsigned(256)));
  assert_eq!(value(0xD7, &[0]), Err(ValueFault::Range));
  assert_eq!(value(0xD7, &[]), Err(ValueFault::Range));
  assert_eq!(value(0x56AA, &[0xFF; 8]), Ok(Value::Unsigned(u64::MAX)));
  assert_eq!(value(0x56AA, &[0; 9]), Err(ValueFault::Length));
  for (data, expected) in [
    (&[][..], 0),
    (&[0x7F], 127),
    (&[0x80], -128),
    (&[0xFF], -1),
    (&[0xFF, 0x7F], -129),
    (&[0x00, 0x80], 128),
    (&[0x80, 0, 0, 0, 0, 0, 0, 0], i64::MIN),
  ] {
    assert_eq!(value(0x75A2, data), Ok(Value::Signed(expected)), "{data:x?}");
  }
  assert_eq!(value(0x75A2, &[0; 9]), Err(ValueFault::Length));
}

/// Each fault names the rule of the element that it is of, for the warning, which names the element itself (the
/// review of plan revision 313).
#[test]
fn names_the_rule_that_a_value_breaks() {
  let printable = "the text must hold printable ASCII alone";
  let length = "the data must have the length that the specification gives the element";
  let range = "the value must be one that the specification allows the element";
  let integer = "an integer must have at most 8 bytes";
  for (identifier, name, data, expected) in [
    (0xD7, "TrackNumber", &[0][..], "the value must not be 0"),
    (0xD7, "TrackNumber", &[0; 9], integer),
    (0x75A2, "DiscardPadding", &[0; 9], integer),
    (0x4461, "DateUTC", &[0; 4], "a date must have 0 or 8 bytes"),
    (
      0x4489,
      "Duration",
      &[0; 3],
      "a floating-point number must have 0, 4 or 8 bytes",
    ),
    (0x4489, "Duration", &[0; 4], "the value must be a finite number above 0"),
    (0x73A4, "SegmentUUID", &[0; 16], "at least one bit must be set"),
    (0x73A4, "SegmentUUID", &[1; 15], length),
    (0x53AB, "SeekID", &[1; 5], length),
    (0x4282, "DocType", &[], "the value must not be empty"),
    (0x4282, "DocType", b"\x07", printable),
    (0x86, "CodecID", b"\x7F", printable),
    (0x7BA9, "Title", b"\xFF", "the stored text is not valid UTF-8"),
    // From 1 to 8, and 1 alone.
    (0x42F3, "EBMLMaxSizeLength", &[9], range),
    (0x42F7, "EBMLReadVersion", &[2], range),
  ] {
    let definition = row(identifier);
    let fault = value(identifier, data).unwrap_err();
    let rule = fault.broken_rule(definition, Standing::Present);
    assert_eq!((definition.name, rule), (name, expected), "{data:x?}");
  }
  // Version 2 had a `StereoMode` of 0 to 3 alone.
  let fault = read_value(row(0x53B8), Standing::Legacy, &[4]).unwrap_err();
  assert_eq!(fault.broken_rule(row(0x53B8), Standing::Legacy), range);
}

#[test]
fn reads_a_date_of_eight_bytes_or_none() {
  assert_eq!(value(0x4461, &[]), Ok(Value::Signed(0)));
  assert_eq!(value(0x4461, &[0xFF; 8]), Ok(Value::Signed(-1)));
  assert_eq!(value(0x4461, &[0; 4]), Err(ValueFault::Length));
}

#[test]
fn reads_a_floating_point_number_of_either_width() {
  let float = |identifier: u32, data: &[u8]| match value(identifier, data) {
    Ok(Value::Float(value)) => Ok((value.to_f64(), value.width().clone())),
    Ok(other) => panic!("{other:?}"),
    Err(fault) => Err(fault),
  };
  // SamplingFrequency, whose default is 8,000 Hz, and ProjectionPoseYaw, from -180 to 180.
  let single = 44_100_f32.to_be_bytes();
  assert_eq!(float(0xB5, &single), Ok((44_100.0, FloatingPointWidth::Single)));
  assert_eq!(
    float(0xB5, &48_000_f64.to_be_bytes()),
    Ok((48_000.0, FloatingPointWidth::Double))
  );
  assert_eq!(float(0xB5, &[]), Ok((8_000.0, FloatingPointWidth::Double)));
  assert_eq!(float(0xB5, &0_f32.to_be_bytes()), Err(ValueFault::Range));
  assert_eq!(float(0xB5, &f32::NAN.to_be_bytes()), Err(ValueFault::Range));
  assert_eq!(float(0xB5, &[0; 3]), Err(ValueFault::Length));
  for (angle, expected) in [(-180.0, true), (180.0, true), (180.5, false), (f64::NAN, false)] {
    assert_eq!(float(0x7673, &f64::to_be_bytes(angle)).is_ok(), expected, "{angle}");
  }
  // Duration has no default, so without data it is 0, which its row does not allow.
  assert_eq!(float(0x4489, &[]), Err(ValueFault::Range));
}

/// An element whose default follows from others (RFC 9559, tables 8, 9 and 19) has that one where it is stored without
/// data, as the review of plan revision 291 asked, which read a fault of its range, and what reads its parent gives it.
#[test]
fn leaves_a_default_that_others_give_to_the_reader_of_the_parent() {
  for (identifier, derivation) in [
    (0x78B5, Derivation::SamplingFrequency),
    (0x54B0, Derivation::VisibleWidth),
    (0x54BA, Derivation::VisibleHeight),
    (0x9B, Derivation::NextBlock),
  ] {
    assert_eq!(
      value(identifier, &[]),
      Ok(Value::Derived(derivation)),
      "{identifier:#x}"
    );
  }
  assert_eq!(value(0x54B0, &[0]), Err(ValueFault::Range));
  assert_eq!(value(0x54B0, &[2]), Ok(Value::Unsigned(2)));
}

/// The values of a list that nothing extends, as the maintainer chose at the review of plan revision 290, which read
/// `FlagInterlaced` and `FieldOrder` of 3, against RFC 9559's tables 3 and 4. A list that a registry or ITU-T H.273
/// extends allows any value, which what reads the element does not know.
#[test]
fn reads_the_values_of_a_closed_list_alone() {
  for (identifier, allowed, refused) in [
    // FlagInterlaced, FieldOrder, OldStereoMode, Emphasis, ChapterSkipType and ChapProcessTime.
    (0x9A, &[0, 1, 2][..], &[3, 255][..]),
    (0x9D, &[0, 1, 2, 6, 9, 14], &[3, 5, 7, 13, 15]),
    (0x53B9, &[0, 1, 2, 3], &[4]),
    (0x52F1, &[0, 5, 10, 16], &[6, 9, 17]),
    (0x4588, &[0, 7], &[8]),
    (0x6922, &[0, 1, 2], &[3]),
    // TrackType, StereoMode, DisplayUnit, ContentCompAlgo and TransferCharacteristics.
    (0x83, &[1, 33, 34, 255], &[0]),
    (0x53B8, &[0, 14, 15], &[]),
    (0x54B2, &[0, 4, 5], &[]),
    (0x4254, &[0, 3, 4], &[]),
    (0x55BA, &[0, 18, 19], &[]),
  ] {
    for number in allowed {
      assert_eq!(
        value(identifier, &[*number]),
        Ok(Value::Unsigned(u64::from(*number))),
        "{identifier:#x}"
      );
    }
    for number in refused {
      assert_eq!(
        value(identifier, &[*number]),
        Err(ValueFault::Range),
        "{identifier:#x} {number}"
      );
    }
  }
}

/// Version 2 stored `StereoMode` with the values of `OldStereoMode`, 0 to 3, "the only values that can be found" there
/// (RFC 9559, section 18.10), as the review of plan revision 293 asked, which read a 14 in such a document. Where the
/// version is not known, a later one can have written the value.
#[test]
fn reads_the_values_that_the_version_of_the_document_had() {
  for (standing, number, expected) in [
    (Standing::Legacy, 0, true),
    (Standing::Legacy, 3, true),
    (Standing::Legacy, 4, false),
    (Standing::Legacy, 14, false),
    (Standing::Present, 14, true),
    (Standing::Newer, 14, true),
    (Standing::Unsettled, 14, true),
  ] {
    let expected = expected.then_some(Value::Unsigned(u64::from(number)));
    let data = [number];
    let found = read_value(row(0x53B8), standing, &data);
    assert_eq!(found, expected.ok_or(ValueFault::Range), "{standing:?} {number}");
  }
  // Without data it is mono in either, and a row without such a version has its own values in every one.
  assert_eq!(read_value(row(0x53B8), Standing::Legacy, &[]), Ok(Value::Unsigned(0)));
  assert_eq!(read_value(row(0x9A), Standing::Legacy, &[3]), Err(ValueFault::Range));
}

/// Table 11, and what each kind of text can hold.
#[test]
fn ends_a_text_at_its_first_null_octet() {
  for (data, text) in [
    (&b"ebml"[..], "ebml"),
    (b"eb\0l", "eb"),
    (b"eb\0\0", "eb"),
    (b"eb", "eb"),
    (b"\0", ""),
    // What follows the null octet is ignored, whatever it is.
    (b"eb\0\xff", "eb"),
  ] {
    assert_eq!(value(0x86, data), Ok(Value::Text(text)), "{data:x?}");
    assert_eq!(value(0x7BA9, data), Ok(Value::Text(text)), "{data:x?}");
  }
  let accented = "caf\u{e9}";
  assert_eq!(value(0x7BA9, accented.as_bytes()), Ok(Value::Text(accented)));
  assert_eq!(value(0x86, accented.as_bytes()), Err(ValueFault::Characters));
  assert_eq!(value(0x86, b"A\tB"), Err(ValueFault::Characters));
  assert_eq!(value(0x7BA9, b"\xff"), Err(ValueFault::Characters));
  // Language has a default, a Title none, and a DocType cannot be empty.
  assert_eq!(value(0x0022_B59C, b""), Ok(Value::Text("eng")));
  assert_eq!(value(0x7BA9, b""), Ok(Value::Text("")));
  assert_eq!(value(0x4282, b""), Err(ValueFault::Length));
}

#[test]
fn reads_bytes_of_the_length_that_the_row_asks_for() {
  assert_eq!(value(0x73A4, &[7; 16]), Ok(Value::Binary(&[7; 16])));
  assert_eq!(value(0x73A4, &[7; 15]), Err(ValueFault::Length));
  assert_eq!(value(0x73A4, &[]), Err(ValueFault::Length));
  // The UUID of a `Segment` has a bit set (RFC 9559, section 5.1.2.1), so an element that names one by it has too:
  // SegmentUUID, PrevUUID, NextUUID and ChapterSegmentUUID.
  let least = [&[0; 15][..], &[1]].concat();
  for identifier in [0x73A4, 0x003C_B923, 0x003E_B923, 0x6E67] {
    assert_eq!(value(identifier, &[0; 16]), Err(ValueFault::Range), "{identifier:#x}");
    assert_eq!(value(identifier, &least), Ok(Value::Binary(&least)), "{identifier:#x}");
  }
  assert_eq!(value(0x4444, &[0; 16]), Ok(Value::Binary(&[0; 16])));
  assert_eq!(value(0x63A2, &[]), Ok(Value::Binary(&[])));
  assert_eq!(value(0x45A3, b"TITLE"), Ok(Value::Text("TITLE")));
  // TrackOffset has a signed default.
  assert_eq!(value(0x537F, &[]), Ok(Value::Signed(0)));
}
