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

//! ETSI TS 102 114 V1.6.1, sections 5.4.2 and 6.1: the core frame header, what its extension audio gives, its codes
//! that the document calls invalid, and its incompatible revisions.

use super::super::Format;
use super::support::{Core, codes, details, packet, speakers};
use crate::Rational;
use crate::codecs::Assembled;
use crate::model::Speaker::{BackCenter, FrontCenter, FrontLeft, FrontRight, LowFrequency, SideLeft, SideRight};

#[test]
fn extension_audio_changes_the_core_channels_and_rate() {
  // XCH adds the center surround channel to 5.1 (section 6.1).
  let (ending, mapped) = packet(Format::Frames, &Core::surround().extended(0).frame());
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(mapped.audio.channel_count, Some(7));
  assert_eq!(
    speakers(&mapped),
    [
      FrontCenter,
      FrontLeft,
      FrontRight,
      SideLeft,
      SideRight,
      LowFrequency,
      BackCenter
    ]
  );
  assert_eq!(mapped.audio.sample_rate, Rational::new(48_000, 1));
  let profile = mapped.audio.profile.as_ref().unwrap();
  assert_eq!((profile.name(), profile.code()), (Some("Core+XCH"), None));
  // An arrangement that has a surround at the back already keeps the count and gives no positions.
  let back = Core {
    arrangement: 7,
    ..Core::surround()
  }
  .extended(0);
  let (_, mapped) = packet(Format::Frames, &back.frame());
  assert_eq!(mapped.audio.channel_count, Some(6));
  assert_eq!(mapped.audio.channel_layout, None);
  // X96 doubles 48 kHz and 44.1 kHz, and gives no rate for another.
  for (frequency, expected) in [(13, Some(96_000)), (8, Some(88_200)), (3, None)] {
    let core = Core {
      frequency,
      ..Core::surround()
    }
    .extended(2);
    let (_, mapped) = packet(Format::Frames, &core.frame());
    assert_eq!(
      mapped.audio.sample_rate,
      expected.and_then(|hertz| Rational::new(hertz, 1)),
      "{frequency}"
    );
    assert_eq!(mapped.audio.channel_count, Some(6));
    assert_eq!(mapped.audio.profile.as_ref().unwrap().name(), Some("Core+X96"));
  }
  // XXCH's channels lie behind the audio data, so none is given; the rate stays.
  let (_, mapped) = packet(Format::Frames, &Core::surround().extended(6).frame());
  assert_eq!(mapped.audio.channel_count, None);
  assert_eq!(mapped.audio.sample_rate, Rational::new(48_000, 1));
  assert_eq!(mapped.audio.profile.as_ref().unwrap().name(), Some("Core+XXCH"));
  assert_eq!(codes(&mapped), Vec::<&str>::new());
  // A reserved extension gives neither and warns; without `EXT_AUDIO`, `EXT_AUDIO_ID` means nothing.
  let (_, mapped) = packet(Format::Frames, &Core::surround().extended(3).frame());
  assert_eq!(codes(&mapped), ["dts.extension_audio"]);
  assert_eq!((mapped.audio.channel_count, mapped.audio.sample_rate), (None, None));
  assert_eq!(mapped.audio.profile, None);
  let quiet = Core {
    extension: 3,
    ..Core::surround()
  };
  let (_, mapped) = packet(Format::Frames, &quiet.frame());
  assert_eq!(codes(&mapped), Vec::<&str>::new());
  assert_eq!(mapped.audio.channel_count, Some(6));
}

#[test]
fn each_arrangement_gives_its_channels() {
  for (arrangement, count, placed) in [
    (0, 1, true),
    (1, 2, false),
    (2, 2, true),
    (3, 2, false),
    (4, 2, true),
    (5, 3, true),
    (6, 3, true),
    (7, 4, true),
    (8, 4, true),
    (10, 6, true),
    (11, 6, true),
    (12, 6, true),
    (13, 7, true),
    (14, 8, false),
    (15, 8, true),
  ] {
    let core = Core {
      arrangement,
      effects: 0,
      ..Core::surround()
    };
    let (_, mapped) = packet(Format::Frames, &core.frame());
    assert_eq!(mapped.audio.channel_count, Some(count), "{arrangement}");
    assert_eq!(mapped.audio.channel_layout.is_some(), placed, "{arrangement}");
  }
  // A user-defined arrangement gives no channels, and neither does an invalid `LFF`, which warns.
  let user = Core {
    arrangement: 16,
    ..Core::surround()
  };
  let (_, mapped) = packet(Format::Frames, &user.frame());
  assert_eq!(mapped.audio.channel_count, None);
  assert_eq!(codes(&mapped), Vec::<&str>::new());
  let invalid = Core {
    effects: 3,
    ..Core::surround()
  };
  let (_, mapped) = packet(Format::Frames, &invalid.frame());
  assert_eq!(mapped.audio.channel_count, None);
  assert_eq!(codes(&mapped), ["dts.low_frequency_effects"]);
}

