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

//! Normalized fields recoverable from a retained codec header (consistency check, section 4).
//! The stream checks eligibility and exact values separately. Each codec shares its mapping with the probe.

use super::{CodecDetails, RetainedHeader, Shape};
use crate::model::{
  AudioInformation, BitDepth, ByteOrder, ChromaFormat, ColorRange, Component, FieldOrder, Provenance, SampleEncoding,
  SampleFormat, ScanType, Stream, VideoInformation,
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
  fn vp(
    matrix: Option<u8>,
    claimed: Option<u8>,
    chroma: Option<&ChromaFormat>,
    requires_luma: bool,
  ) -> &'static [Self] {
    if requires_luma
      || !matches!(
        chroma,
        None | Some(ChromaFormat::Chroma444 | ChromaFormat::Unrecognized(_))
      )
    {
      // The frame can override a conflicting configuration. A normalized identity
      // matrix, however, requires RGB at full resolution (VP binding, chromaSubsampling).
      return if claimed == Some(0) {
        &[]
      } else {
        &[Self::Luma { chroma: true }]
      };
    }
    match matrix.or(claimed) {
      Some(0) => &[Self::Rgb],
      Some(code) if crate::model::ColorDescription::defined_matrix(code) => &[Self::Luma { chroma: true }],
      _ => &[Self::Rgb, Self::Luma { chroma: true }],
    }
  }
}

/// A frame can require a single precision before the field that selects it arrives.
#[derive(Clone, Copy)]
enum Precision {
  Known(u64),
  /// T.81 B.2.2, `P` is one byte for all components, even when the process is unfamiliar.
  JpegByte,
  /// VP9 section 6.2.2, `ten_or_twelve_bit` selects one depth for the whole frame.
  Vp9Profile(u8),
}

impl Precision {
  fn permits(self, bits: u64) -> bool {
    match self {
      Self::Known(depth) => bits == depth,
      Self::JpegByte => u8::try_from(bits).is_ok(),
      Self::Vp9Profile(profile) => {
        u8::try_from(bits).is_ok_and(|depth| super::vp_codec_configuration::validation::vp9_depth(Some(profile), depth))
      }
    }
  }
}

/// An absent normalized pair makes no claim.
#[derive(Default)]
struct VideoEvidence {
  precision: Option<Precision>,
  later_layout: bool,
  planes: Planes,
  chroma: Option<ChromaFormat>,
  scan: Option<(ScanType, Option<FieldOrder>)>,
  alpha: Option<bool>,
}

impl Stream {
  /// A new state or identification alone leaves eligibility open. A recognized record still
  /// constrains every bitstream claim, even alongside a newer layout.
  pub(crate) fn codec_fields_fit(&self, may_be_parsed: bool) -> bool {
    let details = self.codec_details();
    if let Some(video) = self.video() {
      if let Some(agrees) = details.and_then(|details| details.video_fits(video)) {
        return agrees;
      }
      // Even if only the codec is recognized, the normalized VP fields must agree.
      if matches!(self.codec().codec(), Some(crate::Codec::Vp8 | crate::Codec::Vp9)) {
        return VideoEvidence {
          later_layout: true,
          ..VideoEvidence::default()
        }
        .vp_agrees(video, None, false);
      }
    }
    let Some(details) = details else {
      return true;
    };
    // A later layout can supply fields this reader cannot verify. For a known layout,
    // a container classification alone cannot make it a source of another kind's fields.
    if details.has_newer_record() {
      return true;
    }
    let Some((kind, shape)) = details.retained_layout().filter(|(_, shape)| shape.understood()) else {
      return true;
    };
    self.kind() == &kind
      && self
        .audio()
        .is_none_or(|audio| details.audio_fits(audio, may_be_parsed && shape == Shape::Complete))
  }
}

impl CodecDetails {
  /// A cut in a following frame, parameter set or substream determines completeness but cannot
  /// erase a version already read (consistency check, section 4). Inspect each independent record here.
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

