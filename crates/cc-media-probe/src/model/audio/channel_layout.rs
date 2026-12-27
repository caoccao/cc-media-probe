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

//! `ChannelLayout`, `ChannelPosition` and `Speaker`, where an audio stream's channels play (`api.md` section 6.6).

use super::Ambisonics;
use super::constants::{
  BACK_CENTER_NAME, BACK_LEFT_NAME, BACK_RIGHT_NAME, BOTTOM_FRONT_CENTER_NAME, BOTTOM_FRONT_LEFT_NAME,
  BOTTOM_FRONT_RIGHT_NAME, FRONT_CENTER_NAME, FRONT_LEFT_NAME, FRONT_LEFT_OF_CENTER_NAME, FRONT_RIGHT_NAME,
  FRONT_RIGHT_OF_CENTER_NAME, LOW_FREQUENCY_2_NAME, LOW_FREQUENCY_NAME, SCREEN_LEFT_NAME, SCREEN_RIGHT_NAME,
  SIDE_LEFT_NAME, SIDE_RIGHT_NAME, SURROUND_DIRECT_LEFT_NAME, SURROUND_DIRECT_RIGHT_NAME, TOP_BACK_CENTER_NAME,
  TOP_BACK_LEFT_NAME, TOP_BACK_RIGHT_NAME, TOP_CENTER_NAME, TOP_FRONT_CENTER_NAME, TOP_FRONT_LEFT_NAME,
  TOP_FRONT_RIGHT_NAME, TOP_SIDE_LEFT_NAME, TOP_SIDE_RIGHT_NAME, VERTICAL_HEIGHT_FRONT_CENTER_NAME,
  VERTICAL_HEIGHT_FRONT_LEFT_NAME, VERTICAL_HEIGHT_FRONT_RIGHT_NAME, VERTICAL_HEIGHT_SURROUND_LEFT_NAME,
  VERTICAL_HEIGHT_SURROUND_RIGHT_NAME, WIDE_LEFT_NAME, WIDE_RIGHT_NAME,
};
use crate::Rational;
use crate::form_record::form_record;
use crate::string_enumeration::string_enumeration;

form_record! {
  /// Where an audio stream's channels play: one position per channel in stream order, and the ambisonic layout of
  /// the channels that hold ambisonic components. A layout that a format states only by a standardized code without
  /// an approved mapping stays in the details (F11).
  ///
  /// ```
  /// use cc_media_probe::model::ChannelLayout;
  ///
  /// fn describe(layout: &ChannelLayout) -> Vec<String> {
  ///     let mut channels: Vec<String> = layout
  ///         .channels()
  ///         .iter()
  ///         .map(|channel| {
  ///             if channel.is_unassigned() {
  ///                 return "unassigned".to_owned();
  ///             }
  ///             if let Some(component) = channel.ambisonic_component() {
  ///                 return format!("ambisonic component {component}");
  ///             }
  ///             match (channel.speaker(), channel.azimuth(), channel.elevation()) {
  ///                 (Some(speaker), _, _) => speaker.as_str().to_owned(),
  ///                 (None, Some(azimuth), elevation) => format!("azimuth {azimuth}, elevation {elevation:?}"),
  ///                 (None, None, _) => "unknown".to_owned(),
  ///             }
  ///         })
  ///         .collect();
  ///     if let Some(ambisonics) = layout.ambisonics() {
  ///         channels.push(format!("ambisonics of order {}", ambisonics.order()));
  ///     }
  ///     channels
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct ChannelLayout {
    channels: Vec<ChannelPosition>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    ambisonics: Option<Ambisonics>,
  }
}

impl ChannelLayout {
  /// Ambisonic components followed by an optional stereo pair (RFC 8486 sections 3.1 to 3.3).
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn with_components(mut channels: Vec<ChannelPosition>, order: u64, components: u64, stereo: bool) -> Self {
    channels.extend((0..components).map(|component| ChannelPosition {
      ambisonic_component: Some(component),
      unassigned: false,
      ..ChannelPosition::without_assignment()
    }));
    if stereo {
      channels.extend([Speaker::FrontLeft, Speaker::FrontRight].map(ChannelPosition::at_speaker));
    }
    Self {
      channels,
      ambisonics: Some(Ambisonics::of_order(order)),
    }
  }