#[test]
fn a_normal_frame_has_the_sample_blocks_of_its_window_sizes() {
  // A normal frame's `NBLKS` gives a window of 4,096, 2,048, 1,024, 512 or 256 samples per channel; a termination
  // frame's may take any value from 5 (section 5.4.2; the fourth review of plan Phase 4, task 5, part 5c).
  for blocks in 0..128 {
    let normal = Core {
      blocks,
      ..Core::surround()
    };
    let (ending, mapped) = packet(Format::Frames, &normal.frame());
    assert!(matches!(ending, Assembled::Parsed(_)), "{blocks}");
    let warned = ![7, 15, 31, 63, 127].contains(&blocks);
    assert_eq!(codes(&mapped) == ["dts.sample_blocks"], warned, "{blocks}");
    let termination = Core {
      frame_type: 0,
      deficit: 12,
      blocks,
      ..Core::surround()
    };
    let (_, mapped) = packet(Format::Frames, &termination.frame());
    assert_eq!(codes(&mapped) == ["dts.sample_blocks"], blocks < 5, "{blocks}");
    assert_eq!(codes(&mapped).is_empty(), blocks >= 5, "{blocks}");
  }
}

#[test]
fn invalid_codes_warn_and_keep_the_header() {
  for (core, code) in [
    (
      Core {
        frequency: 4,
        ..Core::surround()
      },
      "dts.sample_frequency",
    ),
    (
      Core {
        rate: 30,
        ..Core::surround()
      },
      "dts.transmission_rate",
    ),
    (
      Core {
        blocks: 4,
        ..Core::surround()
      },
      "dts.sample_blocks",
    ),
    (
      Core {
        deficit: 30,
        ..Core::surround()
      },
      "dts.deficit_sample_count",
    ),
    (
      Core {
        frame_type: 0,
        ..Core::surround()
      },
      "dts.deficit_sample_count",
    ),
    (
      Core {
        fixed: 1,
        ..Core::surround()
      },
      "dts.reserved",
    ),
    (
      Core {
        resolution: 4,
        ..Core::surround()
      },
      "dts.source_resolution",
    ),
  ] {
    let (ending, mapped) = packet(Format::Frames, &core.frame());
    assert!(matches!(ending, Assembled::Parsed(_)), "{code}");
    assert_eq!(codes(&mapped), [code]);
  }
  // A termination frame, an open rate, a rate of the table and the header's check, which no decoder tests, are valid.
  for core in [
    Core {
      frame_type: 0,
      deficit: 12,
      ..Core::surround()
    },
    Core {
      rate: 24,
      ..Core::surround()
    },
    Core {
      crc: Some(0xbeef),
      ..Core::surround()
    },
  ] {
    let (ending, mapped) = packet(Format::Frames, &core.frame());
    assert!(matches!(ending, Assembled::Parsed(_)));
    assert_eq!(codes(&mapped), Vec::<&str>::new());
  }
  let (_, mapped) = packet(
    Format::Frames,
    &Core {
      crc: Some(0xbeef),
      ..Core::surround()
    }
    .frame(),
  );
  assert_eq!(details(&mapped).header_crc(), Some(0xbeef));
  // An invalid sampling frequency gives no rate.
  let (_, mapped) = packet(
    Format::Frames,
    &Core {
      frequency: 15,
      ..Core::surround()
    }
    .frame(),
  );
  assert_eq!(mapped.audio.sample_rate, None);
}

#[test]
fn an_incompatible_revision_is_an_unsupported_version() {
  // `VERNUM` 8 to 15 names a revision incompatible with the present document (table 5-16): the header stops there,
  // keeping it and the fields before it.
  for revision in [8, 15] {
    let core = Core {
      revision,
      ..Core::surround()
    };
    let (ending, mapped) = packet(Format::Frames, &core.frame());
    assert_eq!(ending, Assembled::UnsupportedVersion);
    let fields = details(&mapped);
    assert_eq!(fields.encoder_software_revision(), Some(revision.try_into().unwrap()));
    assert_eq!(fields.multirate_interpolator(), Some(false));
    assert_eq!(fields.copy_history(), None);
    assert_eq!(mapped.audio.channel_count, None);
  }
  // Revisions 0 to 6 are compatible.
  let (ending, _) = packet(
    Format::Frames,
    &Core {
      revision: 6,
      ..Core::surround()
    }
    .frame(),
  );
  assert!(matches!(ending, Assembled::Parsed(_)));
}

#[test]
fn a_frame_size_below_95_is_malformed_at_it() {
  let core = Core {
    size: 94,
    ..Core::surround()
  };
  let mut bytes = core.header();
  bytes.resize(95, 0);
  let (ending, mapped) = packet(Format::Frames, &bytes);
  assert_eq!(ending, Assembled::Malformed);
  let fields = details(&mapped);
  assert_eq!(fields.frame_size(), Some(94));
  assert_eq!(fields.channel_arrangement(), None);
}

#[test]
fn a_frame_opens_with_a_synchronization_word() {
  for first in [
    [0x7f, 0xfe, 0x80, 0x00],
    [0x64, 0x58, 0x20, 0x24],
    [0x00, 0x00, 0x00, 0x00],
  ] {
    let mut bytes = Core::surround().frame();
    bytes[..4].copy_from_slice(&first);
    let (ending, mapped) = packet(Format::Frames, &bytes);
    assert_eq!(ending, Assembled::Malformed, "{first:?}");
    assert_eq!(details(&mapped).frame_type(), None);
  }
}
