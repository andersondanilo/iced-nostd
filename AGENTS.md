# AGENTS.md

Guidance for AI coding agents working in this repository.

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) for every
commit message (and for PR titles, which become the commit message on squash merge).
Releases and `CHANGELOG.md` are generated from these messages by release-please, so
the type decides the version bump:

- `feat:` new functionality (minor bump), `fix:` bug fix (patch bump)
- `feat!:` / `BREAKING CHANGE:` footer for breaking changes
- `docs:`, `refactor:`, `perf:`, `test:`, `build:`, `ci:`, `chore:` for the rest (no release)
- Optional scope naming the crate or area, e.g. `fix(widget): ...`

See [ADR 0001](docs/adr/0001-use-conventional-commits.md) for the reasoning.

## Architecture decisions

Decisions are recorded as Nygard-style ADRs in [`docs/adr/`](docs/adr/), numbered
sequentially (`NNNN-short-title.md`) with Status, Context, Decision and Consequences
sections. Add a new ADR rather than rewriting an accepted one; mark the old one
"Superseded by ADR NNNN".
