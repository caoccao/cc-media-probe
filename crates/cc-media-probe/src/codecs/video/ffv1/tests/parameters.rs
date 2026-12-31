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

//! RFC 9043, sections 4.1 to 4.4: FFV1's parameters, their versions, their rules, their CRC and their mapping.

use super::super::{Ffv1Header, Format};
use super::support::{Parameters, codes, details};
use crate::Limits;
use crate::codecs::reading::{read, unstated, verify};
use crate::codecs::{Assembled, Framing};
use crate::details::SharedDetails;
use crate::model::{ChromaFormat, ChromaSubsampling};

fn record(parameters: &Parameters) -> (Assembled<Ffv1Header, ()>, crate::codecs::reading::Mapped) {
  read::<Ffv1Header>(Format::ConfigurationRecord, &parameters.record_bytes())
}

fn frame(parameters: &Parameters) -> (Assembled<Ffv1Header, ()>, crate::codecs::reading::Mapped) {
  read::<Ffv1Header>(Format::Frame, &parameters.frame_bytes(8))
}

#[test]
fn the_exponents_of_four_four_zero_give_the_same_factors_as_vp9() {
  let (_, mapped) = record(&Parameters {
    log2_subsamples: (0, 1),
    ..Parameters::record()
  });
  assert_eq!(
    mapped.video.chroma_format,
    Some(ChromaFormat::Other(ChromaSubsampling::of_factors(1, 2)))
  );
  let stored = details(&mapped);
  assert_eq!(stored.log2_horizontal_chroma_subsample(), Some(0));
  assert_eq!(stored.log2_vertical_chroma_subsample(), Some(1));
}

#[test]
fn the_charge_is_the_size_of_the_header_state() {
  assert_eq!(
    size_of::<Ffv1Header>(),
    <Ffv1Header as crate::codecs::reading::Fields>::CHARGE
  );
}

#[test]
fn the_fixtures_are_the_tests_encoding() {
  let fixture = |name: &str| {
    let fixture = cc_media_probe_testkit::fixture::Fixture::load(name).unwrap();
    fixture.seeds().into_iter().next().unwrap().bytes.to_vec()
  };
  assert_eq!(
    fixture("ffv1/configuration-record"),
    Parameters::record().record_bytes()
  );
  assert_eq!(fixture("ffv1/frame"), Parameters::frame().frame_bytes(8));
}

#[test]
fn a_configuration_record_gives_its_depth_and_format() {
  let mapped = verify::<Ffv1Header>(Format::ConfigurationRecord, "ffv1/configuration-record");
  assert_eq!(
    (mapped.video.bit_depth, mapped.video.chroma_format.clone()),
    (Some(8), Some(ChromaFormat::Chroma420))
  );
  assert_eq!(
    (mapped.video.embedded_alpha, mapped.video.coded_size),
    (Some(false), None)
  );
  let details = details(&mapped);
  assert_eq!(
    (details.keyframe(), details.version(), details.micro_version()),
    (None, Some(3), Some(4))
  );
  assert_eq!(
    (
      details.coder_type(),
      details.colorspace_type(),
      details.bits_per_raw_sample()
    ),
    (Some(1), Some(0), Some(8))
  );
  assert_eq!(
    (
      details.horizontal_slices_minus_one(),
      details.vertical_slices_minus_one(),
      details.quantization_table_set_count()
    ),
    (Some(1), Some(1), Some(1))
  );
  assert_eq!((details.error_correction(), details.intra()), (Some(1), Some(0)));
  assert!(details.crc_parity().is_some());
}

#[test]
fn a_key_frame_gives_its_parameters() {
  let mapped = verify::<Ffv1Header>(Format::Frame, "ffv1/frame");
  assert_eq!(
    (mapped.video.bit_depth, mapped.video.chroma_format.clone()),
    (Some(10), Some(ChromaFormat::Chroma422))
  );
  assert_eq!(mapped.video.embedded_alpha, Some(true));
  let details = details(&mapped);
  assert_eq!(
    (details.keyframe(), details.version(), details.micro_version()),
    (Some(true), Some(1), None)
  );
  assert_eq!(
    (details.quantization_table_set_count(), details.crc_parity()),
    (None, None)
  );
}

