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

//! The helpers of AV1's tests: the details and the warnings of a mapping, and sequence headers built field by field.

use crate::codecs::reading::{Mapped, Writer};
use crate::details::{Av1Details, CodecDetails};

/// The codes of the warnings of `mapped`.
pub(super) fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

/// The AV1 details of `mapped`.
pub(super) fn details(mapped: &Mapped) -> &Av1Details {
  let CodecDetails::Av1(details) = &mapped.details else {
    panic!("{:?}", mapped.details);
  };
  details
}

/// The fields of a sequence header's coding tools after its operating points and frame size, as the fixtures write
/// them, through `enable_restoration`.
pub(super) const TOOLS: &[(u32, u64)] = &[
  (1, 0),
  (1, 1),
  (1, 1),
  (1, 1),
  (1, 1),
  (1, 1),
  (1, 1),
  (1, 1),
  (1, 1),
  (1, 1),
  (1, 1),
  (1, 1),
  (3, 6),
  (1, 0),
  (1, 1),
  (1, 1),
];

/// The payload of a Main-profile sequence header with one operating point at `level`, of the Main tier, a maximum of
/// 1920 by 1080, and `color` after `high_bitdepth` and `mono_chrome`, then the film grain flag and the trailing bits.
pub(super) fn main_header(level: u64, color: &[(u32, u64)]) -> Vec<u8> {
  main_with_trailing(level, color, &[(1, 1)])
}

/// The payload of `main_header`, with `trailing` after the film grain flag in place of the trailing one bit.
pub(super) fn main_with_trailing(level: u64, color: &[(u32, u64)], trailing: &[(u32, u64)]) -> Vec<u8> {
  let mut writer = main_fields(level, color);
  writer.put(trailing).align();
  writer.bytes()
}

/// The fields of `main_header` through the film grain flag.
pub(super) fn main_fields(level: u64, color: &[(u32, u64)]) -> Writer {
  let mut writer = Writer::default();
  writer
    .put(&[(3, 0), (1, 0), (1, 0), (1, 0), (1, 0), (5, 0), (12, 0), (5, level)])
    .put(if level > 7 { &[(1, 0)] } else { &[] })
    .put(&[(4, 10), (4, 10), (11, 1919), (11, 1079), (1, 0)])
    .put(TOOLS)
    .put(&[(1, 0), (1, 0)])
    .put(color)
    .put(&[(1, 0)]);
  writer
}

/// An OBU of `obu_type` with its size and `payload`.
pub(super) fn obu(obu_type: u8, payload: &[u8]) -> Vec<u8> {
  let size = u8::try_from(payload.len()).unwrap();
  assert!(size < 0x80);
  [&[(obu_type << 3) | 0x02, size][..], payload].concat()
}

/// The payload of a reduced still-picture header of `profile` at level 4, 640 by 480, with `still_picture` as
/// `still`, `enable_superres` as `superres`, and `color` from `high_bitdepth` on, before the film grain flag.
pub(super) fn reduced(profile: u64, still: u64, superres: u64, color: &[(u32, u64)]) -> Vec<u8> {
  let mut writer = Writer::default();
  writer
    .put(&[(3, profile), (1, still), (1, 1), (5, 4)])
    .put(&[(4, 9), (4, 8), (10, 639), (9, 479)])
    .put(&[(1, 0), (1, 1), (1, 1), (1, superres), (1, 1), (1, 0)])
    .put(color)
    .put(&[(1, 0), (1, 1)])
    .align();
  writer.bytes()
}

/// The payload of a Main-profile header at level 8 whose `timing_info()` is `timing`, without decoder model, 8-bit
/// 4:2:0 without a color description.
pub(super) fn timed(timing: &[(u32, u64)]) -> Vec<u8> {
  let mut writer = Writer::default();
  writer
    .put(&[(3, 0), (1, 0), (1, 0), (1, 1)])
    .put(timing)
    .put(&[(1, 0), (1, 0), (5, 0), (12, 0), (5, 8), (1, 0)])
    .put(&[(4, 10), (4, 10), (11, 1919), (11, 1079), (1, 0)])
    .put(TOOLS)
    .put(&[(1, 0), (1, 0), (1, 0), (1, 0), (2, 0), (1, 0), (1, 0), (1, 1)])
    .align();
  writer.bytes()
}
