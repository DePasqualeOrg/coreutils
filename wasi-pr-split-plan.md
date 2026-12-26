<!-- spell-checker:ignore wasip wasip2 wasmtime uucore -->

# WASI PR tracking

`stacked-prs` is the downstream integration branch that `wasm-tools` builds for `swift-wasm-runtime`. It is not intended to be submitted as one PR. Its base is `upstream/main` at `db3d0177b` (December 26, 2026), and earlier tips are kept at `refs/maintenance/<date>/stacked-prs` and in the local `backup/` branches.

## Layers

1. `sort`: draft PR [#13806](https://github.com/uutils/coreutils/pull/13806), ported to the current base. See `SORT_WASI_SIX_PR_PLAN.md`. The PR's own branch has not been rebased.
2. `cp`: a WASI backend for setting timestamps, which is item D of `CP_UPDATE_TIMESTAMPS_PR_PLAN.md`. It replaces the larger metadata layer from closed PR #13913: upstream now reads source times, ignores unsupported optional metadata and accepts `--reflink=auto` on WASI, and the cross-platform fixes belong to #14892 and #14893, so they are not duplicated here.
3. The WASI test-gap documentation, the local integration helper and a WASIp2 string conversion in `env` that builds with stable Rust.
4. This tracking documentation.

## Porting notes

- `sort`: upstream maps write errors through `Output::write_failed`, which returns a `SortError`. Both the threaded and the synchronous merger take that function; the synchronous one applies it only to write errors.
- Replacing an output file that is also an input stays in `uumain`, before `check_inputs`.
