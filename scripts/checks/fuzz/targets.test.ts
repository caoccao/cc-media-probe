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

// Tests of the fuzz workspace's targets.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { repositoryRoot } from '../repository-files.ts';
import { binaryNames, fuzzTargets } from './targets.ts';

test('names the binary of each [[bin]] table, and no other name', () => {
  const manifest = [
    '[package]',
    'name = "cc-media-probe-fuzz"',
    '',
    '[[bin]]',
    'path = "targets/toy/main.rs"',
    'name = "toy"',
    '',
    '[lib]',
    'name = "library"',
    '',
    '  [[bin]]  ',
    '  name   =   "toy_codec"  ',
    'test = false',
    '[[bin]]',
    '[dependencies]',
    'name = "not a binary"',
  ].join('\r\n');
  assert.deepEqual(binaryNames(manifest), ['toy', 'toy_codec']);
  assert.deepEqual(binaryNames(''), []);
});

test('reads the targets of the fuzz workspace from its manifest', () => {
  assert.deepEqual(fuzzTargets(repositoryRoot()), [
    'toy',
    'toy_codec',
    'flac_codec',
    'opus',
    'vorbis',
    'alac',
    'pcm',
    'aac_codec',
    'mpeg_audio_codec',
    'ac3_codec',
    'truehd_codec',
    'dts_codec',
    'ac4_codec',
    'vp8',
    'vp9',
    'av1_codec',
    'prores',
    'motion_jpeg',
    'mpeg_video_codec',
    'dv_codec',
    'ffv1',
    'h264_codec',
    'h265_codec',
    'h266_codec',
    'three_gpp_timed_text',
    'webvtt_codec',
    'vobsub_codec',
    'pgs_codec',
    'dvb_subtitle',
    'image_header',
    'detection',
    'probe',
    'readers',
    'values',
    'id3v2_skip',
    'ebml',
  ]);
});
