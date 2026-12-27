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

use super::bit_model::BitModel;
use super::bit_reads::reach;
use super::byte_model::{ByteModel, ByteOrder};
use super::compared::{Read, compared, run};
use super::readers;
use crate::fuzzing_entry_points::Parser;
use crate::utilities::{BitOrder, BitReader, ByteReader, MostSignificantFirst};

/// The input of the readers' target of `reader`, `script` and `bytes`.
fn input(reader: u8, script: &[u8], bytes: &[u8]) -> Vec<u8> {
  [&[reader, u8::try_from(script.len()).unwrap()][..], script, bytes].concat()
}

/// The outcome that the readers' target reaches with `reader`, `script` and `bytes`, which must reach the readers.
fn outcome(reader: u8, script: &[u8], bytes: &[u8]) -> String {
  let reached = readers(&input(reader, script, bytes));
  assert_eq!(reached.parser(), Some(Parser::Readers));
  assert_eq!(reached.streams(), []);
  reached.outcome().to_owned()
}

#[test]
fn runs_each_read_of_the_byte_reader_against_its_model() {
  // Each of the 23 reads once, with a parameter of 3, over bytes that rise, and over bytes that fall, whose integers
  // are negative.
  let script: Vec<u8> = (0..23).flat_map(|code| [code, 3]).collect();
  let rising: Vec<u8> = (0..=255).collect();
  let falling: Vec<u8> = (0..=255).rev().collect();
  assert_eq!(
    (
      outcome(0, &script, &rising).as_str(),
      outcome(0, &script, &falling).as_str()
    ),
    ("read", "read")
  );
  // A signed and an unsigned 16.16 number, which the script's parameter byte reaches, as the review of plan Phase 3,
  // task 9, found one script byte for the read and its fraction bits stopping at 10.
  assert_eq!(
    outcome(0, &[17, 16, 18, 16], &[0x00, 0x01, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00]),
    "read"
  );
  // A byte, a big-endian u32 and a four-character code, one byte short.
  assert_eq!(outcome(0, &[0, 0, 3, 0, 19, 0], b"\x01\x00\x00\x00\x02ftp"), "short");
  // Taking 2 bytes, then skipping 9 of the 3 left, and each read but the rest and an empty run over no bytes.
  assert_eq!(outcome(0, &[20, 2, 21, 9], b"abcde"), "short");
  for code in 0..20 {
    assert_eq!(outcome(0, &[code, 1], &[]), "short", "{code}");
  }
  assert_eq!(
    (
      outcome(0, &[20, 0, 21, 0, 22, 0], &[]).as_str(),
      outcome(0, &[45, 0], &[]).as_str()
    ),
    ("read", "read")
  );
}

#[test]
fn runs_the_reads_of_each_bit_reader_against_its_model() {
  // A bit, a field of 7 bits, ue(v), se(v) and a skip of 3 bits: 1, 0101010, 010, 011 and 000.
  let script = [0, 0, 1, 7, 2, 0, 3, 0, 4, 3];
  assert_eq!(outcome(1, &script, &[0b1010_1010, 0b0100_1100, 0b0000_0000]), "read");
  assert_eq!(outcome(1, &script, &[0b1010_1010]), "short");
  // The Vorbis I specification's coding example, section 2.1.6, read in fields of 4, 3, 7 and 13 bits, and then a
  // bit and a skip, the third of the three reads least significant bit first.
  let vorbis = [0b1111_1100, 0b0100_1000, 0b1100_1110, 0b0000_0110];
  assert_eq!(outcome(2, &[1, 4, 1, 3, 1, 7, 1, 13, 0, 0, 2, 4], &vorbis), "read");
  assert_eq!(outcome(2, &[2, 9, 1, 24], &vorbis), "short");
  // The widest field and the first too wide, which the parameter byte reaches, where one script byte for both
  // stopped at 50 bits.
  for reader in [1, 2, 3] {
    assert_eq!(outcome(reader, &[1, 64], &[0xa5; 8]), "read", "{reader}");
    assert_eq!(outcome(reader, &[1, 64], &[0xa5; 7]), "short", "{reader}");
    assert_eq!(outcome(reader, &[1, 65], &[0xa5; 9]), "invalid", "{reader}");
    // A field of 32 bits over one byte needs 4, as the review found the reader saying 2.
    assert_eq!(outcome(reader, &[1, 32], &[0xff]), "short", "{reader}");
  }
}