  /// One position per channel, in stream order.
  #[must_use]
  pub fn channels(&self) -> &[ChannelPosition] {
    &self.channels
  }

  /// The ambisonic layout of the channels that hold ambisonic components.
  #[must_use]
  pub fn ambisonics(&self) -> Option<&Ambisonics> {
    self.ambisonics.as_ref()
  }

  /// The layout of these positions, one for each channel in stream order, with no ambisonic channels.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn of_positions(channels: Vec<ChannelPosition>) -> ChannelLayout {
    let ambisonics = None;
    ChannelLayout { channels, ambisonics }
  }
}

form_record! {
  /// Where one channel plays: a named speaker, coordinates in degrees, an ambisonic component, or no assigned
  /// position. `ChannelLayout` shows an example.
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct ChannelPosition {
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    speaker: Option<Speaker>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    azimuth: Option<Rational>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    elevation: Option<Rational>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    ambisonic_component: Option<u64>,
    unassigned: bool,
  }
  check = ChannelPosition::check_form;
}

impl ChannelPosition {
  /// The named position of the channel's speaker.
  #[must_use]
  pub fn speaker(&self) -> Option<&Speaker> {
    self.speaker.as_ref()
  }

  /// The azimuth, in signed degrees, where the format gives coordinates.
  #[must_use]
  pub fn azimuth(&self) -> Option<Rational> {
    self.azimuth
  }

  /// The elevation, in signed degrees, where the format gives coordinates.
  #[must_use]
  pub fn elevation(&self) -> Option<Rational> {
    self.elevation
  }

  /// The ambisonic component that the channel holds.
  #[must_use]
  pub fn ambisonic_component(&self) -> Option<u64> {
    self.ambisonic_component
  }

  /// Whether the channel has no assigned position.
  #[must_use]
  pub fn is_unassigned(&self) -> bool {
    self.unassigned
  }

  /// The position of `speaker`.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn at_speaker(speaker: Speaker) -> ChannelPosition {
    ChannelPosition {
      speaker: Some(speaker),
      unassigned: false,
      ..ChannelPosition::without_assignment()
    }
  }

  /// The position of a channel that has none assigned.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn without_assignment() -> ChannelPosition {
    ChannelPosition {
      speaker: None,
      azimuth: None,
      elevation: None,
      ambisonic_component: None,
      unassigned: true,
    }
  }

  /// Whether a channel without an assigned position names none, as the fourth review of the third slice's first
  /// part asked, which read one that was unassigned and at the front left (`api.md` section 6.6): no speaker and no
  /// coordinates. An ambisonic component is no position, so an unassigned channel may hold one.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let assigned = self.speaker.is_some() || self.azimuth.is_some() || self.elevation.is_some();
    if self.unassigned && assigned {
      Err(super::constants::CHANNEL_POSITION_MESSAGE)
    } else {
      Ok(())
    }
  }
}

