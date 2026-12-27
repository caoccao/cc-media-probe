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

//! The streams of a toy report (`docs/design/toy-format.md` section 5): a `TCOD` stream has `Codec::Toy`, whose
//! header its header assembler searched for (plan Phase 3, task 16), with the setup's width and height as its coded
//! size wherever the assembler read them and the header did not end malformed, as the maintainer chose at that task;
//! a stream that no packet reached keeps the walk's reason, and one whose per-stream header limit holds no byte beside
//! its continuation value has that limit, which ended it at its first packet; a build without the `zlib` feature
//! cannot read the header of a stream whose packets are compressed; and any other codec is one that the toy format
//! does not know.

use crate::codecs::Assembled;
use crate::completeness::{HeaderStatus, Identification, Reason};
use crate::input::Segments;
use crate::model::{CodecInformation, CodecNamespace, Identifier, RawCodecIdentifier, Size, VideoInformation};
use crate::toy::constants::TOY_CODEC;
use crate::toy::walker::{KeptStream, StreamHeader, ToyAssembler};
use crate::utilities::{FourCharacterCode, decimal};
use crate::{Codec, Limit, Stream, StreamKind};

/// The stream at `index` of the report, which `kept` states, whose header assembler, where a packet brought one, is
/// among `assemblers`, and whose header the walk's end, `header_end`, gave its reason where no packet reached it. A
/// video stream has its video information, which states the coded size of a header whose setup the assembler read.
pub(crate) fn stream(
  index: usize,
  kept: KeptStream,
  assemblers: &Segments<ToyAssembler>,
  header_end: &Reason,
) -> Stream {
  let declared = kept.declared;
  let codec = if declared.codec == TOY_CODEC {
    Codec::Toy
  } else {
    Codec::Unknown
  };
  let (header, size) = match kept.header {
    StreamHeader::Assembling(index) => {
      let assembler = assemblers.iter().nth(usize::from(index));
      let status = assembler.map_or_else(|| unexamined(header_end), ToyAssembler::status);
      (status, assembler.and_then(coded_size))
    }
    StreamHeader::Waiting(_) => (unexamined(header_end), None),
    StreamHeader::Exceeded => (unexamined(&Reason::exhausted(Limit::HeaderBytesPerStream)), None),
    StreamHeader::UnknownCodec => (HeaderStatus::identified(Identification::UnknownCodec), None),
    #[cfg(not(feature = "zlib"))]
    StreamHeader::CompressionUnavailable => (HeaderStatus::compression_unavailable(), None),
  };
  let kind = codec.kind().unwrap_or(StreamKind::Unknown);
  let video =
    (kind == StreamKind::Video).then(|| size.map_or_else(VideoInformation::unstated, VideoInformation::coded));
  let raw_identifier = RawCodecIdentifier::new(
    CodecNamespace::ToyCodecCode,
    FourCharacterCode::new(declared.codec).hexadecimal(),
  );
  Stream::declared(
    index,
    Some(Identifier::new(decimal(u64::from(declared.number)))),
    kind,
    CodecInformation::identified(codec, raw_identifier),
    header,
    video,
  )
}

/// The header status of a stream whose search ended for `reason` before any of its bytes was examined: one that no
/// packet reached, which the walk's end gave its reason, or one whose per-stream header limit holds no byte beside its
/// continuation value. It is not found within the budget, or not attempted where a source failed (`api.md` section
/// 5.4).
fn unexamined(reason: &Reason) -> HeaderStatus {
  let ended: Assembled<(), ()> = Assembled::Ended {
    reason: reason.clone(),
    fields: false,
    attempted: false,
  };
  ended.status()
}

/// The coded size that the setup states, where the assembler read it and the header did not end malformed (`api.md`
/// section 6.1).
fn coded_size(assembler: &ToyAssembler) -> Option<Size> {
  let setup = match assembler.ending()? {
    Assembled::Parsed(header) => Some(header.setup),
    Assembled::PartiallyParsedByDesign(setup) => Some(*setup),
    Assembled::Malformed | Assembled::UnsupportedVersion => None,
    Assembled::Ended { .. } => assembler.established().setup,
  };
  setup.and_then(|setup| Size::new(u64::from(setup.width), u64::from(setup.height)))
}
