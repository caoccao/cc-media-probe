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

//! Normalized fields recoverable from a retained codec header (JSON guide sections 7.1, 7.4 and 7.5).
//! The stream checks eligibility and exact values separately. Each codec shares its mapping with the probe.

use super::{CodecDetails, Shape};
use crate::model::{
  AudioInformation, BitDepth, ByteOrder, ChromaFormat, Component, FieldOrder, Provenance, SampleEncoding, SampleFormat,
  ScanType, Stream, VideoInformation,
};

/// Plane identities when established by a known color model.
#[derive(Clone, Copy, Default)]
enum Planes {
  #[default]
  Unknown,
  Luma {
    chroma: bool,
  },
  Rgb,
}

impl Planes {
  /// When the frame and configuration leave the model open, either model can
  /// explain the component depths, but one model must explain all of them.
  fn vp9(matrix: Option<u8>, chroma: Option<&ChromaFormat>, bt_2020: bool) -> &'static [Self] {
    if bt_2020
      || !matches!(
        chroma,
        None | Some(ChromaFormat::Chroma444 | ChromaFormat::Unrecognized(_))
      )
    {
      return &[Self::Luma { chroma: true }];
    }
    match matrix {
      Some(0) => &[Self::Rgb],
      Some(code) if crate::model::ColorDescription::defined_matrix(code) => &[Self::Luma { chroma: true }],
      _ => &[Self::Rgb, Self::Luma { chroma: true }],
    }
  }
}

/// These video headers give a common precision. An absent normalized pair makes no claim.
#[derive(Default)]
struct VideoEvidence {
  depth: Option<u64>,
  later_configuration: bool,
  planes: Planes,
  component_count: Option<u8>,
  chroma: Option<ChromaFormat>,
  scan: Option<(ScanType, Option<FieldOrder>)>,
  alpha: Option<bool>,
}

impl Stream {
  /// Claims must agree with each other even when the header has no recognized fields or state.
  pub(crate) fn codec_fields_fit(&self, eligible: bool) -> bool {
    let details = self.codec_details();
    if let Some(video) = self.video() {
      if let Some(CodecDetails::Vp9(header)) = details.filter(|_| eligible) {
        return header.vp9_fits(video);
      }
      if matches!(self.codec().codec(), Some(crate::Codec::Vp9)) || matches!(details, Some(CodecDetails::Vp9(_))) {
        return VideoEvidence {
          later_configuration: true,
          ..VideoEvidence::default()
        }
        .vp9_agrees(video, None, false);
      }
    }
    !eligible || details.is_none_or(|details| details.fields_fit(self))
  }
}

impl CodecDetails {
  fn fields_fit(&self, stream: &Stream) -> bool {
    if let Some(video) = stream.video() {
      if video.embedded_alpha().is_none()
        && ![
          video.bit_depth_provenance(),
          video.chroma_format_provenance(),
          video.scan_type_provenance(),
          video.field_order_provenance(),
        ]
        .into_iter()
        .any(bitstream)
      {
        return true;
      }
      return self.video_evidence().is_none_or(|evidence| evidence.agrees(video));
    }
    stream
      .audio()
      .is_none_or(|audio| self.audio_fits(audio, stream.header_status().is_parsed()))
  }

  /// A cut in a following frame, parameter set or substream determines completeness but cannot
  /// erase a version already read (JSON guide section 9). Inspect each independent record here.
  fn has_newer_record(&self) -> bool {
    match self {
      Self::Dts(header) => header
        .encoder_software_revision()
        .is_some_and(|revision| revision > super::dts::constants::LATEST_REVISION),
      Self::EnhancedAc3(header) => header.substreams().iter().any(|entry| entry.values().newer()),
      Self::Vp8(header) => header.configuration().is_some_and(|record| !record.understood()),
      Self::Vp9(header) => header.configuration().is_some_and(|record| !record.understood()),
      Self::Av1(header) => header.configuration().is_some_and(|record| !record.understood()),
      Self::H264(header) => header
        .configuration_record()
        .is_some_and(|record| record.configuration_version() != Some(super::h264::constants::RECORD_VERSION)),
      Self::H265(header) => header
        .configuration_record()
        .is_some_and(|record| record.configuration_version() != Some(super::h265::constants::RECORD_VERSION)),
      _ => false,
    }
  }

