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

//! The coding tools between a sequence parameter set's bit depth and its timing: each branch leaves the fields after
//! them in their place, and each count beyond its range ends the set.

use super::super::tools::{Coding, tools};
use super::builders::{MAIN_TEN, Payload, Shape, bare_sequence, escaped, read};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt, Rbsp};

/// The set that the tests start from: 4:2:0 chroma in units of 128 samples, one sublayer, no video parameter set.
const PLAIN: Coding = Coding {
  format: 1,
  tree: 7,
  layered: false,
  buffers: Some(0),
};

/// A marker after the tools, which a reading that is out of its place does not find.
const MARKER: u32 = 0xa5_5a_c3;

/// How the reading of the tools `written` for `coding` ended, with whether the marker after them lies in its place.
fn passed(coding: &Coding, written: &Payload) -> (Result<bool, Halt>, bool) {
  let mut payload = written.clone();
  payload.bits(24, MARKER.into());
  let bytes = escaped(&[], &payload.trailed());
  let mut rbsp = Rbsp::new(&bytes, Ending::Whole);
  let result = tools(&mut rbsp, coding);
  (result, rbsp.bits::<u32>(24) == Ok(MARKER))
}

/// The parts of the tools, each at its smallest, which a test replaces one of.
#[derive(Clone)]
struct Parts {
  headers: Payload,
  partitions: Payload,
  transforms: Payload,
  filters: Payload,
  references: Payload,
  inter: Payload,
  intra: Payload,
  last: Payload,
}

/// A payload that `write` writes.
fn written(write: impl FnOnce(&mut Payload)) -> Payload {
  let mut payload = Payload::default();
  write(&mut payload);
  payload
}

impl Parts {
  /// The parts of a set that `PLAIN` describes.
  fn plain() -> Self {
    Self {
      headers: written(|part| {
        part.bits(2, 0).bits(4, 4).flag(false).bits(4, 0);
        part.unsigned(4).unsigned(2).unsigned(0);
      }),
      partitions: written(|part| {
        part.unsigned(0).flag(false).unsigned(0).unsigned(0).flag(false);
        part.unsigned(0).unsigned(0).flag(true);
      }),
      transforms: written(|part| {
        part.bits(3, 0).flag(false).flag(true);
        part.signed(0).unsigned(0).unsigned(0).unsigned(0);
      }),
      filters: written(|part| {
        part.bits(6, 0);
      }),
      references: written(|part| {
        part.flag(false).flag(true).unsigned(0);
      }),
      inter: written(|part| {
        part.bits(7, 0).unsigned(0).bits(4, 0).flag(false).unsigned(0);
      }),
      intra: written(|part| {
        part.bits(3, 0).flag(false).bits(2, 0).flag(false).bits(2, 0);
      }),
      last: written(|part| {
        part.bits(4, 0);
      }),
    }
  }

  /// The parts one after another.
  fn joined(&self) -> Payload {
    let parts = [
      &self.headers,
      &self.partitions,
      &self.transforms,
      &self.filters,
      &self.references,
      &self.inter,
      &self.intra,
      &self.last,
    ];
    let mut payload = Payload::default();
    for part in parts {
      payload.append(part);
    }
    payload
  }
}

/// That the tools of `PLAIN` with the change of `change` read to their end.
fn reads(change: impl FnOnce(&mut Parts)) -> Result<bool, Halt> {
  let mut parts = Parts::plain();
  change(&mut parts);
  let (result, placed) = passed(&PLAIN, &parts.joined());
  assert!(placed || result.is_err(), "{result:?}");
  result
}

#[test]
fn reads_the_smallest_tools() {
  assert_eq!(reads(|_| {}), Ok(false));
}

#[test]
fn reads_the_header_bits_and_the_buffers_of_every_sublayer() {
  let result = reads(|parts| {
    parts.headers = written(|part| {
      part.bits(2, 3).bits(4, 12).flag(true).unsigned(3);
      part.bits(2, 1).bits(8, 0x81).bits(2, 2).bits(16, 0x1234);
      part.unsigned(4).unsigned(2).unsigned(0);
    });
  });
  assert_eq!(result, Ok(false));
  let several = Coding {
    buffers: Some(2),
    ..PLAIN
  };
  for every in [false, true] {
    let mut parts = Parts::plain();
    parts.headers = written(|part| {
      part.bits(2, 0).bits(4, 4).flag(false).bits(4, 0).flag(every);
      for _ in 0..if every { 3 } else { 1 } {
        part.unsigned(4).unsigned(2).unsigned(1);
      }
    });
    assert_eq!(passed(&several, &parts.joined()), (Ok(false), true), "{every}");
  }
  // A set that leaves them to its video parameter set states none.
  let mut parts = Parts::plain();
  parts.headers = written(|part| {
    part.bits(2, 0).bits(4, 4).flag(false).bits(4, 0);
  });
  let without = Coding { buffers: None, ..PLAIN };
  assert_eq!(passed(&without, &parts.joined()), (Ok(false), true));
}

