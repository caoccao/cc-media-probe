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

//! The toy format's builders (`docs/design/toy-format.md`): the toy fixtures against what `ToyFile` writes from
//! their fields, the computed lengths, offsets and references with their overrides, and the codec's units.

use cc_media_probe_testkit::builder::BuildError;
use cc_media_probe_testkit::builder::toy::{
  ToyElement, ToyFile, ToyFraming, ToyRepresentation, toy_parameters_body, toy_setup_body, toy_unit,
};
use cc_media_probe_testkit::fixture::Fixture;

/// A setup of 320 by 240 with one parameter, and its parameters unit of the parameter 7, in one-byte lengths.
fn header_units() -> (Vec<u8>, Vec<u8>) {
  let one = ToyRepresentation::OneByteLengths;
  let setup = toy_unit(one, 1, &toy_setup_body(320, 240, 1, 0)).unwrap();
  let parameters = toy_unit(one, 2, &toy_parameters_body(&[7])).unwrap();
  (setup, parameters)
}

#[test]
fn the_toy_fixtures_assemble_to_what_the_toy_builder_writes_from_their_fields() {
  let (setup, parameters) = header_units();
  let in_one_packet = ToyFile::new()
    .element(ToyElement::toy_stream(1, ToyFraming::Packet))
    .element(ToyElement::packet(1, &[setup.clone(), parameters.clone()].concat()))
    .build()
    .unwrap();
  assert_eq!(
    Fixture::load("toy/setup-and-parameters").unwrap().body.bytes,
    in_one_packet
  );
  let in_two_packets = ToyFile::new()
    .element(ToyElement::toy_stream(1, ToyFraming::Stream))
    .element(ToyElement::packet(1, &setup))
    .element(ToyElement::packet(1, &parameters))
    .build()
    .unwrap();
  assert_eq!(
    Fixture::load("toy/header-across-packets").unwrap().body.bytes,
    in_two_packets
  );
}

#[test]
fn computes_each_length_into_nested_lists_and_writes_stray_bytes_as_they_are() {
  let file = ToyFile::new()
    .element(ToyElement::list(vec![
      ToyElement::list(vec![ToyElement::companion("extra")]),
      ToyElement::stray(&[0xaa, 0xbb]),
    ]))
    .build()
    .unwrap();
  let expected = [
    &b"CCToy\0\x01\0\0\0\0\x0c"[..],
    b"LIST\0\0\0\x17",
    b"LIST\0\0\0\x0d",
    b"CMPN\0\0\0\x05extra",
    &[0xaa, 0xbb],
  ]
  .concat();
  assert_eq!(file, expected);
}

#[test]
fn writes_lists_nested_to_any_depth_with_a_loop() {
  let build = |element: ToyElement| ToyFile::new().element(element).build().unwrap();
  let deep = || ToyElement::title("Deep");
  let by_hand = ToyElement::list(vec![ToyElement::list(vec![ToyElement::list(vec![deep()])])]);
  assert_eq!(build(ToyElement::nested_lists(3, deep())), build(by_hand));
  assert_eq!(build(ToyElement::nested_lists(0, deep())), build(deep()));
  let marked = build(ToyElement::nested_lists(2, deep()).with_length(99));
  assert_eq!(&marked[12..28], b"LIST\0\0\0\x63LIST\0\0\0\x0c");
  let depth = 1_000_000;
  let file = build(ToyElement::nested_lists(depth, deep()));
  assert_eq!(file.len(), 12 + depth * 8 + 12);
  assert_eq!(
    &file[12..20],
    &[&b"LIST"[..], &u32::try_from(depth * 8 + 4).unwrap().to_be_bytes()].concat()
  );
  let innermost = 12 + (depth - 1) * 8;
  assert_eq!(&file[innermost..], b"LIST\0\0\0\x0cTITL\0\0\0\x04Deep");
}

