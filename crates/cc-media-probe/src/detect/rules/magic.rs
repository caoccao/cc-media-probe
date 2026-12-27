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

//! Formats whose first bytes are a magic of their own, with the fields after it that fix it, each certain once read
//! whole. Every field that the bytes read hold is checked before the rule waits, and a rule that waits asks for the
//! whole signature at once. The sources are named at each rule.

use crate::detect::bits::big_endian;
use crate::detect::constants::containers::{
  AMR_MAGICS, ASF_HEADER_GUID, CAF_FLAGS, CAF_MAGIC, CAF_VERSION, DVD_VIDEO_MAGICS, FIELD_LENGTH, FLAC_MAGIC,
  FLAC_STREAMINFO_LENGTH, FLAC_STREAMINFO_TYPE, FLV_DATA_OFFSET_AT, FLV_FIRST_TAG_SIZE, FLV_FLAGS_AT, FLV_MAGIC,
  FLV_RESERVED_FLAGS, FLV_SMALLEST_HEADER, IVF_HEADER_LENGTH, IVF_MAGIC, IVF_VERSION, OGG_FIRST_PAGE, OGG_FLAGS_FIRST,
  OGG_MAGIC, OGG_SIGNATURE_LENGTH, OGG_VERSION, REAL_AUDIO_MAGIC, REAL_AUDIO_VERSIONS, REAL_MEDIA_MAGIC,
  REAL_MEDIA_VERSION_AT, REAL_MEDIA_VERSIONS, STREAMINFO_LENGTH_BITS, STREAMINFO_TYPE_BITS, TTA_MAGIC,
  WAVPACK_HIGH_VERSION, WAVPACK_LARGEST_LOW_VERSION, WAVPACK_MAGIC, WAVPACK_SMALLEST_LOW_VERSION, WAVPACK_VERSION_AT,
  WAVPACK_VERSION_LENGTH,
};
use crate::detect::evaluation::Evaluation;
use crate::detect::fields::Fields;
use crate::detect::level::Level;
use crate::detect::view::{View, index, sum};

fn certain(checked: Result<(), Evaluation>) -> Evaluation {
  checked.map_or_else(|evaluation| evaluation, |()| Evaluation::Match(Level::Certain))
}

/// A magic, then the fields after it that `rest` checks, certain once both are whole: while the bytes read end inside
/// the magic, a wait for the least signature of `whole` bytes.
fn magic_then(view: &View, magic: &[u8], whole: usize, rest: impl FnOnce() -> Result<(), Evaluation>) -> Evaluation {
  certain(match view.expect(0, magic) {
    Err(Evaluation::Pending(_)) => Err(Evaluation::pending(view.absolute(whole))),
    Err(evaluation) => Err(evaluation),
    Ok(()) => rest(),
  })
}

/// Whether the bytes at `at` are one of `values`: none where every value differs from the bytes read, and a wait for
/// the shortest value that they agree with.
fn any_of_at(view: &View, at: usize, values: &[&[u8]]) -> Result<(), Evaluation> {
  let mut needed = None;
  for value in values {
    match view.expect(at, value) {
      Ok(()) => return Ok(()),
      Err(Evaluation::Pending(length)) => needed = Some(needed.map_or(length, |least: u64| least.min(length))),
      Err(_) => {}
    }
  }
  needed.map_or(Err(Evaluation::NoMatch), |length| Err(Evaluation::Pending(length)))
}

/// AMR and AMR-WB: one of the four magic numbers of RFC 4867, section 5, with its line feed.
pub(crate) fn amr(view: &View) -> Evaluation {
  certain(any_of_at(view, 0, AMR_MAGICS))
}

/// Ogg: `capture_pattern`, `stream_structure_version` 0, and a first page that begins a logical bitstream and
/// continues no packet (RFC 3533, section 6).
pub(crate) fn ogg(view: &View) -> Evaluation {
  magic_then(view, OGG_MAGIC, OGG_SIGNATURE_LENGTH, || {
    let mut fields = Fields::at(
      view,
      OGG_MAGIC.len(),
      OGG_SIGNATURE_LENGTH.saturating_sub(OGG_MAGIC.len()),
    );
    fields.expect(u8::BITS, OGG_VERSION);
    let flags = fields.read(u8::BITS);
    fields.check(flags.map(|flags| flags & OGG_FLAGS_FIRST == OGG_FIRST_PAGE));
    fields.verdict().signature(view.absolute(OGG_SIGNATURE_LENGTH))
  })
}

/// FLAC: the `fLaC` signature, then a streaminfo block's header, of type 0 and length 34, the last flag either way
/// (RFC 9639, sections 6, 8.1 and 8.2).
pub(crate) fn flac(view: &View) -> Evaluation {
  magic_then(view, FLAC_MAGIC, FLAC_MAGIC.len().saturating_add(FIELD_LENGTH), || {
    let mut fields = Fields::at(view, FLAC_MAGIC.len(), FIELD_LENGTH);
    fields.skip(1);
    fields.expect(STREAMINFO_TYPE_BITS, FLAC_STREAMINFO_TYPE);
    fields.expect(STREAMINFO_LENGTH_BITS, FLAC_STREAMINFO_LENGTH);
    fields
      .verdict()
      .signature(view.absolute(sum(FLAC_MAGIC.len(), FIELD_LENGTH)?))
  })
}

/// A certain signature of three fixed fields one after another from the format's start, judged together.
fn three_fields(view: &View, first: &[u8], second: &[u8], third: &[u8]) -> Evaluation {
  let second_at = first.len();
  let third_at = second_at.saturating_add(second.len());
  certain(view.expect_all(&[(0, first), (second_at, second), (third_at, third)]))
}

