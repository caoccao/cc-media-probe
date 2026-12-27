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

//! The toy format's builders (`docs/design/toy-format.md`, plan Phase 3, task 5): `ToyFile` and `ToyElement`, a toy
//! file as a tree of values, whose first element's offset, lengths and title references `ToyFile::build` computes,
//! each with an override that writes a wrong value on purpose (`test-kit.md` section 5); and the toy codec's units.

mod constants;
mod element;
mod file;
mod layout;
mod modes;
mod units;

pub use element::ToyElement;
pub use file::ToyFile;
pub use modes::{ToyFraming, ToyRepresentation};
pub use units::{toy_parameters_body, toy_setup_body, toy_unit};
