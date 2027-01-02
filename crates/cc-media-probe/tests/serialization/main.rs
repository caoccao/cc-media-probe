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

//! The serialization tests of plan section 8.8 for the forms of the report model and its three root records that
//! stand alone (`json-output.md`), read from JSON documents and written back with `serde_json`.

#[cfg(test)]
mod ac3;
#[cfg(test)]
mod ac3_versions;
#[cfg(test)]
mod ac4;
#[cfg(test)]
mod activity_counters;
#[cfg(test)]
mod activity_usage;
#[cfg(test)]
mod agreements;
#[cfg(test)]
mod av1;
#[cfg(test)]
mod bytes_read;
#[cfg(test)]
mod candidate_order;
#[cfg(test)]
mod companion_bounds;
#[cfg(test)]
mod companion_choices;
#[cfg(test)]
mod companion_courses;
mod companion_endings;
#[cfg(test)]
mod companion_evidence;
#[cfg(test)]
mod companion_failures;
#[cfg(test)]
mod companion_identities;
#[cfg(test)]
mod companion_lookup;
#[cfg(test)]
mod companion_needs;
#[cfg(test)]
mod companion_omissions;
#[cfg(feature = "serde")]
mod companion_openings;
#[cfg(test)]
mod companion_order;
#[cfg(test)]
mod companion_references;
#[cfg(test)]
mod companion_refusals;
#[cfg(test)]
mod companion_shortfalls;
#[cfg(test)]
mod companion_sources;
#[cfg(test)]
mod consistency;
#[cfg(test)]
mod data_enums;
#[cfg(test)]
mod declared_lengths;
#[cfg(test)]
mod detail_values;
#[cfg(test)]
mod detection_stops;
#[cfg(test)]
mod detections;
#[cfg(test)]
mod document_formats;
#[cfg(test)]
mod document_inputs;
#[cfg(test)]
mod document_outcomes;
#[cfg(test)]
mod document_versions;
#[cfg(test)]
mod document_writer;
#[cfg(test)]
mod documents;
#[cfg(test)]
mod dts;
#[cfg(test)]
mod dts_sizes;
#[cfg(test)]
mod dv;
#[cfg(test)]
mod dv_frames;
#[cfg(test)]
mod endings;
#[cfg(test)]
mod entity_rules;
#[cfg(test)]
mod ffv1;
#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod given;
#[cfg(test)]
mod h264;
#[cfg(test)]
mod h264_activation;
#[cfg(test)]
mod h264_versions;
#[cfg(test)]
mod h265;
#[cfg(test)]
mod h265_activation;
#[cfg(test)]
mod h265_record;
#[cfg(test)]
mod h266;
#[cfg(test)]
mod header_evidence;
#[cfg(test)]
mod identities;
#[cfg(test)]
mod integer_widths;
#[cfg(test)]
mod later_codec_headers;
#[cfg(test)]
mod later_formats;
#[cfg(test)]
mod later_headers;
#[cfg(test)]
mod later_values;
#[cfg(test)]
mod limit_scopes;
#[cfg(test)]
mod lookup_counters;
#[cfg(test)]
mod lookup_courses;
#[cfg(test)]
mod lost_headers;
#[cfg(test)]
mod missing_streams;
#[cfg(test)]
mod mixed_headers;
#[cfg(test)]
mod model_checks;
#[cfg(test)]
mod model_records;
#[cfg(test)]
mod motion_jpeg;
#[cfg(test)]
mod motion_jpeg_depths;
#[cfg(test)]
mod mpeg_audio;
#[cfg(test)]
mod mpeg_video;
#[cfg(test)]
mod neutral_values;
#[cfg(test)]
mod newer_entries;
#[cfg(test)]
mod omitted_counts;
#[cfg(test)]
mod own_checks;
#[cfg(test)]
mod paths;
#[cfg(test)]
mod pcm_headers;
#[cfg(test)]
mod private_numbers;
#[cfg(test)]
mod prores;
#[cfg(test)]
mod protection_records;
#[cfg(test)]
mod record_rules;
#[cfg(test)]
mod report_references;
#[cfg(test)]
mod requests;
#[cfg(test)]
mod self_describing;
#[cfg(test)]
mod shared_reasons;
#[cfg(test)]
mod shortfalls;
#[cfg(test)]
mod skipped_sections;
#[cfg(test)]
mod standalone;
#[cfg(test)]
mod stopping_limits;
#[cfg(test)]
mod stream_records;
#[cfg(test)]
mod subtitles;
#[cfg(test)]
mod trees;
#[cfg(test)]
mod truehd;
#[cfg(test)]
mod version_first;
#[cfg(test)]
mod vp;
#[cfg(test)]
mod vp_configuration;
#[cfg(test)]
mod wire_values;