#[test]
fn a_damaged_record_is_malformed_with_its_fields() {
  let mut bytes = Parameters::record().record_bytes();
  let last = bytes.len().checked_sub(1).unwrap();
  bytes[last] ^= 1;
  let (ending, mapped) = read::<Ffv1Header>(Format::ConfigurationRecord, &bytes);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!((details(&mapped).intra(), mapped.video.bit_depth), (Some(0), None));
  // A record too short for its parity is malformed, and an empty packet holds no field.
  let (ending, _) = read::<Ffv1Header>(Format::ConfigurationRecord, &bytes[..3]);
  assert_eq!(ending, Assembled::Malformed);
  let (ending, _) = read::<Ffv1Header>(Format::ConfigurationRecord, &[]);
  assert!(
    matches!(ending, Assembled::Ended { attempted: false, .. }),
    "{ending:?}"
  );
}

#[test]
fn each_representation_holds_its_own_versions() {
  for (version, record_ending, frame_ending) in [
    (0, Assembled::Malformed, None),
    (1, Assembled::Malformed, None),
    (2, Assembled::UnsupportedVersion, Some(Assembled::UnsupportedVersion)),
    (3, Assembled::Parsed(Ffv1Header::default()), Some(Assembled::Malformed)),
    (4, Assembled::UnsupportedVersion, Some(Assembled::UnsupportedVersion)),
  ] {
    let parameters = Parameters {
      version,
      ..Parameters::record()
    };
    let (ending, mapped) = record(&parameters);
    if record_ending == Assembled::Parsed(Ffv1Header::default()) {
      assert!(matches!(ending, Assembled::Parsed(_)), "{version} {ending:?}");
    } else {
      assert_eq!(ending, record_ending, "{version}");
      assert_eq!(
        (details(&mapped).version(), details(&mapped).coder_type()),
        (Some(u32::try_from(version).unwrap()), None)
      );
    }
    let (ending, _) = frame(&Parameters {
      version,
      ..Parameters::frame()
    });
    match frame_ending {
      Some(expected) => assert_eq!(ending, expected, "{version}"),
      None => assert!(matches!(ending, Assembled::Parsed(_)), "{version} {ending:?}"),
    }
  }
  for micro_version in [0, 3] {
    let (ending, mapped) = record(&Parameters {
      micro_version,
      ..Parameters::record()
    });
    assert_eq!(ending, Assembled::UnsupportedVersion);
    assert_eq!(
      (details(&mapped).micro_version(), details(&mapped).coder_type()),
      (Some(u32::try_from(micro_version).unwrap()), None)
    );
    assert_eq!(codes(&mapped), ["codec.configuration_version_unsupported"]);
  }
}

#[test]
fn a_frame_that_is_not_a_key_frame_holds_no_parameters() {
  let mut encoder = super::encoder::Encoder::new();
  let mut keyframe = 128;
  encoder.bit(&mut keyframe, false);
  let bytes = [encoder.finish(), vec![0x5a; 8]].concat();
  let (ending, mapped) = read::<Ffv1Header>(Format::Frame, &bytes);
  assert!(matches!(ending, Assembled::Ended { fields: false, .. }), "{ending:?}");
  assert_eq!(details(&mapped).keyframe(), None);
  let stream =
    crate::codecs::reading::deliver::<Ffv1Header>(Format::Frame, Framing::Stream, &bytes, &[&bytes], &Limits::new());
  assert_eq!(stream, Assembled::Malformed);
}

