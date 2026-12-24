# Contributing to TailFlow

Thank you for your interest in contributing! This document covers how to get started, what to work on, and how to submit changes.

---

## Table of Contents

- [Getting Started](#getting-started)
- [Development Workflow](#development-workflow)
- [Project Structure](#project-structure)
- [Submitting Changes](#submitting-changes)
- [Reporting Bugs](#reporting-bugs)
- [Requesting Features](#requesting-features)

---

## Getting Started

### Prerequisites

- **Rust 1.89+** — install via [rustup](https://rustup.rs)
- **Node.js 20+** — only needed if you are working on the web dashboard
- **Docker** (optional) — for testing Docker log ingestion

### Clone and build

```bash
git clone https://github.com/thinkgrid-labs/tailflow.git
cd tailflow

# Build the web dashboard (required for the daemon binary)
cd web && npm ci && npm run build && cd ..

# Build all Rust crates
cargo build --all
```

### Run the quality gate locally

Before opening a pull request, make sure all checks pass:

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all
```

If you change documentation, also run the documentation check. With built
binaries it also checks every documented CLI command and flag:

```bash
python3 scripts/docs/check_docs.py --bin target/debug
```

`npm run build` deletes the tracked `web/dist/.gitkeep`; restore it with
`git checkout -- web/dist/.gitkeep` before committing.

---

## Development Workflow

1. **Open an issue first** for anything non-trivial (new features, architectural changes, breaking API changes). This avoids duplicated effort and lets us align before you write code.
2. **Fork** the repository and create a branch from `dev`:
   ```bash
   git checkout -b feat/your-feature dev
   ```
3. Make your changes. Keep commits focused — one logical change per commit.
4. Run the quality gate (see above).
5. Open a pull request targeting the `dev` branch.

---

## Project Structure

```
tailflow/
├── crates/
│   ├── tailflow-core/     # Ingestion, event model, agent adapters, observation — no UI
│   ├── tailflow-storage/  # SQLite event store, retention, queries
│   ├── tailflow-tui/      # `tailflow` binary: TUI, init, agent hooks and CLI
│   ├── tailflow-daemon/   # axum HTTP daemon binary
│   └── tailflow-agent/    # MCP and shell client binaries
├── web/                   # Preact web dashboard (Vite)
├── npm/                   # npm distribution packages
├── docs/                  # User guides and design documentation
└── scripts/               # Packaging, benchmarks, smoke tests, docs check
```

New log sources belong in `crates/tailflow-core/src/ingestion/`. New UI features belong in either `crates/tailflow-tui/` or `web/src/`.

---

## Submitting Changes

- **Target branch**: always `dev`, not `main`. The `main` branch is for releases.
- **PR title**: use conventional commits style — `feat:`, `fix:`, `docs:`, `chore:`, `test:`, `refactor:`.
- **Tests**: add unit or integration tests for new behavior. The test suite lives in `crates/*/tests/` and `crates/*/src/` (`#[cfg(test)]` modules).
- **Breaking changes**: note them explicitly in the PR description and prefix the commit with `feat!:` or `fix!:`.

---

## Releasing

Maintainers only. A release is a version tag on `main`; `.github/workflows/release.yml` does the rest.

1. Bump every version in one commit: `node scripts/bump-version.js 0.4.0-rc.1`. It updates `Cargo.toml`, the `Cargo.lock` workspace entries, and all six npm manifests, and fails if any is left behind. Add the `CHANGELOG.md` entry in the same PR.
2. A prerelease also needs `docs/releases/v<version>.md`. It becomes the GitHub release text, so say what is experimental and what is not validated.
3. Merge to `main`, then tag that commit: `git tag v0.4.0-rc.1 && git push origin v0.4.0-rc.1`.

The workflow refuses a tag that does not match the committed versions. The version decides the channel:

| Version | npm dist-tag | GitHub release |
|---|---|---|
| `0.4.0` | `latest` | Latest |
| `0.4.0-rc.N`, `-beta.N`, `-alpha.N` | `next` | Prerelease |

Any other version is refused. A prerelease never moves `latest`. The tag must be on `main`. Check a release plan locally with `node scripts/release/release-plan.js plan --tag v0.4.0-rc.1`.

After a stable release that followed prereleases, `next` still points at the last prerelease. Move it to the stable version so `@next` is never older than `@latest`: run `npm dist-tag add <package>@<version> next` for `tailflow` and each `@thinkgrid/tailflow-<platform>`. Also remove the prerelease install notes from the README and `docs/getting-started.md`.

### If a release run fails partway

The workflow publishes in a fixed order: the five platform packages, then `tailflow`, then the GitHub release. `tailflow` is what users install and it pins the platform packages exactly, so until it is published, `npm install -g tailflow` keeps installing the previous version.

| Where it failed | What is public | What to do |
|---|---|---|
| Before "Publish to npm" | Nothing | Fix it on `main`, then delete the tag and tag the new commit. The version can be reused. |
| During "Publish to npm" | Some platform packages, perhaps all | Fix the cause outside the code (npm outage, credentials), then use **Re-run failed jobs** on the same run. Versions already on npm are skipped. |
| "registry check failed after publishing" | Every package | npm was slow to update, or a dist-tag is wrong. Compare `npm view <package> dist-tags` with the message, then re-run the failed job. |
| "GitHub Release" | Every npm package | **Re-run failed jobs**. An existing release for the tag is updated, not duplicated. |

- Once any package is on npm, never move the tag or reuse the version: npm does not allow a version to be replaced. If the code has to change, release the next patch version.
- Re-run within 7 days. After that the build artifacts have expired, and a full re-run would attach newly built binaries to the GitHub release that differ from the ones on npm. Release the next patch version instead.
- `E404` on `npm publish` for a package that exists means the credential cannot write to it. `tailflow` and the `@thinkgrid` packages need separate access.

To withdraw a bad stable release, do not unpublish it. Point `latest` back with `npm dist-tag add tailflow@<previous> latest`, add a notice with `npm deprecate tailflow@<bad> "<reason>"`, and mark the previous GitHub release as latest. Tell anyone going back to v0.3.3 to run `tailflow agent uninstall` first: v0.3.3 cannot run the agent hooks, and the agents treat that as "block".

---

## Reporting Bugs

Use the **Bug Report** issue template. Include:

- TailFlow version (`tailflow --version`)
- OS and architecture
- Steps to reproduce
- What you expected vs. what happened
- Relevant log output or error message

---

## Requesting Features

Use the **Feature Request** issue template. Describe the problem you are trying to solve, not just the solution. This helps us understand the use case and suggest alternatives if a simpler approach exists.