#[test]
fn reads_the_exp_golomb_codes_against_the_model() {
  // The bit strings of codeNum 0 to 9 in ITU-T H.264 Table 9-2, read as ue(v) and as se(v), and one code more.
  let table = [0xa6, 0x42, 0x98, 0xe2, 0x04, 0x8a];
  assert_eq!(outcome(1, &[2, 0].repeat(10), &table), "read");
  assert_eq!(outcome(1, &[3, 0].repeat(10), &table), "read");
  assert_eq!(outcome(1, &[2, 0].repeat(11), &table), "short");
  // The largest code, as ue(v) and se(v); 32 leading zero bits; and codes short in the suffix and before the 1.
  let largest = [0x00, 0x00, 0x00, 0x01, 0xff, 0xff, 0xff, 0xfe];
  assert_eq!(
    (
      outcome(1, &[2, 0], &largest).as_str(),
      outcome(1, &[3, 0], &largest).as_str()
    ),
    ("read", "read")
  );
  assert_eq!(outcome(1, &[2, 0], &[0x00; 4]), "invalid");
  assert_eq!(outcome(1, &[2, 0], &[0x00, 0x01]), "short");
  assert_eq!(outcome(1, &[3, 0], &[0x00]), "short");
  // In a NAL unit's payload, a code of 23 leading zero bits across an emulation prevention byte.
  assert_eq!(outcome(3, &[2, 0], &[0x00, 0x00, 0x03, 0x01, 0xff, 0xff, 0xff]), "read");
  // Codes short before their 1 after 16 and 24 zero bits, which need the bytes that would make 32 zeros, as the
  // second review of plan Phase 3, task 9, found the reader needing 7 bytes after 24, and one short in its suffix;
  // and, in a NAL unit's payload, a code short after two zero bytes, which the next byte decides.
  for bytes in [&[0x00, 0x00][..], &[0x00, 0x00, 0x00], &[0x00, 0x00, 0x00, 0x80]] {
    assert_eq!(outcome(1, &[2, 0], bytes), "short", "{bytes:02x?}");
  }
  assert_eq!(outcome(3, &[3, 0], &[0x00, 0x00]), "short");
}

#[test]
fn reads_an_escaped_payload_against_the_model_unescaped_whole() {
  let escaped = [
    0x00, 0x00, 0x03, 0x01, 0x00, 0x00, 0x03, 0x03, 0x00, 0x03, 0x00, 0x00, 0x03, 0x00, 0x01, 0x00, 0x00, 0x03, 0x02,
  ];
  assert_eq!(outcome(3, &[1, 8].repeat(15), &escaped), "read");
  assert_eq!(outcome(3, &[1, 8].repeat(16), &escaped), "short");
  assert_eq!(outcome(3, &[4, 120, 1, 9], &escaped), "short");
  // A trailing emulation prevention byte, and the bytes needed after one.
  assert_eq!(outcome(3, &[1, 16, 0, 0], &[0x00, 0x00, 0x03]), "short");
  assert_eq!(outcome(3, &[1, 16, 1, 24], &[0x00, 0x00, 0x03, 0x01]), "short");
  // Reads short of a forbidden sequence that the next bytes could form, which the second review found needing every
  // bit of a field of 64 bits.
  for bytes in [
    &[][..],
    &[0x00],
    &[0x00, 0x00],
    &[0xff],
    &[0x00, 0x00, 0x03],
    &[0x00, 0x00, 0x03, 0x00],
  ] {
    assert_eq!(outcome(3, &[1, 64], bytes), "short", "{bytes:02x?}");
    assert_eq!(outcome(3, &[4, 200], bytes), "short", "{bytes:02x?}");
  }
  // The byte sequences that a NAL unit may not hold, met by a field, a skip and an Exp-Golomb code, and bytes before
  // them read.
  for forbidden in [
    &[0x00, 0x00, 0x00][..],
    &[0x00, 0x00, 0x01, 0xff],
    &[0x00, 0x00, 0x03, 0x04],
  ] {
    for script in [&[1, 24][..], &[4, 17], &[1, 16, 2, 0]] {
      assert_eq!(outcome(3, script, forbidden), "invalid", "{forbidden:02x?} {script:?}");
    }
    assert_eq!(outcome(3, &[1, 16], forbidden), "read");
  }
}