#[test]
fn refuses_lists_nested_deeper_than_a_length_holds_before_writing_them() {
  let build = |element: ToyElement| ToyFile::new().element(element).build();
  let headers_beyond_a_length = 1 << 29;
  let too_wide = Err(BuildError::TooWide {
    value: 1 << 32,
    bits: 32,
  });
  let outermost_computed = ToyElement::nested_lists(headers_beyond_a_length + 1, ToyElement::stray(&[]));
  assert_eq!(build(outermost_computed), too_wide);
  let outermost_stated = ToyElement::nested_lists(headers_beyond_a_length + 2, ToyElement::stray(&[]));
  assert_eq!(build(outermost_stated.with_length(0)), too_wide);
  // The innermost element counts too: 2^29 lists around an empty title hold 2^32 bytes, one beyond a length.
  let with_a_title = ToyElement::nested_lists(headers_beyond_a_length, ToyElement::title(""));
  assert_eq!(build(with_a_title), too_wide);
  let stated_with_a_title = ToyElement::nested_lists(headers_beyond_a_length + 1, ToyElement::title(""));
  assert_eq!(build(stated_with_a_title.with_length(0)), too_wide);
  let deep_list = ToyElement::nested_lists(3, ToyElement::list(vec![ToyElement::title_reference("unwritten")]));
  let around_lists = ToyElement::nested_lists(headers_beyond_a_length - 5, deep_list);
  assert_eq!(build(around_lists), too_wide);
  let too_wide_for_any_length = Err(BuildError::TooWide {
    value: u64::MAX,
    bits: 32,
  });
  let deepest = ToyElement::nested_lists(usize::MAX, ToyElement::title("Deep"));
  assert_eq!(build(deepest), too_wide_for_any_length);
}

#[test]
fn resolves_a_reference_from_its_label_and_writes_each_override() {
  let file = ToyFile::new()
    .with_padding(2)
    .with_flags(0x80)
    .with_signature(*b"CCToY\0")
    .element(ToyElement::title("A").labeled("first"))
    .element(ToyElement::title_reference("first"))
    .element(ToyElement::title_reference_at(3))
    .element(ToyElement::new(*b"JUNK", b"xyz").with_length(0))
    .element(ToyElement::stream(
      2,
      ToyFraming::Stream,
      ToyRepresentation::TwoByteLengths,
      *b"XCOD",
    ))
    .build()
    .unwrap();
  let expected = [
    &b"CCToY\0\x01\x80\0\0\0\x0e\0\0"[..],
    b"TITL\0\0\0\x01A",
    b"TREF\0\0\0\x08",
    &14_u64.to_be_bytes(),
    b"TREF\0\0\0\x08",
    &3_u64.to_be_bytes(),
    b"JUNK\0\0\0\0xyz",
    b"STRM\0\0\0\x07\x02\x01\x01XCOD",
  ]
  .concat();
  assert_eq!(file, expected);
}

#[test]
fn refuses_a_reference_without_its_label_and_a_label_given_twice() {
  let unknown = ToyFile::new().element(ToyElement::title_reference("missing")).build();
  assert_eq!(unknown, Err(BuildError::UnknownLabel("missing".to_owned())));
  assert_eq!(unknown.unwrap_err().to_string(), "no element has the label \"missing\"");
  let twice = ToyFile::new()
    .element(ToyElement::title("A").labeled("same"))
    .element(ToyElement::list(vec![ToyElement::title("B").labeled("same")]))
    .build();
  assert_eq!(twice, Err(BuildError::DuplicateLabel("same".to_owned())));
  assert_eq!(twice.unwrap_err().to_string(), "two elements have the label \"same\"");
  let beyond = ToyFile::new().with_padding(u32::MAX).build();
  assert_eq!(
    beyond,
    Err(BuildError::TooWide {
      value: 4_294_967_307,
      bits: 32
    })
  );
  assert_eq!(ToyFile::default(), ToyFile::new());
}

#[test]
fn writes_each_unit_in_its_representation_or_refuses_a_body_too_long_for_its_field() {
  let two = ToyRepresentation::TwoByteLengths;
  let parameters = toy_parameters_body(&[1; 200]);
  let unit = toy_unit(two, 2, &parameters).unwrap();
  assert_eq!(&unit[..3], [2, 1, 144]);
  assert_eq!(unit.len(), 403);
  assert_eq!(
    toy_unit(ToyRepresentation::OneByteLengths, 2, &parameters),
    Err(BuildError::TooWide { value: 400, bits: 8 })
  );
  assert_eq!(
    toy_unit(two, 0, &vec![0; 65_536]),
    Err(BuildError::TooWide {
      value: 65_536,
      bits: 16
    })
  );
  let (setup, parameters) = header_units();
  assert_eq!(setup, [1, 6, 0x01, 0x40, 0x00, 0xf0, 1, 0]);
  assert_eq!(parameters, [2, 2, 0, 7]);
}
