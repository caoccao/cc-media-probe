# Spike: measurements of the toy walker for G3.3

This disposable spike holds the evidence for gate G3.3 of the [development plan](../../docs/plans/plan-init-project.md), the default of every counter of plan section 7.5, which Phase 3, task 7, measures on the toy format. The proposal itself is [`docs/design/limits.md`](../../docs/design/limits.md), whose section 7 holds the tables that this spike prints. The maintainer chose this shape before the task, on 2026-11-29: a disposable spike for the measurements, beside the permanent test of the measured peak in the library (`crates/cc-media-probe/tests/measured_peak/`), and the proposal in a design document. The spike is deleted once G3.3 is decided, as plan section 1.2 keeps a spike.

It is a workspace of its own, excluded from the root workspace (plan section 7.1). It depends on the library and the test kit by path, builds its toy files with the test kit's builder, and reaches the toy format through the repository-only `with_toy_format`. The repository marker comes from the root's `.cargo/config.toml`, which Cargo reads for every build below the root; never set `RUSTFLAGS` or `RUSTDOCFLAGS` for it.

```sh
cargo run --release
```

It builds six toy files, `packets`, `unknown`, `titles`, `references`, `crowded` and `spread` (`src/files.rs`), and ends with the builder's error where it refuses one, so that no row stands for an empty input. The file of references joined at the review of plan Phase 3, task 7, which found a reference's lookup unmeasured. It probes each through bytes in memory, a seekable reader and a forward-only reader, under the default limits and without bounds on the bytes read, the memory, the work and the diagnostics. For each probe it prints:

- the median time of five runs;
- the time per work unit;
- the usage of one more run, under `peak_alloc`, with that run's real heap peak;
- the limits that the probe exhausted.

The release profile has one codegen unit, as the I/O spike's benchmark had, so that the timing does not move with the partition of the build. The measurements of 2026-11-29, repeated after that review, ran on an Apple M4 Max at a load average of 21 to 28, a busy machine, as the I/O spike's did, so the times are an upper bound of what an idle machine gives.
