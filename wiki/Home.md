# SigmaOS-fwupd

Firmware update daemon for SigmaOS — device firmware flashing and verification

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `fwupd`, `sigmaos-fwupd`
- **Depends on:** none declared
- **Test evidence:** `cargo test`
- **Next milestone:** UEFI capsule + LVFS metadata integration

## Overview

Firmware update manager for SigmaOS — device enumeration, firmware
metadata parsing, checksum/signature gating, staged flash with
rollback, and update history.

- **Category:** System
- **Language:** Rust

## Pipeline

`FirmwareUpdateEngine::install` runs verify → flash → rollback:

1. `parse_firmware` sniffs the format (`detect_format`: `MSCF` →
   `.cab` Microsoft cabinet, UEFI capsule → `.efi`, else raw `.bin`)
   and parses metadata (version, checksum SHA-256, device match).
2. `verify_firmware` refuses unverified firmware when
   `require_signature` is set (default) — currently this validates
   that the checksum field is present/non-empty as a **placeholder**
   for detached-signature verification; real GPG/cms checking is a
   documented next step.
3. Flash goes through the composed `FlashBackend` trait
   (`can_flash`/`flash`); failures trigger rollback to the previous
   image and a `HistoryEntry` record. Operations log to
   `/var/log/sigmaos/fwupd.log`.

`--no-signature` disables the gate (insecure, escape hatch only).

## CLI

```
fwupd --get-devices                # list firmware devices
fwupd --get-updates                # check for available updates
fwupd --install <dev> <file>       # verify + flash firmware file
fwupd --verify <file>              # verify without flashing
fwupd --rollback <dev>             # restore previous firmware
fwupd [--no-signature] [--quiet|--verbose] [--help|--version]
```

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Declared next milestone: UEFI capsule + LVFS metadata integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-secureboot](https://github.com/AaryanSinghChauhan09/SigmaOS-secureboot) — MOK enrolment + EFI signing
- [SigmaOS-tpm](https://github.com/AaryanSinghChauhan09/SigmaOS-tpm) — TPM 2.0 measured boot
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-fwupd)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
