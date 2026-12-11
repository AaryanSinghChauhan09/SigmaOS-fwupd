# SigmaOS-fwupd

Firmware update daemon for SigmaOS — device firmware flashing and verification.

## Overview

`SigmaOS-fwupd` is a SigmaOS component repository. It provides a
`fwupd`-compatible firmware update manager: device enumeration, firmware
metadata parsing, signature verification, atomic flash, rollback on failure,
and device capability reporting.

It follows the fleet-wide engineering principles: single responsibility,
fail-fast errors, secure defaults, AAA-tested code, and SigmaOS identity only.

## Build

```sh
cargo build --release
```

## Usage

```sh
# List firmware devices
fwupd --get-devices

# Check for available firmware updates
fwupd --get-updates

# Install firmware on a device
fwupd --install /dev/firmware/device0

# Verify firmware signature without flashing
fwupd --verify firmware.cab

# Rollback a device to previous firmware
fwupd --rollback /dev/firmware/device0
```

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
- [SigmaOS-secure-boot](https://github.com/AaryanSinghChauhan09/SigmaOS-secure-boot) — Secure Boot integration
