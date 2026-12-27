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

//! The deliveries of plan section 7.4, "Tests": a header split at every byte across two and three deliveries, one
//! byte at a time, the same total stated twice, a later unit read with the continuation of an earlier one whose bytes
//! were dropped, a header that arrives after units without one, and the same codec through each representation.

use cc_media_probe_testkit::builder::toy::{ToyRepresentation, toy_parameters_body, toy_setup_body, toy_unit};

use super::super::Framing;
use super::support::{CONTINUATION, Toy, fields, offer_packet, offer_stream, parameters, parsed, payload, setup, toy};
use crate::Limits;
use crate::codecs::Assembled;
use crate::input::{Budget, NoOptionalMemory};
use crate::toy::{Input, Representation};

/// A header of a setup with one parameter and that parameter, 7.
fn header() -> Vec<u8> {
  [setup(1), parameters(&[7])].concat()
}

/// The assembler of `framing` after `deliver` offered it the header, under the default limits.
fn assembled(framing: Framing, deliver: impl Fn(&mut Toy, &mut Budget)) -> Toy {
  let mut assembler = toy(framing);
  let mut budget = Budget::new(&Limits::new());
  deliver(&mut assembler, &mut budget);
  assembler
}

#[test]
fn parses_a_header_split_at_every_byte_across_two_and_three_deliveries() {
  let header = header();
  for first in 0..=header.len() {
    for second in first..=header.len() {
      for framing in [Framing::Packet, Framing::Stream] {
        let assembler = assembled(framing, |assembler, budget| {
          let cuts = [first, second];
          match framing {
            Framing::Packet => _ = offer_packet(assembler, budget, &header, &cuts),
            Framing::Stream => _ = offer_stream(assembler, budget, &header, &cuts),
          }
        });
        assert_eq!(assembler.ending(), Some(&parsed(1, 7)), "{framing:?} {first} {second}");
      }
    }
  }
}

#[test]
fn calls_the_parser_only_where_the_bytes_reach_its_stated_total() {
  // Delivered a byte at a time, the setup's kind byte is examined once, then with its length, then whole: 1 + 2 + 8
  // bytes, rather than a call for each of its eight bytes (plan section 7.4, "When the assembler calls again").
  let one_byte_cuts: Vec<usize> = (1..8).collect();
  let mut budget = Budget::new(&Limits::new());
  let mut assembler = toy(Framing::Packet);
  assert!(!offer_packet(&mut assembler, &mut budget, &setup(0), &one_byte_cuts));
  assert_eq!(assembler.ending(), Some(&parsed(0, 0)));
  assert_eq!(budget.usage().work_units(), 11);
  let header = header();
  let one_byte_cuts: Vec<usize> = (1..header.len()).collect();
  for framing in [Framing::Packet, Framing::Stream] {
    let assembler = assembled(framing, |assembler, budget| match framing {
      Framing::Packet => _ = offer_packet(assembler, budget, &header, &one_byte_cuts),
      Framing::Stream => _ = offer_stream(assembler, budget, &header, &one_byte_cuts),
    });
    assert_eq!(assembler.ending(), Some(&parsed(1, 7)), "{framing:?}");
  }
}

#[test]
fn calls_again_where_the_parser_states_the_same_total_twice() {
  // Two payload units of five bytes each in stream mode: the parser states a total of 5 for each, of the bytes kept
  // once the first is dropped, which is legitimate (plan section 7.4, "Outcome").
  let mut budget = Budget::new(&Limits::new());
  let mut assembler = toy(Framing::Stream);
  for unit in [payload(3), payload(3), setup(0)] {
    let cuts: Vec<usize> = (1..unit.len()).collect();
    offer_stream(&mut assembler, &mut budget, &unit, &cuts);
  }
  assert_eq!(assembler.ending(), Some(&parsed(0, 0)));
}

