# cc-media-probe

`cc-media-probe` is a pure Rust library that inspects multimedia files and reports what they contain: container format, streams, codec parameters, chapters, tags and attachments. It never decodes audio or video. One universal API serves every supported format, and the companion crate `cc-media-probe-cli` is its command-line tool.

**Status:** in development; nothing is published yet. The [development plan](https://github.com/caoccao/cc-media-probe/blob/main/docs/plans/plan-init-project.md) describes the scope, the design and every phase up to 1.0, and the [development log](https://github.com/caoccao/cc-media-probe/blob/main/docs/plans/plan-init-project-log.md) records the decisions and the progress.

Matroska and WebM probes report the first segment, track identities and all nine track flags. Stream dispositions give the applicable Boolean values. The track details distinguish stored values from defaults. `version_notes()` identifies track elements outside their supported document versions, with the position and the decision to read or discard each one. Check completeness before relying on an empty list. Requested work that the probe finds but cannot yet perform is marked incomplete with `UnsupportedStructure`.

The shared video and audio model pairs fields such as chroma format and sample format with their provenance. Chroma factors count luma sample intervals and can differ between Cb and Cr. Matroska and WebM track mapping for these fields is still in progress.

## Stability

**Stability.** Before 1.0, a minor release (0.2.0, 0.3.0, …) may change the Rust API, and the changelog lists every such change; a patch release only fixes. From 1.0, both crates follow Semantic Versioning. The JSON output keeps schema version 1 through every 0.x release: a newer release only adds to it, and older readers keep reading it. What a probe reports can improve in a minor release and be fixed in any release, and the changelog lists every such change under "Changed output". The command-line tool's text output is for people; programs read `--json`.

**Minimum supported Rust version.** The stable Rust current on the day a minor line's release candidate is built, 1.100 today. Patch releases keep it. See the [stability guide](https://github.com/caoccao/cc-media-probe/blob/main/docs/guide/stability.md).

## Contributing

Bug reports and proposals are welcome as issues. [CONTRIBUTING.md](https://github.com/caoccao/cc-media-probe/blob/main/CONTRIBUTING.md) says how to write a useful one, how to report a vulnerability privately, and which rules every change follows.

## License

Apache-2.0; see [LICENSE](LICENSE).

The library's tables of the Windows-1252 and Mac OS Roman text encodings are portions of the WHATWG Encoding Standard, which the WHATWG licenses under the BSD 3-Clause License where they are incorporated into source code; see [LICENSE-WHATWG](LICENSE-WHATWG).