string_enumeration! {
  /// A named speaker position, an open set. Plan Phase 3, task 10, added the 18 speakers of a WAVEFORMATEXTENSIBLE
  /// channel mask (`microsoft-waveformatextensible`), each named after its flag, which RFC 9639 section 8.6.2 lists
  /// too, calling the top back speakers "top rear"; a later phase adds the positions that its formats name.
  /// `ChannelLayout` shows an example.
  ///
  /// ```
  /// use cc_media_probe::model::Speaker;
  ///
  /// assert_eq!(Speaker::LowFrequency.as_str(), "low_frequency");
  /// ```
  Speaker {
    /// The front left speaker, bit 0 of a WAVEFORMATEXTENSIBLE channel mask.
    FrontLeft => FRONT_LEFT_NAME,
    /// The front right speaker, bit 1 of a WAVEFORMATEXTENSIBLE channel mask.
    FrontRight => FRONT_RIGHT_NAME,
    /// The front center speaker, bit 2 of a WAVEFORMATEXTENSIBLE channel mask.
    FrontCenter => FRONT_CENTER_NAME,
    /// The low frequency speaker, bit 3 of a WAVEFORMATEXTENSIBLE channel mask.
    LowFrequency => LOW_FREQUENCY_NAME,
    /// The back left speaker, bit 4 of a WAVEFORMATEXTENSIBLE channel mask.
    BackLeft => BACK_LEFT_NAME,
    /// The back right speaker, bit 5 of a WAVEFORMATEXTENSIBLE channel mask.
    BackRight => BACK_RIGHT_NAME,
    /// The front left of center speaker, bit 6 of a WAVEFORMATEXTENSIBLE channel mask.
    FrontLeftOfCenter => FRONT_LEFT_OF_CENTER_NAME,
    /// The front right of center speaker, bit 7 of a WAVEFORMATEXTENSIBLE channel mask.
    FrontRightOfCenter => FRONT_RIGHT_OF_CENTER_NAME,
    /// The back center speaker, bit 8 of a WAVEFORMATEXTENSIBLE channel mask.
    BackCenter => BACK_CENTER_NAME,
    /// The side left speaker, bit 9 of a WAVEFORMATEXTENSIBLE channel mask.
    SideLeft => SIDE_LEFT_NAME,
    /// The side right speaker, bit 10 of a WAVEFORMATEXTENSIBLE channel mask.
    SideRight => SIDE_RIGHT_NAME,
    /// The top center speaker, bit 11 of a WAVEFORMATEXTENSIBLE channel mask.
    TopCenter => TOP_CENTER_NAME,
    /// The top front left speaker, bit 12 of a WAVEFORMATEXTENSIBLE channel mask.
    TopFrontLeft => TOP_FRONT_LEFT_NAME,
    /// The top front center speaker, bit 13 of a WAVEFORMATEXTENSIBLE channel mask.
    TopFrontCenter => TOP_FRONT_CENTER_NAME,
    /// The top front right speaker, bit 14 of a WAVEFORMATEXTENSIBLE channel mask.
    TopFrontRight => TOP_FRONT_RIGHT_NAME,
    /// The top back left speaker, bit 15 of a WAVEFORMATEXTENSIBLE channel mask.
    TopBackLeft => TOP_BACK_LEFT_NAME,
    /// The top back center speaker, bit 16 of a WAVEFORMATEXTENSIBLE channel mask.
    TopBackCenter => TOP_BACK_CENTER_NAME,
    /// The top back right speaker, bit 17 of a WAVEFORMATEXTENSIBLE channel mask.
    TopBackRight => TOP_BACK_RIGHT_NAME,
    /// The left wide speaker, `Lw` of the pair `Lw/Rw` (ETSI TS 102 366, table E.1.4).
    WideLeft => WIDE_LEFT_NAME,
    /// The right wide speaker, `Rw` of the pair `Lw/Rw` (ETSI TS 102 366, table E.1.4).
    WideRight => WIDE_RIGHT_NAME,
    /// The left surround direct speaker, `Lsd` of the pair `Lsd/Rsd` (ETSI TS 102 366, table E.1.4).
    SurroundDirectLeft => SURROUND_DIRECT_LEFT_NAME,
    /// The right surround direct speaker, `Rsd` of the pair `Lsd/Rsd` (ETSI TS 102 366, table E.1.4).
    SurroundDirectRight => SURROUND_DIRECT_RIGHT_NAME,
    /// The left front vertical height speaker, `Vhl` of the pair `Vhl/Vhr` (ETSI TS 102 366, table E.1.4 and annex I).
    VerticalHeightFrontLeft => VERTICAL_HEIGHT_FRONT_LEFT_NAME,
    /// The right front vertical height speaker, `Vhr` of the pair `Vhl/Vhr` (ETSI TS 102 366, table E.1.4 and annex I).
    VerticalHeightFrontRight => VERTICAL_HEIGHT_FRONT_RIGHT_NAME,
    /// The center front vertical height speaker, `Vhc` (ETSI TS 102 366, table E.1.4 and annex I).
    VerticalHeightFrontCenter => VERTICAL_HEIGHT_FRONT_CENTER_NAME,
    /// The left vertical height surround speaker, `Lts` of the pair `Lts/Rts` (ETSI TS 102 366, table E.1.4 and annex I).
    VerticalHeightSurroundLeft => VERTICAL_HEIGHT_SURROUND_LEFT_NAME,
    /// The right vertical height surround speaker, `Rts` of the pair `Lts/Rts` (ETSI TS 102 366, table E.1.4 and annex I).
    VerticalHeightSurroundRight => VERTICAL_HEIGHT_SURROUND_RIGHT_NAME,
    /// The second low frequency speaker, `LFE2` (ETSI TS 102 366, table E.1.4).
    LowFrequency2 => LOW_FREQUENCY_2_NAME,
    /// The top side left speaker, `Tsl` of the pair `Tsl/Tsr`, ITU-R BS.2051's `TpSiL` (Dolby TrueHD high-level
    /// bitstream description, section 1.4 and table 11).
    TopSideLeft => TOP_SIDE_LEFT_NAME,
    /// The top side right speaker, `Tsr` of the pair `Tsl/Tsr`, ITU-R BS.2051's `TpSiR` (Dolby TrueHD high-level
    /// bitstream description, section 1.4 and table 11).
    TopSideRight => TOP_SIDE_RIGHT_NAME,
    /// The left screen speaker, `Lsc` of the pair `Lsc/Rsc` (Dolby TrueHD high-level bitstream description, section
    /// 1.4 and table 10).
    ScreenLeft => SCREEN_LEFT_NAME,
    /// The right screen speaker, `Rsc` of the pair `Lsc/Rsc` (Dolby TrueHD high-level bitstream description, section
    /// 1.4 and table 10).
    ScreenRight => SCREEN_RIGHT_NAME,
    /// The bottom front left speaker, `Bfl` of the pair `Bfl/Bfr`, ITU-R BS.2051's `BtFL` (ETSI TS 103 190-2, table
    /// A.27).
    BottomFrontLeft => BOTTOM_FRONT_LEFT_NAME,
    /// The bottom front right speaker, `Bfr` of the pair `Bfl/Bfr`, ITU-R BS.2051's `BtFR` (ETSI TS 103 190-2, table
    /// A.27).
    BottomFrontRight => BOTTOM_FRONT_RIGHT_NAME,
    /// The bottom front center speaker, `Bfc`, ITU-R BS.2051's `BtFC` (ETSI TS 103 190-2, table A.27).
    BottomFrontCenter => BOTTOM_FRONT_CENTER_NAME,
  }
}