#[test]
fn quantization_tables_and_sets_are_held_to_their_bounds() {
  for sets in [
    vec![[vec![0, 2, 124], vec![127], vec![127], vec![127], vec![127]]],
    vec![[vec![0; 128], vec![0; 128], vec![0; 128], vec![127], vec![127]]],
  ] {
    let (ending, _) = record(&Parameters {
      states: vec![None; sets.len()],
      sets,
      ..Parameters::record()
    });
    assert_eq!(ending, Assembled::Malformed);
  }
  for count in [0, 9] {
    let set = [vec![127], vec![127], vec![127], vec![127], vec![127]];
    let parameters = Parameters {
      sets: vec![set; count],
      states: vec![None; count],
      ..Parameters::record()
    };
    let (ending, mapped) = record(&parameters);
    assert_eq!(ending, Assembled::Malformed, "{count}");
    assert_eq!(
      details(&mapped).quantization_table_set_count(),
      Some(u32::try_from(count).unwrap())
    );
  }
  // Coded initial states are decoded, a context of each state index.
  let (ending, _) = record(&Parameters {
    states: vec![Some(vec![1; 8 * 32])],
    ..Parameters::record()
  });
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
}

#[test]
fn a_custom_table_is_held_to_a_byte_of_states() {
  let mut deltas = vec![0; 255];
  deltas[100] = 5;
  let (ending, mapped) = record(&Parameters {
    coder_type: 2,
    deltas: deltas.clone(),
    ..Parameters::record()
  });
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(details(&mapped).coder_type(), Some(2));
  deltas[200] = 100;
  let (ending, _) = record(&Parameters {
    coder_type: 2,
    deltas,
    ..Parameters::record()
  });
  assert_eq!(ending, Assembled::Malformed);
}

#[test]
fn the_mapping_of_each_color_space_and_its_warnings() {
  let (_, mapped) = record(&Parameters {
    chroma_planes: false,
    ..Parameters::record()
  });
  assert_eq!(mapped.video.chroma_format, Some(ChromaFormat::Monochrome));
  let (_, mapped) = record(&Parameters {
    colorspace_type: 1,
    log2_subsamples: (0, 0),
    ..Parameters::record()
  });
  assert_eq!(mapped.video.chroma_format, Some(ChromaFormat::Chroma444));
  let (_, mapped) = record(&Parameters {
    log2_subsamples: (2, 2),
    ..Parameters::record()
  });
  assert_eq!(
    mapped.video.chroma_format,
    Some(ChromaFormat::Other(ChromaSubsampling::of_factors(4, 4)))
  );
  let (_, mapped) = record(&Parameters {
    colorspace_type: 1,
    bits_per_raw_sample: 0,
    coder_type: 3,
    deltas: vec![0; 255],
    error_correction: 2,
    ..Parameters::record()
  });
  assert_eq!(
    codes(&mapped),
    [
      "ffv1.coder_type",
      "ffv1.reserved",
      "ffv1.bits_per_raw_sample",
      "ffv1.subsampling"
    ]
  );
  assert_eq!(
    (mapped.video.bit_depth, mapped.video.chroma_format.as_ref()),
    (Some(8), None)
  );
  let (_, mapped) = record(&Parameters {
    colorspace_type: 2,
    ..Parameters::record()
  });
  assert_eq!(codes(&mapped), ["ffv1.colorspace_type"]);
  // Version 0 states no bits, which are 8.
  let (_, mapped) = frame(&Parameters {
    version: 0,
    ..Parameters::frame()
  });
  assert_eq!(
    (mapped.video.bit_depth, details(&mapped).bits_per_raw_sample()),
    (Some(8), None)
  );
}

#[test]
fn a_record_whose_length_comes_late_ends_alike_however_delivered() {
  let bytes = Parameters::record().record_bytes();
  let (whole, _) = read::<Ffv1Header>(Format::ConfigurationRecord, &bytes);
  for split in 0..=bytes.len() {
    let (late, _) = unstated::<Ffv1Header>(
      Format::ConfigurationRecord,
      &[&bytes[..split], &bytes[split..]],
      &Limits::new(),
    );
    assert_eq!(late.as_ref(), Some(&whole), "{split}");
  }
}

