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

//! The tests of the H.264 reader: the configuration record, the parameter sets' syntax and the walks of a stream's
//! own data, with the structures that they build.

mod access_units;
mod activation;
mod bitstreams;
mod boundaries;
mod budgets;
mod builders;
mod chroma;
mod delays;
mod deliveries;
mod endings;
mod established;
mod exact;
mod feasibility;
mod interruptions;
mod links;
mod messages;
mod omissions;
mod payloads;
mod placements;
mod provenance;
mod record;
mod regressions;
mod retention;
mod scans;
mod sequence;
mod stand_in;
mod standing;
mod support;
mod waits;
mod walk;
mod work;
