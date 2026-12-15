# 1. Use Conventional Commits

Date: 2026-12-15

## Status

Accepted

## Context

Releases are automated with [release-please](https://github.com/googleapis/release-please)
(`.github/workflows/release.yml`). On every push to `master` it reads the commit
messages since the last release to decide whether a release is needed, which part
of the version to bump, and what goes into `CHANGELOG.md`. Merging the release PR it
opens publishes the `iced_nostd_*` crates to crates.io.

release-please only understands messages that follow the
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) format. Any
other message is skipped: it does not trigger a release and does not appear in the
changelog. The commits made before release-please was set up (for example
"Add no_std iced_graphics ...") were skipped this way.

## Decision

Every commit that lands on `master` must use the Conventional Commits format:

```
<type>[optional scope][!]: <description>

[optional body]

[optional footer(s)]
```

- `feat:` adds user-visible functionality and bumps the minor version.
- `fix:` fixes a bug and bumps the patch version.
- `!` after the type/scope, or a `BREAKING CHANGE:` footer, marks a breaking change.
  While the crates are below 1.0 it bumps the minor version
  (`bump-minor-pre-major` in `release-please-config.json`).
- `docs:`, `refactor:`, `perf:`, `test:`, `build:`, `ci:`, `chore:` and `style:` are
  for everything else and do not trigger a release on their own.
- The scope, when used, names the crate or area touched, e.g. `fix(widget): ...`,
  `feat(core): ...`, `ci: ...`.

When pull requests are squash-merged, the PR title becomes the commit message, so it
must follow the same format.

## Consequences

- Versions and the changelog are derived from history, with no manual bookkeeping.
- Contributors (human or AI agents) must pick the right type. A wrong type gives a
  wrong version bump, or a change that never shows up in the changelog.
- A badly formatted message cannot be fixed after it lands on `master`; it can only
  be compensated for, for example with a `Release-As: x.y.z` footer on a later commit.
- The format is not enforced by tooling yet. If mistakes become common, add a
  commit-message or PR-title check to CI.
