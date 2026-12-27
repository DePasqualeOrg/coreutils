<!-- spell-checker:ignore cfgs nonthreaded wasip wasip2 wasmtime Rayon -->

# WASI `sort` plan

## Current structure

Draft PR [#13806](https://github.com/uutils/coreutils/pull/13806) retains the complete synchronous WASI implementation as a consolidated reference. Its head is `89d492f23`, rebased onto `main` of December 27, 2026, and the `stacked-prs` aggregate is built on that commit. Eduardo's [#16689](https://github.com/uutils/coreutils/pull/16689) overlaps its merge support, so wait for that before splitting anything off. Eduardo Rodrigues's (`eduardomourar`) August review is addressed in it: the `extend_from_slice` comment is kept, and threaded selection uses the exact target triple for the reason below rather than the suggested `atomics` check.

Final merge output errors are merged as [#13910](https://github.com/uutils/coreutils/pull/13910). The rest could be split along these review boundaries, which are not an active submission sequence:

1. Synchronous `--check` support.
2. Behavior-preserving merge restructuring.
3. Synchronous `--merge` support.
4. Bounded synchronous external sorting.
5. Threaded-WASI selection.

Adding new follow-mode behavior is outside this work. The integration annotations instead use conditional WASI expectations where the behavior is supported and ignore only tests that depend on unavailable runtime capabilities.

## Consolidated reference scope

- Synchronous ordered-file checking, merging, and bounded external sorting for ordinary WASIp1 and WASIp2 targets.
- Existing threaded implementations and Rayon for the exact `wasm32-wasip1-threads` target.
- Shared module boundaries that keep synchronous and threaded algorithms next to one another.
- Focused regression tests.
- Selective WASI integration annotations rather than disabling the suite en masse.

Rust currently exposes the same relevant compile-time cfg values for threaded and nonthreaded WASI targets, so target detection uses the exact `wasm32-wasip1-threads` target triple instead of atomics cfgs. Synchronous algorithms live in domain-specific `sync.rs` files rather than behind a WASI syscall adapter.

## Repository constraints

- Never read or copy GNU coreutils source.
- Every behavior change must have a meaningful Rust regression test.
- Keep maintainer replies human-written.
- Run dependency code and tests in the development container.