  /// Of the recognized audio layouts, PCM can give the sample format. TrueHD and a
  /// complete AC-4 configuration can supply immersive signaling.
  fn audio_fits(&self, audio: &AudioInformation, complete: bool) -> bool {
    let format = bitstream(audio.sample_format_provenance());
    let immersive = bitstream(audio.immersive_provenance());
    if format && !audio.sample_format().is_some_and(|claim| self.sample_matches(claim)) {
      return false;
    }
    !immersive
      || audio.immersive().is_some_and(|claim| match self {
        Self::TrueHd(header) => {
          let kinds = header.immersive();
          kinds.shown().next().is_some() && kinds.agrees(claim)
        }
        Self::Ac4(header) => complete && header.immersive_fits(claim),
        _ => false,
      })
  }

  fn sample_matches(&self, format: &SampleFormat) -> bool {
    let Self::Pcm(header) = self else {
      return false;
    };
    let Some(expected) = header.sample_format() else {
      return false;
    };
    (matches!(format.encoding(), SampleEncoding::Unrecognized(_)) || format.encoding() == expected.encoding())
      && format.is_signed() == expected.is_signed()
      && match format.byte_order() {
        Some(ByteOrder::Unrecognized(_)) => expected.byte_order().is_some(),
        order => order == expected.byte_order(),
      }
  }

  /// Compare only the fields supported by this prefix, including a cut in the middle of a record.
  fn video_fits(&self, video: &VideoInformation) -> Option<bool> {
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
        fields.precision = parameters.depth().map(Precision::Known);
        fields.chroma = parameters.chroma().ok().flatten();
        fields.alpha = parameters.alpha();
      }
      Self::Vp9(header) => return Some(header.vp9_fits(video)),
      Self::Vp8(header) => {
        let frame = header
          .version()
          .is_some_and(|version| version <= super::vp8::constants::LARGEST_VERSION);
        let record = header
          .configuration()
          .is_some_and(super::VpCodecConfigurationDetails::understood);
        fields.later_layout = self.has_newer_record() || (!frame && header.version().is_some());
        if !frame && !record {
          return None;
        }
        // Either understood representation establishes 4:2:0, including beside a newer one.
        if bitstream_matrix(video).is_some_and(|code| !super::vp_codec_configuration::validation::vp8_matrix(code))
          || (!fields.later_layout && !vp8_color_fits(video, header.configuration()))
        {
          return Some(false);
        }
        fields.precision = Some(Precision::Known(u64::from(super::vp9::constants::EIGHT_BITS)));
        fields.chroma = Some(ChromaFormat::Chroma420);
        fields.planes = Planes::Luma { chroma: true };
      }
      Self::MotionJpeg(header) => {
        // JFIF (T.871 6.2) and AVI1 (OpenDML 7.0) precede the frame. A later
        // coding process cannot change the roles these markers already established.
        use super::motion_jpeg::constants::{COLOR_COMPONENTS, JFIF_PRECISION};
        fields.later_layout = !header.retained_shape().understood();
        let jfif = header.interchange_format_version().is_some();
        let mut count = header.component_count();
        fields.chroma = header.sampling();
        if fields.later_layout
          && fields.chroma.is_none()
          && let Some(claim) = bitstream_chroma(video)
        {
          let Ok(required) = header.required_count(claim) else {
            return Some(false);
          };
          count = count.or(required);
        }
        // The process limits Nf before it arrives and even if the stored count is forbidden.
        let process = header.frame_marker().map(super::motion_jpeg::sampling::process);
        if bitstream(video.bit_depth_provenance())
          && let Some(depth) = video.bit_depth()
          && !header.permits_components(depth, process, count)
        {
          return Some(false);
        }
        if header.has_color_model() {
          fields.planes = Planes::Luma {
            chroma: count.is_none_or(|number| number > 1),
          };
          if fields.later_layout && (jfif || matches!(count, Some(1 | COLOR_COMPONENTS))) {
            fields.alpha = Some(false);
          }
        }
        // JFIF constrains even a future process before P arrives. A known process
        // still needs the actual precision byte to supply a bitstream depth.
        fields.precision = match (process, header.sample_precision()) {
          (Some(_), None) if fields.later_layout && jfif => Some(Precision::Known(u64::from(JFIF_PRECISION))),
          (Some(_), None) if fields.later_layout => Some(Precision::JpegByte),
          (_, Some(precision)) if fields.later_layout && !jfif => Some(Precision::Known(u64::from(precision))),
          (Some(process), Some(precision)) => {
            let depth = process.depth(precision, jfif);
            if depth.is_none() && bitstream(video.bit_depth_provenance()) {
              return Some(false);
            }
            depth.map(Precision::Known)
          }
          _ => None,
        };
      }
      Self::ProRes(header) if header.retained_shape().understood() => {
        let frame = header.frame();
        fields.chroma = frame.chroma();
        fields.scan = frame.scan();
        fields.alpha = frame.alpha();
      }
      _ => return None,
    }
    Some(fields.agrees(video))
  }
}

