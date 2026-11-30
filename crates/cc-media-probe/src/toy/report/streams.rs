/*
* Copyright (c) 2026. caoccao.com Sam Cao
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
//! header the assembler of plan Phase 3, task 16, will parse, and any other codec is one that the toy format does
//! not know.

use crate::completeness::{HeaderStatus, Identification};
use crate::model::{CodecInformation, CodecNamespace, Identifier, RawCodecIdentifier, VideoInformation};
use crate::toy::constants::TOY_CODEC;
use crate::toy::walker::DeclaredStream;
use crate::utilities::{FourCharacterCode, decimal};
use crate::{Codec, Stream, StreamKind};

/// The stream at `index` of the report, which `declared` states. A video stream has its video information, of which
/// nothing is stated before its header is parsed.
pub(crate) fn stream(index: usize, declared: DeclaredStream) -> Stream {
  let (codec, identification) = if declared.codec == TOY_CODEC {
    (Codec::Toy, Identification::PendingParser)
  } else {
    (Codec::Unknown, Identification::UnknownCodec)
  };
  let kind = codec.kind().unwrap_or(StreamKind::Unknown);
  let video = (kind == StreamKind::Video).then(VideoInformation::unstated);
  let raw_identifier = RawCodecIdentifier::new(
    CodecNamespace::ToyCodecCode,
    FourCharacterCode::new(declared.codec).hexadecimal(),
  );
  Stream::declared(
    index,
    Some(Identifier::new(decimal(u64::from(declared.number)))),
    kind,
    CodecInformation::identified(codec, raw_identifier),
    HeaderStatus::identified(identification),
    video,
  )
}