#[test]
fn reads_each_tree_of_the_partitions() {
  let result = reads(|parts| {
    parts.partitions = written(|part| {
      part
        .unsigned(1)
        .flag(true)
        .unsigned(1)
        .unsigned(3)
        .unsigned(2)
        .unsigned(1);
      part.flag(true).unsigned(0).unsigned(2).unsigned(1).unsigned(1);
      part.unsigned(0).unsigned(1).unsigned(3).unsigned(2).flag(false);
    });
  });
  assert_eq!(result, Ok(false));
}

#[test]
fn reads_the_transforms_and_each_table_of_the_chroma_quantization() {
  for (joint, same, tables) in [(false, true, 1), (true, true, 1), (false, false, 2), (true, false, 3)] {
    let result = reads(|parts| {
      parts.transforms = written(|part| {
        // Transform skip with its size and prediction, multiple transforms with their two flags, and the secondary one
        part.flag(true).unsigned(3).flag(true).flag(true).bits(2, 1).flag(true);
        part.flag(joint).flag(same);
        for table in 0..tables {
          part.signed(-3).unsigned(table);
          for _ in 0..=table {
            part.unsigned(5).unsigned(2);
          }
        }
      });
      // sps_min_qp_prime_ts stands beside the transform skip.
      parts.intra = written(|part| {
        part
          .bits(3, 0)
          .flag(false)
          .bits(2, 0)
          .flag(false)
          .unsigned(2)
          .bits(2, 0);
      });
    });
    assert_eq!(result, Ok(true), "{joint} {same}");
  }
  let points = |count| {
    reads(|parts| {
      parts.transforms = written(|part| {
        part.bits(3, 0).flag(false).flag(true).signed(0).unsigned(count);
        for _ in 0..=count {
          part.unsigned(0).unsigned(0);
        }
      });
    })
  };
  assert_eq!(points(110), Ok(false));
  assert_eq!(points(111), Err(Halt::Malformed));
}

#[test]
fn reads_the_reference_lists_of_both_directions() {
  // Without weights: an entry's distance is one more than its code, so that each has a sign.
  let result = reads(|parts| {
    parts.references = written(|part| {
      part.flag(true).flag(false);
      part.unsigned(2).unsigned(0).unsigned(2);
      part.unsigned(0).flag(true).unsigned(4).flag(false);
      part.unsigned(1).unsigned(1).unsigned(0).flag(false);
    });
  });
  assert_eq!(result, Ok(false));
  // Beside weighted prediction, an entry after the first of a distance of 0 has none.
  let result = reads(|parts| {
    parts.filters = written(|part| {
      part.bits(3, 0).flag(true).flag(false).flag(false);
    });
    parts.references = written(|part| {
      part.flag(false).flag(true).unsigned(1).unsigned(3);
      part.unsigned(0).flag(true).unsigned(0).unsigned(2).flag(true);
    });
  });
  assert_eq!(result, Ok(false));
}

#[test]
fn reads_long_term_and_inter_layer_references() {
  let layered = Coding { layered: true, ..PLAIN };
  for in_header in [false, true] {
    let mut parts = Parts::plain();
    parts.filters = written(|part| {
      // sps_long_term_ref_pics_flag, then sps_inter_layer_prediction_enabled_flag
      part.bits(5, 0).flag(true).flag(true);
    });
    parts.references = written(|part| {
      part.flag(false).flag(true).unsigned(1).unsigned(3).flag(in_header);
      // One of another layer, a short-term one, and a long-term one of 4 + 4 bits
      part.flag(true).unsigned(1);
      part.flag(false).flag(true).unsigned(0).flag(true);
      part.flag(false).flag(false);
      if !in_header {
        part.bits(8, 0x7f);
      }
    });
    assert_eq!(passed(&layered, &parts.joined()), (Ok(false), true), "{in_header}");
  }
}

#[test]
fn a_direction_has_at_most_sixty_four_lists() {
  let lists = |count| {
    reads(|parts| {
      parts.references = written(|part| {
        part.flag(false).flag(true).unsigned(count);
        for _ in 0..count {
          part.unsigned(0);
        }
      });
    })
  };
  assert_eq!(lists(64), Ok(false));
  assert_eq!(lists(65), Err(Halt::Malformed));
}

