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

//! Exact fractions of any width, reduced, on the way from what a file stores to a `Rational` or to an exact value of
//! the details (R24; plan Phase 3, task 10).

mod arithmetic;
mod fraction;
mod text;

pub(crate) use fraction::ExactFraction;

#[cfg(test)]
mod tests;
