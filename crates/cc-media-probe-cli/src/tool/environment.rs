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

//! `Environment`, what a run reads and writes: the prober, standard input and the two outputs.

use std::io::{Read, Write};

use cc_media_probe::Prober;

/// What a run reads and writes. The process gives the default prober and its own streams; a test gives a prober
/// that knows the toy format and outputs that fail or record.
pub(crate) struct Environment<'run> {
  /// The prober of every input, with the library's default options in the process (`cli.md` section 6.2).
  pub(crate) prober: &'run Prober,
  /// Standard input, which the input `-` names once.
  pub(crate) standard_input: &'run mut dyn Read,
  /// Standard output, which carries the results and nothing else.
  pub(crate) output: &'run mut dyn Write,
  /// Standard error, which carries the messages; a failure to write it changes nothing (`cli.md` section 9).
  pub(crate) errors: &'run mut dyn Write,
}
