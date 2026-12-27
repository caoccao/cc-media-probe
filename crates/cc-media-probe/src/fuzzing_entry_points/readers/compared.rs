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

//! A script's reads, each on a reader and on its model, and the comparison of what the two gave.

use super::constants::{INVALID, READ, SCRIPT_READ_LENGTH, SHORT};
use crate::fuzzing_entry_points::constants::MISMATCH;
use crate::utilities::ReadError;

/// A model of a reader, which knows whether its reads have moved past the first bit of its bytes.
pub(super) trait Position {
  /// Whether the reads so far have moved past the first bit, taking or passing over at least one bit or byte.
  fn has_moved(&self) -> bool;
}

/// What a script did: its outcome, and whether its reads moved past the first bit of the bytes, as the reader's
/// model counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ran {
  /// The outcome: `read`, `short`, `invalid` or `mismatch`.
  pub(crate) outcome: &'static str,
  /// Whether the reads moved past the first bit.
  pub(crate) moved: bool,
}

/// One read of a script on a reader and on its model, with the read's parameter, its width or count.
pub(super) type Read<Reader, Model> = fn(&mut Reader, &mut Model, u8) -> Compared;

/// A read on a reader and on its model: whether the reader's gave a value, and whether the model gave the same value,
/// or the same failure.
#[derive(Debug)]
pub(super) struct Compared {
  /// The reader's read, without its value.
  read: Result<(), ReadError>,
  /// Whether the model gave what the reader gave.
  agreed: bool,
}

/// The comparison of the reader's `read` with the `model`'s.
pub(super) fn compared<Value: PartialEq>(read: Result<Value, ReadError>, model: Result<Value, ReadError>) -> Compared {
  let agreed = match (&read, model) {
    (Ok(value), Ok(expected)) => *value == expected,
    (Err(error), Err(expected)) => *error == expected,
    _ => false,
  };
  Compared {
    read: read.map(|_| ()),
    agreed,
  }
}

/// Runs each read of `script` with `reader` and `model`, up to the first that fails or on which the two disagree,
/// and gives the outcome, with whether the model moved past the first bit. Each read takes two bytes of the script:
/// the first, modulo the number of `reads`, chooses the read, and the second is its parameter, which a read without
/// one passes over. A last byte without its parameter is no read.
pub(super) fn run<Reader, Model: Position>(
  script: &[u8],
  reads: &[Read<Reader, Model>],
  reader: &mut Reader,
  model: &mut Model,
) -> Ran {
  let outcome = outcome(script, reads, reader, model);
  Ran {
    outcome,
    moved: model.has_moved(),
  }
}

/// The outcome of the reads of `script` with `reader` and `model` (`run`).
fn outcome<Reader, Model>(
  script: &[u8],
  reads: &[Read<Reader, Model>],
  reader: &mut Reader,
  model: &mut Model,
) -> &'static str {
  let (steps, _) = script.as_chunks::<SCRIPT_READ_LENGTH>();
  for [code, parameter] in steps {
    let chosen = usize::from(*code)
      .checked_rem(reads.len())
      .and_then(|choice| reads.get(choice));
    let Some(read) = chosen else {
      continue;
    };
    let compared = read(reader, model, *parameter);
    match (compared.agreed, compared.read) {
      (false, _) => return MISMATCH,
      (true, Ok(())) => {}
      (true, Err(ReadError::Short { .. })) => return SHORT,
      (true, Err(ReadError::Invalid)) => return INVALID,
    }
  }
  READ
}
