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

//! `Lacking`, what the typed details of a report say that it lacks for a reason which it does not give, of which
//! `omissions` counts the fewest.

/// What the typed details of a report say that discovery or the timing lacks for a reason that the completeness neither
/// keeps nor gives first, and whose cause they leave open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Lacking {
  /// The streams that lack an identity, each for a reason that names it: damage or a limit of the storage.
  pub(crate) streams: usize,
  /// Those that store one with a value that it cannot have, each for a reason of damage which names it.
  pub(crate) damaged: usize,
  /// Those whose protection an unread structure left open, each for a reason of that kind which names it.
  pub(crate) unread: usize,
  /// What else is missing, each for a reason that names no stream.
  pub(crate) beyond: Vec<Missing>,
  /// Whether the timing lacks a quantity, for a reason of its own which names a limit of the storage.
  pub(crate) timing: bool,
}

/// What kept something from a report, as far as what is missing tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Missing {
  /// Damage alone.
  ByDamage,
  /// A limit of the storage alone.
  ByStorage,
  /// Either of these.
  ByEither,
  /// Whatever takes a part of the input.
  Open,
}