/// The outcome of `script` over `bytes` with reads that hold the reader against the wrong integer of the model: a
/// big-endian integer against the model's little-endian one, as a reader of the wrong byte order would be, and a
/// 16-bit integer against a 32-bit one.
fn swapped(script: &[u8], bytes: &[u8]) -> &'static str {
  let reads: [Read<ByteReader<'_>, ByteModel<'_>>; 2] = [
    |reader, model, _| compared(reader.big_endian::<u16>(), model.unsigned(ByteOrder::LittleEndian)),
    |reader, model, _| {
      compared(
        reader.big_endian::<u16>().map(u32::from),
        model.unsigned(ByteOrder::BigEndian),
      )
    },
  ];
  run(script, &reads, &mut ByteReader::new(bytes), &mut ByteModel::new(bytes)).outcome
}

#[test]
fn finds_a_read_on_which_the_reader_and_its_model_disagree() {
  // A palindrome hides the wrong byte order, other bytes do not, and a short read disagrees on the bytes needed.
  let swap = swapped;
  assert_eq!(
    (swap(&[0, 0], &[0x01, 0x01]), swap(&[0, 0], &[0x01, 0x02])),
    ("read", "mismatch")
  );
  assert_eq!(swap(&[1, 0], &[0x01]), "mismatch");
  // A bit read most significant bit first held against a model of the other order, and a reader that skips no
  // emulation prevention byte against one that refuses a forbidden sequence.
  let bits: [Read<BitReader<'_, MostSignificantFirst>, BitModel<'_>>; 1] =
    [|reader, model, width| compared(reader.bits(u32::from(width)), model.bits(u32::from(width)))];
  let mut reader = BitReader::most_significant_first(&[0x80]);
  let mut model = BitModel::new(&[0x80], BitOrder::LeastSignificantFirst);
  assert_eq!(run(&[0, 1], &bits, &mut reader, &mut model).outcome, "mismatch");
  let mut reader = BitReader::most_significant_first(&[0x00, 0x00, 0x01]);
  let mut model = BitModel::unescaped(&[0x00, 0x00, 0x01], 3);
  assert_eq!(run(&[0, 24], &bits, &mut reader, &mut model).outcome, "mismatch");
  // The same reader short of a field of 64 bits over two zero bytes, which needs 8, and the model of a NAL unit's
  // payload, which a third byte could end.
  let mut reader = BitReader::most_significant_first(&[0x00, 0x00]);
  let mut model = BitModel::unescaped(&[0x00, 0x00], 8);
  assert_eq!(run(&[0, 64], &bits, &mut reader, &mut model).outcome, "mismatch");
}

#[test]
fn unescapes_as_much_of_the_payload_as_the_reads_reach() {
  // Each read passes over at most 255 bits, so a script of 127 skips of 255 bits reaches 4049 bytes, which an input
  // of 4048 bytes lacks one bit of, and a longer one holds.
  assert_eq!(
    (reach(&[]), reach(&[4]), reach(&[4, 0]), reach(&[4; 254])),
    (0, 0, 32, 4049)
  );
  let skips = [4, 255].repeat(127);
  for (length, expected) in [(4048, "short"), (4049, "read"), (1 << 16, "read")] {
    assert_eq!(outcome(3, &skips, &vec![0xff; length]), expected, "{length}");
  }
}

#[test]
fn takes_the_bytes_into_both_checksums_in_pieces() {
  assert_eq!(outcome(4, &[1, 2, 0, 200], b"123456789"), "read");
  assert_eq!(outcome(4, &[], b""), "read");
}

#[test]
fn rejects_an_input_that_names_no_reader_or_whose_script_runs_past_it() {
  for input in [&[][..], &[0], &[5, 0], &[0, 3, 1, 2]] {
    let reached = readers(input);
    assert_eq!((reached.parser(), reached.outcome()), (None, "rejected"), "{input:?}");
  }
  // A last script byte without its parameter is no read.
  assert_eq!(outcome(1, &[0], &[]), "read");
}