#[test]
fn reads_a_later_unit_with_the_continuation_of_a_setup_whose_bytes_were_dropped() {
  // Every unit fits the limit alone, and no two together, so the parameters are read with the setup's continuation
  // alone, its bytes dropped once the parser finished them.
  let largest = 12_u64;
  let mut budget = Budget::new(&Limits::new().with_header_bytes_per_stream(largest + CONTINUATION));
  let mut assembler = toy(Framing::Stream);
  for unit in [setup(2), payload(10)] {
    assert!(offer_stream(&mut assembler, &mut budget, &unit, &[]));
  }
  assert!(!offer_stream(&mut assembler, &mut budget, &parameters(&[7, 8]), &[]));
  assert_eq!(assembler.ending(), Some(&parsed(2, 15)));
  assert_eq!(budget.working_memory(), 0);
}

#[test]
fn finds_a_header_that_arrives_after_units_without_one() {
  let mut budget = Budget::new(&Limits::new());
  let mut packets = toy(Framing::Packet);
  for _ in 0..3 {
    assert!(!offer_packet(&mut packets, &mut budget, &payload(20), &[]));
    assert!(packets.ending().is_none());
  }
  assert!(!offer_packet(&mut packets, &mut budget, &setup(0), &[]));
  assert_eq!(packets.ending(), Some(&parsed(0, 0)));
  // A stream whose search ended gives no room for a further piece.
  assert!(packets.piece(&mut budget, &mut NoOptionalMemory, 4).is_none());
  let mut stream = toy(Framing::Stream);
  let bytes = [payload(20), payload(1), setup(0)].concat();
  offer_stream(&mut stream, &mut budget, &bytes, &[5, 23]);
  assert_eq!(stream.ending(), Some(&parsed(0, 0)));
}

#[test]
fn goes_on_with_a_header_whose_packet_ends_at_a_unit_boundary() {
  // A packet of the setup alone, or of the setup and a payload unit, is finished, and the parameters come in a later
  // packet, as the maintainer's approval of plan revision 116 asked.
  for first in [setup(1), [setup(1), payload(4)].concat()] {
    let mut budget = Budget::new(&Limits::new());
    let mut assembler = toy(Framing::Packet);
    assert!(!offer_packet(&mut assembler, &mut budget, &first, &[]));
    assert_eq!(assembler.ending(), None);
    assert_eq!(assembler.established().setup, Some(fields(1)));
    assert!(!offer_packet(&mut assembler, &mut budget, &[], &[]));
    assert_eq!(assembler.ending(), None);
    assert!(!offer_packet(&mut assembler, &mut budget, &parameters(&[7]), &[]));
    assert_eq!(assembler.ending(), Some(&parsed(1, 7)));
  }
}

#[test]
fn parses_the_same_header_through_each_representation() {
  for (representation, written) in [
    (Representation::OneByteLengths, ToyRepresentation::OneByteLengths),
    (Representation::TwoByteLengths, ToyRepresentation::TwoByteLengths),
  ] {
    let unit = |kind, body: &[u8]| toy_unit(written, kind, body).unwrap();
    let header = [
      unit(1, &toy_setup_body(320, 240, 2, 0)),
      unit(2, &toy_parameters_body(&[3, 4])),
    ]
    .concat();
    for framing in [Framing::Packet, Framing::Stream] {
      let mut budget = Budget::new(&Limits::new());
      let mut assembler = Toy::new(Input {
        framing,
        representation,
      });
      let cuts: Vec<usize> = (1..header.len()).collect();
      match framing {
        Framing::Packet => _ = offer_packet(&mut assembler, &mut budget, &header, &cuts),
        Framing::Stream => _ = offer_stream(&mut assembler, &mut budget, &header, &cuts),
      }
      assert_eq!(
        assembler.ending(),
        Some(&parsed(2, 7)),
        "{representation:?} {framing:?}"
      );
    }
  }
  let mut budget = Budget::new(&Limits::new());
  let mut malformed = toy(Framing::Packet);
  assert!(!offer_packet(&mut malformed, &mut budget, &parameters(&[7]), &[]));
  assert_eq!(malformed.ending(), Some(&Assembled::Malformed));
}
