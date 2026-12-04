/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! A minimal fixture of every entry with a rule, built from the sources that its rule cites.

mod alternates;
mod audio;
mod containers;
mod table;
mod text;
mod video;

pub use alternates::substream;
pub use audio::{ac3, access_unit, dts_frame, mpeg_audio};
pub use containers::{boxed, tag, transport, wave64};
pub use table::{Fixture, Promise, all, fixture, primary};