  /// The current sample format comes only from PCM. TrueHD and AC-4 can supply immersive
  /// signaling. Check these exclusions only on forms of the header that this reader knows.
  fn audio_fits(&self, audio: &AudioInformation, parsed: bool) -> bool {
    let format = bitstream(audio.sample_format_provenance());
    let immersive = bitstream(audio.immersive_provenance());
    if (!format && !immersive) || self.has_newer_record() {
      return true;
    }
    if let Self::Flac(header) = self {
      return header.configuration_version().is_some_and(|version| version != 0)
        || header.fits_status(&crate::completeness::HeaderStatus::not_attempted());
    }
    let Some(shape) = self.retained_shape().filter(|shape| shape.understood()) else {
      return true;
    };
    if format && !audio.sample_format().is_some_and(|claim| self.sample_matches(claim)) {
      return false;
    }
    !immersive
      || audio.immersive().is_some_and(|claim| match self {
        Self::TrueHd(header) => {
          let kinds = header.immersive();
          kinds.shown().next().is_some() && kinds.agrees(claim)
        }
        Self::Ac4(header) => parsed && shape == Shape::Complete && header.immersive_fits(claim),
        _ => false,
      })
  }

  fn sample_matches(&self, format: &SampleFormat) -> bool {
    let Self::Pcm(header) = self else {
      return false;
    };
    if matches!(format.encoding(), SampleEncoding::Unrecognized(_)) {
      return true;
    }
    header.sample_format().is_some_and(|expected| {
      format.encoding() == expected.encoding()
        && format.is_signed() == expected.is_signed()
        && (matches!(format.byte_order(), Some(ByteOrder::Unrecognized(_)))
          || format.byte_order() == expected.byte_order())
    })
  }

  /// Derive only the fields supported by this prefix, including a cut in the middle of a record.
  fn video_evidence(&self) -> Option<VideoEvidence> {
    let mut fields = VideoEvidence::default();
    match self {
      Self::Ffv1(header) if header.retained_shape().understood() => {
        use super::ffv1::constants::{RGB, YCBCR};
        let parameters = header.parameters();
        fields.planes = match parameters.colorspace_type {
          Some(RGB) => Planes::Rgb,
          Some(YCBCR) => Planes::Luma {
            chroma: parameters.chroma_planes == Some(true),
          },
          _ => Planes::Unknown,
        };
        fields.depth = parameters.depth();
        fields.chroma = parameters.chroma().ok().flatten();
        fields.alpha = parameters.alpha();
      }
      Self::Vp8(header) => {
        fields.later_configuration = self.has_newer_record();
        match header.version() {
          Some(version) if version > super::vp8::constants::LARGEST_VERSION => return None,
          None if header.configuration().is_none() || fields.later_configuration => return None,
          _ => {}
        }
        fields.depth = Some(u64::from(super::vp9::constants::EIGHT_BITS));
        fields.chroma = Some(ChromaFormat::Chroma420);
        fields.planes = Planes::Luma { chroma: true };
      }
      Self::MotionJpeg(header) if header.retained_shape().understood() => {
        if let Some(marker) = header.frame_marker() {
          let process = super::motion_jpeg::sampling::process(marker);
          fields.depth = header.sample_precision().and_then(|precision| process.depth(precision));
          fields.chroma = header.sampling();
          // Nf limits the frame even when no APP0 marker identifies its color model (T.81 B.2.2).
          fields.component_count = header.component_count();
          // JFIF (T.871 6.2) and AVI1 (OpenDML 7.0) precede the frame. Only the
          // distinction between luma alone and luma with chroma still needs the count.
          if header.interchange_format_version().is_some() || header.field_polarity().is_some() {
            fields.planes = Planes::Luma {
              chroma: fields.component_count.is_none_or(|count| count > 1),
            };
          }
        }
      }
      Self::ProRes(header) if header.retained_shape().understood() => {
        let frame = header.frame();
        fields.chroma = frame.chroma();
        fields.scan = frame.scan();
        fields.alpha = frame.alpha();
      }
      _ => return None,
    }
    Some(fields)
  }
}

/// Unknown origins do not claim a bitstream value (JSON guide section 6.1).
fn bitstream(origin: Option<&Provenance>) -> bool {
  matches!(origin, Some(Provenance::Bitstream))
}