#[cfg(test)]
mod tests {
  use super::{ChannelLayout, ChannelPosition, Speaker};
  use crate::Rational;
  use crate::model::Ambisonics;

  impl ChannelPosition {
    /// The position of a named speaker.
    pub(crate) fn named(speaker: Speaker) -> ChannelPosition {
      ChannelPosition {
        speaker: Some(speaker),
        azimuth: None,
        elevation: None,
        ambisonic_component: None,
        unassigned: false,
      }
    }
  }

  impl ChannelLayout {
    /// A stereo pair beside four ambisonic channels of the first order.
    pub(crate) fn sample() -> ChannelLayout {
      let ambisonic = (0..4).map(|component| ChannelPosition {
        ambisonic_component: Some(component),
        ..ChannelPosition::unassigned()
      });
      ChannelLayout {
        channels: [
          ChannelPosition::named(Speaker::FrontLeft),
          ChannelPosition::named(Speaker::FrontRight),
        ]
        .into_iter()
        .chain(ambisonic)
        .collect(),
        ambisonics: Some(Ambisonics::sample()),
      }
    }
  }

  impl ChannelPosition {
    /// A channel without an assigned position.
    fn unassigned() -> ChannelPosition {
      ChannelPosition {
        speaker: None,
        azimuth: None,
        elevation: None,
        ambisonic_component: None,
        unassigned: true,
      }
    }
  }

  #[test]
  fn keeps_each_channel_in_stream_order() {
    let layout = ChannelLayout::sample();
    assert_eq!(layout.channels().len(), 6);
    assert_eq!(layout.channels()[0].speaker().map(Speaker::as_str), Some("front_left"));
    assert!(!layout.channels()[0].is_unassigned());
    assert_eq!(layout.channels()[3].ambisonic_component(), Some(1));
    assert!(layout.ambisonics().is_some());
    let placed = ChannelPosition {
      azimuth: Rational::new(-30, 1),
      elevation: Rational::new(0, 1),
      ..ChannelPosition::unassigned()
    };
    assert_eq!(placed.azimuth(), Rational::new(-30, 1));
    assert_eq!(placed.elevation(), Rational::new(0, 1));
    assert!(placed.is_unassigned());
    assert_eq!(placed.speaker(), None);
  }
}