#[test]
fn reads_every_tool_of_inter_prediction() {
  // The merging candidates decide whether the two fields of the geometric partitions follow.
  for (fewer, partitions) in [(0, true), (3, true), (4, true), (5, false)] {
    let result = reads(|parts| {
      parts.inter = written(|part| {
        part.flag(true).flag(true).flag(true).flag(true).flag(true).flag(true);
        part.flag(true).flag(true).flag(false).flag(true).flag(true);
        part
          .unsigned(fewer)
          .flag(true)
          .flag(true)
          .unsigned(1)
          .flag(true)
          .flag(true)
          .flag(true)
          .flag(false);
        part.bits(2, 3);
        if partitions {
          part.flag(true);
          if fewer < 4 {
            part.unsigned(1);
          }
        }
        part.unsigned(2);
      });
    });
    assert_eq!(result, Ok(false), "{fewer}");
  }
  let beyond = reads(|parts| {
    parts.inter = written(|part| {
      part.bits(7, 0).unsigned(6).bits(4, 0).unsigned(0);
    });
  });
  assert_eq!(beyond, Err(Halt::Malformed));
}

#[test]
fn reads_the_palette_the_block_copy_and_the_luma_filter() {
  let result = reads(|parts| {
    parts.intra = written(|part| {
      part.bits(3, 7).flag(true).bits(2, 3).flag(true).unsigned(4);
      part.flag(true).unsigned(2).flag(true).bits(2, 1).signed(-5);
      part.signed(1).unsigned(100).signed(2).unsigned(200);
    });
  });
  assert_eq!(result, Ok(false));
}

#[test]
fn the_adaptive_color_transform_is_read_for_full_chroma_without_the_largest_transform() {
  // sps_act_enabled_flag stands in units of 32 samples, and in larger ones without the transform of 64.
  for (tree, large, read) in [(5, None, true), (7, Some(false), true), (7, Some(true), false)] {
    let coding = Coding {
      format: 3,
      tree,
      ..PLAIN
    };
    let mut parts = Parts::plain();
    parts.partitions = written(|part| {
      part
        .unsigned(0)
        .flag(false)
        .unsigned(0)
        .unsigned(0)
        .flag(false)
        .unsigned(0)
        .unsigned(0);
      if let Some(large) = large {
        part.flag(large);
      }
    });
    parts.transforms = written(|part| {
      part.bits(2, 0).flag(true).flag(false).flag(true);
      part.signed(0).unsigned(0).unsigned(0).unsigned(0);
    });
    parts.intra = written(|part| {
      part.bits(3, 0).flag(false).flag(false);
      if read {
        part.flag(true);
      }
      part.bits(2, 0);
    });
    parts.last = written(|part| {
      // The explicit lists, the flag of the secondary transform's, and the two of the other color space
      part.flag(true).flag(true);
      if read {
        part.flag(true).flag(false);
      }
      part.bits(2, 1).flag(false);
    });
    assert_eq!(passed(&coding, &parts.joined()), (Ok(false), true), "{tree} {large:?}");
  }
}

#[test]
fn reads_at_most_three_virtual_boundaries_along_each_axis() {
  let boundaries = |vertical: u32, horizontal: u32| {
    reads(|parts| {
      parts.last = written(|part| {
        part.bits(3, 0).flag(true).flag(true);
        for count in [vertical, horizontal] {
          part.unsigned(count);
          for place in 0..count {
            part.unsigned(place);
          }
        }
      });
    })
  };
  assert_eq!(boundaries(3, 1), Ok(false));
  assert_eq!(boundaries(0, 3), Ok(false));
  assert_eq!(boundaries(4, 0), Err(Halt::Malformed));
  assert_eq!(boundaries(0, 4), Err(Halt::Malformed));
}

#[test]
fn every_chroma_format_and_tree_leaves_the_fields_after_the_tools_in_their_place() {
  for format in 0..=3 {
    for tree in 0..=3 {
      for (video, sublayers) in [(0, 0), (1, 0), (0, 3), (5, 6)] {
        let shape = Shape {
          video,
          sublayers,
          format,
          tree,
          ..MAIN_TEN
        };
        let (set, result) = read(&bare_sequence(shape));
        assert_eq!(result, Ok(()), "{format} {tree} {video} {sublayers}");
        assert_eq!(set.extension_flag, Some(false));
      }
    }
  }
}