/// The Core Audio Format: `caff`, version 1 and flags 0 (Core Audio Format Specification, "CAF File Header").
pub(crate) fn core_audio_format(view: &View) -> Evaluation {
  three_fields(view, CAF_MAGIC, CAF_VERSION, CAF_FLAGS)
}

/// TTA: the format signature with its version, "TTA1" (`tausoft-tta`, the TTA1 header).
pub(crate) fn tta(view: &View) -> Evaluation {
  certain(view.expect(0, TTA_MAGIC))
}

/// WavPack: a block header's `wvpk` and a version from 0x402 to 0x410, a little-endian number whose low byte comes
/// first (WavPack 5 File Format, section 2.0).
pub(crate) fn wavpack(view: &View) -> Evaluation {
  magic_then(
    view,
    WAVPACK_MAGIC,
    WAVPACK_VERSION_AT.saturating_add(WAVPACK_VERSION_LENGTH),
    || {
      let version = view.available(WAVPACK_VERSION_AT, WAVPACK_VERSION_LENGTH);
      let low = version
        .first()
        .is_none_or(|low| (WAVPACK_SMALLEST_LOW_VERSION..=WAVPACK_LARGEST_LOW_VERSION).contains(low));
      let high = version.get(1).is_none_or(|high| *high == WAVPACK_HIGH_VERSION);
      if !(low && high) {
        return Err(Evaluation::NoMatch);
      }
      if version.len() < WAVPACK_VERSION_LENGTH {
        return Err(Evaluation::pending(
          view.absolute(sum(WAVPACK_VERSION_AT, WAVPACK_VERSION_LENGTH)?),
        ));
      }
      Ok(())
    },
  )
}

/// IVF: `DKIF`, version 0 and a header of 32 bytes (`multimedia-wiki-ivf`).
pub(crate) fn ivf(view: &View) -> Evaluation {
  three_fields(view, IVF_MAGIC, IVF_VERSION, IVF_HEADER_LENGTH)
}

/// FLV: the signature and version, the reserved flag bits 0, a `DataOffset` of at least 9, and the first
/// `PreviousTagSize0` 0 at that offset, wherever it lies (Adobe Flash Video File Format Specification 10.1, annex E.2
/// and E.3). A `DataOffset` that the bytes read cut short is the bytes read followed by zeros, and at least 9, as the
/// toy format reads a cut offset.
pub(crate) fn flv(view: &View) -> Evaluation {
  magic_then(
    view,
    FLV_MAGIC,
    FLV_SMALLEST_HEADER.saturating_add(FIELD_LENGTH),
    || {
      if view
        .byte(FLV_FLAGS_AT)
        .is_ok_and(|flags| flags & FLV_RESERVED_FLAGS != 0)
      {
        return Err(Evaluation::NoMatch);
      }
      let read = view.available(FLV_DATA_OFFSET_AT, FIELD_LENGTH);
      let mut stored = [0_u8; FIELD_LENGTH];
      for (into, byte) in stored.iter_mut().zip(read) {
        *into = *byte;
      }
      let offset = index(big_endian(&stored).unwrap_or_default())?;
      if read.len() < FIELD_LENGTH {
        return Err(Evaluation::pending(
          view.absolute(sum(offset.max(FLV_SMALLEST_HEADER), FIELD_LENGTH)?),
        ));
      }
      if offset < FLV_SMALLEST_HEADER {
        return Err(Evaluation::NoMatch);
      }
      view.expect(offset, FLV_FIRST_TAG_SIZE)
    },
  )
}

/// RealMedia: the `.RMF` object of the file header and an `object_version` of 0 or 1 (`realnetworks-rmff`, the
/// RealMedia file header).
pub(crate) fn real_media(view: &View) -> Evaluation {
  versioned(view, REAL_MEDIA_MAGIC, REAL_MEDIA_VERSION_AT, REAL_MEDIA_VERSIONS)
}

/// RealAudio: the header signature ".ra" 0xFD and a version of 3, 4 or 5 (`multimedia-wiki-realmedia`, the RealAudio
/// file headers).
pub(crate) fn real_audio(view: &View) -> Evaluation {
  versioned(view, REAL_AUDIO_MAGIC, REAL_AUDIO_MAGIC.len(), REAL_AUDIO_VERSIONS)
}

/// A magic, then at `at` one of `versions`, the whole signature awaited at once.
fn versioned(view: &View, magic: &[u8], at: usize, versions: &[&[u8]]) -> Evaluation {
  let version = any_of_at(view, at, versions);
  certain(match view.expect(0, magic) {
    Ok(()) => version,
    Err(Evaluation::Pending(length)) => match version {
      Err(Evaluation::NoMatch) => Err(Evaluation::NoMatch),
      Err(Evaluation::Pending(version)) => Err(Evaluation::Pending(version.max(length))),
      _ => Err(Evaluation::Pending(length)),
    },
    Err(evaluation) => Err(evaluation),
  })
}

/// ASF: the GUID of the header object, stored in little-endian order (ASF specification, sections 3.1 and 10.1).
pub(crate) fn asf(view: &View) -> Evaluation {
  certain(view.expect(0, ASF_HEADER_GUID))
}

/// DVD-Video: the identifier of a video manager or a video title set information file (`dvdinfo-ifo`,
/// `dvdinfo-ifo-vts`).
pub(crate) fn dvd_video(view: &View) -> Evaluation {
  certain(any_of_at(view, 0, DVD_VIDEO_MAGICS))
}