/// Unknown origins do not claim a bitstream value (JSON guide section 6.1).
fn bitstream(origin: Option<&Provenance>) -> bool {
  matches!(origin, Some(Provenance::Bitstream))
}

fn bitstream_chroma(video: &VideoInformation) -> Option<&ChromaFormat> {
  video
    .chroma_format()
    .filter(|_| bitstream(video.chroma_format_provenance()))
}

/// Of the VP8 and VP9 fields we read, only `vpcC` supplies these two code points
/// (field guide section 5.2). A cut can leave just the first one. The normalized
/// color record already excludes the unspecified code point.
fn configured_color_fits(video: &VideoInformation, configuration: Option<&super::VpCodecConfigurationDetails>) -> bool {
  let Some(color) = video.color() else {
    return true;
  };
  (!bitstream(color.primaries_provenance())
    || color.primaries() == configuration.and_then(super::VpCodecConfigurationDetails::color_primaries))
    && (!bitstream(color.transfer_characteristics_provenance())
      || color.transfer_characteristics()
        == configuration.and_then(super::VpCodecConfigurationDetails::transfer_characteristics))
}

/// The VP8 frame tag and dimensions supply no color fields (RFC 6386 section 9.1).
fn vp8_color_fits(video: &VideoInformation, configuration: Option<&super::VpCodecConfigurationDetails>) -> bool {
  let matrix = configuration.and_then(super::VpCodecConfigurationDetails::matrix_coefficients);
  let range = configuration.and_then(super::VpCodecConfigurationDetails::video_full_range_flag);
  configured_color_fits(video, configuration)
    && bitstream_matrix(video).is_none_or(|code| Some(code) == matrix)
    && range_fits(video, range, false)
}

fn bitstream_matrix(video: &VideoInformation) -> Option<u8> {
  video
    .color()
    .filter(|color| bitstream(color.matrix_coefficients_provenance()))
    .and_then(crate::model::ColorDescription::matrix_coefficients)
}

/// A VP8 range needs the configuration flag. VP9 can also supply a frame range.
fn range_fits(video: &VideoInformation, full_range: Option<bool>, later_layout: bool) -> bool {
  let Some(color) = video.color().filter(|color| bitstream(color.range_provenance())) else {
    return true;
  };
  color.range().is_none_or(|range| match full_range {
    Some(full) => matches!(range, ColorRange::Unrecognized(_)) || full == (*range == ColorRange::Full),
    None => later_layout,
  })
}

impl super::Vp9Details {
  /// Check the entire claim against one possible cut. A header with no known
  /// members can still establish a depth or sampling (consistency check, section 4).
  fn vp9_fits(&self, video: &VideoInformation) -> bool {
    let later_layout = self
      .configuration()
      .map_or_else(|| self.profile().is_none(), |record| !record.understood());
    if (!later_layout && !configured_color_fits(video, self.configuration()))
      || bitstream_chroma(video).is_some_and(|claim| !self.permits_sampling(claim))
      || bitstream_matrix(video).is_some_and(|code| !self.permits_matrix(code))
      || !range_fits(video, self.full_range(), later_layout)
    {
      return false;
    }
    let requires_luma = self.color_space() == Some(super::vp9::constants::BT_2020_COLOR_SPACE)
      || (self.subsampling_y().is_none() && self.subsampling_x() == Some(true));
    self.possible_sampling().any(|sampling| {
      let precision = match sampling.depth {
        Some(depth) => Some(Precision::Known(depth)),
        None if later_layout => self.profile().map(Precision::Vp9Profile),
        None => None,
      };
      VideoEvidence {
        precision,
        chroma: sampling.chroma,
        later_layout,
        ..VideoEvidence::default()
      }
      .vp_agrees(video, sampling.matrix, requires_luma)
    })
  }
}