#[test]
fn a_subsampling_factor_beyond_the_exact_range_gives_no_chroma_format() {
  // The review of revision 208: a factor of 2^52 is a report's number, while one of 2^53 lies beyond 2^53 - 1, and one
  // of 2^64 beyond any, so both give no chroma format and warn (R24).
  let (_, mapped) = record(&Parameters {
    log2_subsamples: (52, 0),
    ..Parameters::record()
  });
  assert_eq!(
    mapped.video.chroma_format,
    Some(ChromaFormat::Other(ChromaSubsampling::of_factors(1 << 52, 1)))
  );
  for exponent in [53, 64] {
    let (_, mapped) = record(&Parameters {
      log2_subsamples: (0, exponent),
      ..Parameters::record()
    });
    assert_eq!(mapped.video.chroma_format, None, "{exponent}");
    assert_eq!(codes(&mapped), ["ffv1.subsampling_factor"], "{exponent}");
  }
}

#[test]
fn the_details_keep_each_subsampling_factor_beyond_the_exact_range_exactly() {
  // The maintainer's choice at the review of revision 209: R24 keeps a factor beyond 2^53 - 1 as an exact value of the
  // field `chroma_format.vertical` or `chroma_format.horizontal`, whose input is the log2 field, up to the 10,000 digits of 2^33219; beyond them the
  // stored exponent alone stands.
  for (exponent, digits) in [
    (53, Some("9007199254740992")),
    (64, Some("18446744073709551616")),
    (33_220, None),
  ] {
    let (_, mapped) = record(&Parameters {
      log2_subsamples: (0, exponent),
      ..Parameters::record()
    });
    let exact = details(&mapped).exact_values();
    match digits {
      Some(digits) => {
        let [value] = exact else { panic!("{exact:?}") };
        assert_eq!(
          (value.field(), value.numerator(), value.denominator()),
          ("chroma_format.vertical", digits, None)
        );
        assert_eq!(
          value
            .inputs()
            .iter()
            .map(|input| (input.name(), input.value()))
            .collect::<Vec<_>>(),
          [("log2_vertical_chroma_subsample", exponent.to_string().as_str())]
        );
      }
      None => assert!(exact.is_empty(), "{exact:?}"),
    }
  }
  let (_, mapped) = record(&Parameters {
    log2_subsamples: (33_219, 0),
    ..Parameters::record()
  });
  let [value] = details(&mapped).exact_values() else {
    panic!()
  };
  assert_eq!(
    (value.field(), value.numerator().len()),
    ("chroma_format.horizontal", 10_000)
  );
}

#[test]
fn a_factor_beyond_the_exact_range_is_judged_without_the_other() {
  // The review of revision 212: a vertical exponent past 32 bits stops the record malformed after the horizontal one,
  // whose factor beyond the range warns and stands exactly, or past 10,000 digits as its exponent alone.
  for (exponent, kept) in [(53, true), (33_220, false)] {
    let (ending, mapped) = record(&Parameters {
      log2_subsamples: (exponent, 1 << 32),
      ..Parameters::record()
    });
    assert_eq!(ending, Assembled::Malformed, "{exponent}");
    let details = details(&mapped);
    assert_eq!(
      (
        details.log2_horizontal_chroma_subsample(),
        details.log2_vertical_chroma_subsample()
      ),
      (Some(u32::try_from(exponent).unwrap()), None)
    );
    let fields: Vec<_> = details
      .exact_values()
      .iter()
      .map(crate::details::ExactValue::field)
      .collect();
    assert_eq!(
      fields,
      if kept { vec!["chroma_format.horizontal"] } else { vec![] },
      "{exponent}"
    );
    assert_eq!(codes(&mapped), ["ffv1.subsampling_factor"], "{exponent}");
  }
}

#[test]
fn a_record_too_short_for_its_parity_is_malformed_before_any_byte_is_read() {
  // The review of revision 209: a record of 3 bytes cannot hold its 4 bytes of parity.
  let limits = Limits::new().with_work_units(1);
  let (ending, _) =
    crate::codecs::reading::unstated::<Ffv1Header>(Format::ConfigurationRecord, &[&[0x10, 0x20, 0x30]], &limits);
  assert_eq!(ending, Some(Assembled::Malformed));
}