impl super::Vp9Details {
  /// Check the entire claim against one possible cut. A header with no known
  /// members can still establish a depth or sampling (JSON guide section 9).
  fn vp9_fits(&self, video: &VideoInformation) -> bool {
    let later_configuration = self
      .configuration()
      .map_or_else(|| self.profile().is_none(), |record| !record.understood());
    let bt_2020 = self.color_space() == Some(super::vp9::constants::BT_2020_COLOR_SPACE);
    self.possible_sampling().any(|sampling| {
      VideoEvidence {
        depth: sampling.depth,
        chroma: sampling.chroma,
        later_configuration,
        ..VideoEvidence::default()
      }
      .vp9_agrees(video, sampling.matrix, bt_2020)
    })
  }
}

impl VideoEvidence {
  /// A matrix from the bitstream must come from the same interpretation as the
  /// sampling and depths. Container color has its own precedence (field guide 3.4).
  fn vp9_agrees(mut self, video: &VideoInformation, matrix: Option<u8>, bt_2020: bool) -> bool {
    let claimed = video
      .color()
      .filter(|color| bitstream(color.matrix_coefficients_provenance()))
      .and_then(crate::model::ColorDescription::matrix_coefficients);
    if claimed.is_some() && claimed != matrix && !(self.later_configuration && matrix.is_none()) {
      return false;
    }
    let sampling = self.chroma.as_ref().or_else(|| {
      video
        .chroma_format()
        .filter(|_| bitstream(video.chroma_format_provenance()))
    });
    let models = Planes::vp9(matrix.or(claimed), sampling, bt_2020);
    models.iter().any(|&model| {
      self.planes = model;
      self.agrees(video)
    })
  }

  /// Compare the scan and field order separately. A container declaration can supply just one.
  fn agrees(&self, video: &VideoInformation) -> bool {
    let scan = self.scan.as_ref();
    (!bitstream(video.bit_depth_provenance()) || video.bit_depth().is_some_and(|bits| self.depth_matches(bits)))
      && (!bitstream(video.chroma_format_provenance())
        || (self.later_configuration && self.chroma.is_none())
        || matches!(video.chroma_format(), Some(ChromaFormat::Unrecognized(_)))
        || video.chroma_format() == self.chroma.as_ref())
      && (self.later_configuration
        || !bitstream(video.scan_type_provenance())
        || matches!(video.scan_type(), Some(ScanType::Unrecognized(_)))
        || video.scan_type() == scan.map(|(kind, _)| kind))
      && (self.later_configuration
        || !bitstream(video.field_order_provenance())
        || matches!(video.field_order(), Some(FieldOrder::Unrecognized(_)))
        || video.field_order() == scan.and_then(|(_, order)| order.as_ref()))
      && (self.later_configuration || video.embedded_alpha().is_none_or(|present| self.alpha == Some(present)))
  }

  /// A newer configuration can establish an additional plane at the frame's precision. The
  /// video record already checked any explicit absence of embedded alpha (JSON guide section 7.4).
  fn permits(&self, component: &Component) -> bool {
    match component {
      Component::Alpha => self.alpha.unwrap_or(self.later_configuration),
      Component::Luma => !matches!(self.planes, Planes::Rgb),
      Component::Chroma => matches!(self.planes, Planes::Luma { chroma: true } | Planes::Unknown),
      Component::Red | Component::Green | Component::Blue => !matches!(self.planes, Planes::Luma { .. }),
      Component::Unrecognized(_) => true,
    }
  }

  fn depth_matches(&self, bits: &BitDepth) -> bool {
    // A later configuration can supply an unknown precision. The component identities
    // must still fit a single color model.
    if self.later_configuration && self.depth.is_none() {
      return bits
        .components()
        .iter()
        .all(|component| self.permits(component.component()));
    }
    self.depth.is_some_and(|expected| {
      (bits.common().is_some() || !bits.components().is_empty())
        && self
          .component_count
          .is_none_or(|count| bits.components().len() <= usize::from(count))
        && bits.common().is_none_or(|common| common == expected)
        && bits
          .components()
          .iter()
          .all(|component| component.bits() == expected && self.permits(component.component()))
    })
  }
}
