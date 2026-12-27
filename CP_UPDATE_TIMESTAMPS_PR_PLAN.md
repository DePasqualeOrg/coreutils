<!-- spell-checker:ignore relatime wasip wasmtime -->

# `cp` update and timestamp PR plan

## Context

Draft PR [#13913](https://github.com/uutils/coreutils/pull/13913) combined WASI timestamp support with several cross-platform `cp` fixes, and was closed in favor of the small PRs below, one per defect. Each defect was confirmed against GNU coreutils 9.7 and has no upstream issue.

Maintainers prefer small PRs, so each PR fixes one defect and carries its own tests. Draft PRs open with the preamble "Please ignore this PR until it is marked as ready for review.", a horizontal rule, and a short description; they are not monitored until the owner marks them ready.

## PRs

| PR | Title | Depends on | Status |
|---|---|---|---|
| A | [#14893](https://github.com/uutils/coreutils/pull/14893) `cp: decide an --update=older skip before touching the destination` | – | Closed by the maintainer on December 24, 2026 as conflicting; the owner has asked to reopen it |
| B | [#14892](https://github.com/uutils/coreutils/pull/14892) `cp: preserve the source's access time` | – | Closed by the maintainer on December 24, 2026 as stale; the owner has asked to reopen it |
| C | `cp: preserve directory access times` | B merged | Planned |
| D | `cp: preserve timestamps on WASI` | – | Not submitted; carried by `stacked-prs` |

A0, [#14891](https://github.com/uutils/coreutils/pull/14891) `cp: keep copying a directory after skipping a file`, is merged. Local rebases of A and B onto a newer `main` are on `rebased/cp-update-older-skip-first` and `rebased/cp-preserve-file-atime`.

### A: `--update=older` touches the destination before deciding to skip

`handle_existing_dest` backs up or removes an existing destination and only then does `handle_copy_mode` compare modification times and ask the overwrite policy. After a skip, `copy_file` still applies permissions and attributes and records the file as copied. GNU leaves a skipped destination untouched in every case below.

- `--update=older --backup` creates a backup of a destination it then skips.
- `--update=older --remove-destination` deletes a newer destination and copies the older source over it.
- `-u -p` and `--attributes-only -u -p` give a skipped destination the source's mode and times.
- `--update=older -i --remove-destination` deletes the destination without prompting.
- `-l -u` and `-s -u` fail with "File exists" instead of skipping a newer destination.

The fix decides the `-u` skip in `handle_existing_dest`, and in the `--attributes-only` path that bypasses it, before any backup, removal or prompt, and returns from `copy_file` without touching a skipped destination. As upstream did, a skipped destination is recorded in `copied_files` so later hard links are linked to it, and a source that is a hard link to a source already copied elsewhere is linked to that copy whatever its age. A skipped destination no longer counts as just created, and a newer dangling destination symlink is kept under `-P -u`, as in GNU. The first version also handled the early `--remove-destination` branches and the hard-link cases they raise; that more than doubled the PR for rare cases, so A was reduced to this core and the description names what it leaves out. Upstream's relative-symlink check for `cp -s` still runs first, but when it fails a newer destination is skipped silently before the error is reported, as GNU 9.7 does.

### B: `cp -p` loses the source's access time

`copy_attributes` reads the source's times after the copy has read the file, so on a `relatime` mount the preserved access time is the time of the copy. GNU keeps the original. This affects Linux and WASI. The fix passes the metadata `copy_file` read before copying to the timestamp step. Five existing tests, plus the SELinux-only `test_cp_preserve_selinux`, compared the destination with source metadata read after the copy and now read it before.

### C: directory access times (after B)

Recursive copies read each directory before its attributes are copied, and `--progress` reads the whole tree before copying anything, so directory access times need to be captured before either read. This needs capture in `copydir.rs` and before the `--progress` scan. #13913's `DirectoryTimesTracker` is a WASI-only reference for the capture points. `test_cp_parents_with_permissions_copy_dir` still reads `dir/p1` and `dir/p1/p2` after the copy; C must move those reads before it.

Symlink access times have the same problem and belong with C or in a PR of their own: path lookups that follow a symlink (`is_dir`, `metadata`, `canonicalize`) read it and update its access time long before `copy_file` takes its snapshot, so `cp -P -p` gives the new link the time of the copy. GNU 9.7 keeps the original. `test_copy_through_dangling_symlink_no_dereference_permissions` reads the source after the copy and hides this; the fix must read it before. Decide the split when implementing C.

### D: timestamps on WASI

On WASI, every `cp --preserve=timestamps` that sets times fails with "Wasm not implemented", because `filetime` has no WASI backend. The `cp: preserve timestamps on WASI` commit on `stacked-prs` adds one in `platform/wasi.rs`, as `touch` has. Preserved access times follow upstream's behavior until B and C are merged.

## Found during review, not yet planned

These are pre-existing and outside A and B. Each needs its own GNU check and PR.

- `--update=none-fail` goes through the backup and removal in `handle_existing_dest` before failing, so `--remove-destination` removes the destination and copies, and `--backup` makes a backup before failing. This is the same "touches the destination before deciding" defect as A, for another update mode.
- `-u --attributes-only` with a newer source copies the file's data, because `CopyMode::Update` takes precedence over `AttrOnly`. GNU 9.7 changes only the attributes.
- `cp -a a/. b/. dest/` where `a/f` and `b/f` are hard links removes the just-copied `dest/f` and then fails to link it to itself with "No such file or directory". GNU 9.7 exits 0 with `dest/f` in place. Checking whether `copied_files` maps the source to `dest` itself before the removal avoids the data loss.
- `cp -i --remove-destination f l`, where `l` is a symlink to `f`, removes `l` before prompting, so answering "n" still loses it. GNU 9.7 prompts first and keeps the link, with or without `-u`.
- The early `--remove-destination` branches for a destination that is a symlink or hard link to the source remove it before `-u`, `--update=none` or `none-fail` is considered. GNU 9.7 keeps a newer one under `-u`. Handling `-u` there also needs the hard-link bookkeeping that the first version of A had: a kept destination that is a hard link to the source must be recorded, a later source already copied elsewhere must be linked whatever its age, and a kept symlink must not be recorded when the sources are regular files.
- `-f --preserve=links` and `--attributes-only --preserve=links` without `--remove-destination` do not remove an existing destination before linking a later hard link to it, so the link fails with "File exists". This includes a later name whose source was skipped by `-u`, as upstream does. GNU 9.7 replaces the destination in both modes.
- With `-u --preserve=links`, when the kept destination is a symlink and the sources are regular files, GNU 9.7 links later names to the symlink's target, and fails when it dangles. uutils links them to the symlink itself, so they become symlinks, as upstream does.
- `-n -u --preserve=links`, where a later name is a hard link to a source that `-u` skipped and its destination exists, fails with "File exists", as upstream does. GNU 9.7 leaves the destination alone and exits 0. Requiring `links_to_copied_file` to exclude `NoClobber` in `handle_existing_dest` is a likely fix.
- `-i --update=older --preserve=links` links a later hard link of a copied or skipped source over an existing destination without prompting, as upstream does. GNU 9.7 prompts for it when that destination is older than the source, and keeps it on "n".
- `cp -s -n` and `cp -s --update=none` with a relative source and an existing destination outside the current directory fail with "can make relative symbolic links only in current directory". GNU 9.7 keeps the destination and exits 0. A covers only `--update=older`.
- A recursive `-a -n` does not record a skipped file in `copied_files`, so a later hard link to it is copied as an independent file. Not checked against GNU.
- `-u --backup` where `dest` is the same file under another name (a hard link to the source, or a symlink to it) backs up `dest` and copies; `cp -s -u --backup a b`, where `b` is a newer symlink to `a`, does the same. GNU 9.7 compares ages and skips. `update_keeps_dest` exempts every `paths_refer_to_same_file` case from the age check; GNU exempts only the cases it reports as the same file and the same name under `-f --backup`.
- `cp -s -u a b`, where `b` is a newer symlink to `a`, fails with "File exists"; GNU 9.7 skips it.
- `cp -l -u s dl`, where `dl` is a newer dangling symlink, fails with "not writing through dangling symlink"; GNU 9.7 skips it, since a hard link does not write through `dl`. `update_keeps_dest` exempts only `-s` from the dangling-symlink case.
- Under the WASI runner, upstream's `test_cp_source_with_trailing_slash_on_file::case_2_recursive` fails on `main` (`07b76df46`): `cp -r f/ dest` reports `'f/' -> 'dest': Not a directory` instead of `cannot stat 'f/': Not a directory`. The plain case passes, so the recursive path checks the trailing slash differently on WASI.

## Dropped from #13913

- The `--interactive --update=older --preserve=links` prompt: GNU links the second name without prompting, so the draft's test was wrong.
- The WASI-only source time snapshots for `--progress`: B and C fix the cause on every platform.
- The guard against truncating through a symlink destination when SELinux context preservation fails: it may be a real bug, but it has no test and cannot be verified without an SELinux host.

## Remaining work

- [ ] Get A and B reopened, rebased onto `main`, reviewed and tested natively and under wasmtime.
- [ ] Implement C after B merges, then D.
