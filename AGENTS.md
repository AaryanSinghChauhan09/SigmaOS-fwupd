# AGENTS.md — SigmaOS-fwupd

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; feature branches only for work needing tests.
- Tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.

## Component notes

- `fwupd`-compatible firmware update manager: device enumeration, firmware
  metadata parsing, signature verification, atomic flash, rollback on
  failure, and device capability reporting.
- Device abstraction layer: `FirmwareDevice` trait with `vendor`, `device`,
  `version`, `component`, `version_min`, `version_max`, `flags` fields.
- Firmware file parsing: `.cab` (Microsoft cabinet) header parsing, `.bin`
  raw images, `.efi` UEFI capsules, struct layout validation.
- Signature verification: GPG detached signature check over firmware payload
  before any flash operation; unverified firmware is refused (fail-fast).
- Atomic flash: write to staging area, verify checksum, then commit via
  double-buffer where hardware supports it; fallback to in-place with
  rollback marker on failure.
- Rollback: on flash failure, restore previous firmware image from backup
  slot; record event in update history.
- Logging: every operation logged via `tracing`-compatible structured log;
  log path `/var/log/sigmaos/fwupd.log`.
- CLI: `--get-devices`, `--get-updates`, `--install <device>`, `--verify`,
  `--rollback <device>`, `--force`, `--quiet`, `--verbose`.

## Repository Skill

- Read `.agents/skills/sigmaos-fwupd-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.

## Debian / Mint Track (Stability & Packaging)

- [ ] Signed .deb publish into trixie-sigmaos via SigmaOS-pkgs-deb/scripts/publish-deb.sh
- [ ] Installed-system verification on clean trixie: apt install sigmaos-fwupd
- [ ] Output byte-identical to Debian reference implementation on trixie

Maintenance & R&D (Debian-like stability):

- Track Debian stable releases and backport safe semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every flag/option vs. Debian reference behavior.
- Regression watch: run differential tests on every Debian point release in CI; record results in wiki/Regression-matrix.md.