impl VideoEvidence {
  /// A matrix from the bitstream must come from the same interpretation as the
  /// sampling and depths. Container color has its own precedence (field guide 3.4).
  fn vp_agrees(mut self, video: &VideoInformation, matrix: Option<u8>, requires_luma: bool) -> bool {
    let claimed = bitstream_matrix(video);
    if claimed.is_some() && claimed != matrix && !(self.later_layout && matrix.is_none()) {
      return false;
    }
    let sampling = self.chroma.as_ref().or_else(|| bitstream_chroma(video));
    let models = Planes::vp(matrix, claimed, sampling, requires_luma);
    models.iter().any(|&model| {
      self.planes = model;
      self.agrees(video)
    })
  }

  /// A newer enum value can change how a property is expressed. A recognized
  /// header must still have reached the field that supplies that property.
  fn property_fits<Value: PartialEq>(
    &self,
    origin: Option<&Provenance>,
    claim: Option<&Value>,
    evidence: Option<&Value>,
    unfamiliar: impl FnOnce(&Value) -> bool,
  ) -> bool {
    !bitstream(origin)
      || evidence.map_or(self.later_layout, |known| {
        claim.is_some_and(|value| value == known || unfamiliar(value))
      })
  }

  /// Compare the scan and field order separately. A container declaration can supply just one.
  fn agrees(&self, video: &VideoInformation) -> bool {
    let scan = self.scan.as_ref();
    (!bitstream(video.bit_depth_provenance()) || video.bit_depth().is_some_and(|bits| self.depth_matches(bits)))
      && self.property_fits(
        video.chroma_format_provenance(),
        video.chroma_format(),
        self.chroma.as_ref(),
        |value| matches!(value, ChromaFormat::Unrecognized(_)),
      )
      && self.property_fits(
        video.scan_type_provenance(),
        video.scan_type(),
        scan.map(|(kind, _)| kind),
        |value| matches!(value, ScanType::Unrecognized(_)),
      )
      && self.property_fits(
        video.field_order_provenance(),
        video.field_order(),
        scan.and_then(|(_, order)| order.as_ref()),
        |value| matches!(value, FieldOrder::Unrecognized(_)),
      )
      && video
        .embedded_alpha()
        .is_none_or(|present| self.alpha.map_or(self.later_layout, |known| known == present))
  }

  /// A newer layout can establish an additional plane at the frame's precision. The
  /// video record already checked any explicit absence of embedded alpha (consistency check, section 4).
  fn permits(&self, component: &Component) -> bool {
    match component {
      Component::Alpha => self.alpha.unwrap_or(self.later_layout),
      Component::Luma => !matches!(self.planes, Planes::Rgb),
      Component::Chroma => matches!(self.planes, Planes::Luma { chroma: true } | Planes::Unknown),
      Component::Red | Component::Green | Component::Blue => !matches!(self.planes, Planes::Luma { .. }),
      Component::Unrecognized(_) => true,
    }
  }

  fn depth_matches(&self, bits: &BitDepth) -> bool {
    let Some(precision) = self.precision else {
      return self.later_layout
        && bits
          .components()
          .iter()
          .all(|component| self.permits(component.component()));
    };
    // Without an explicit common value, the first component fixes the only
    // possible precision. All other components must admit that same choice.
    let Some(depth) = bits
      .common()
      .or_else(|| bits.components().first().map(crate::model::ComponentDepth::bits))
    else {
      return false;
    };
    precision.permits(depth)
      && bits
        .components()
        .iter()
        .all(|component| component.bits() == depth && self.permits(component.component()))
  }
}
