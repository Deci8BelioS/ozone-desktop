# Ozone Battle Royale

This repository contains an unofficial Rust desktop configurator for the Ozone Battle Royale keyboard. Windows 11 is the primary platform. Use Rust for shipped code and Python only for research.

## Repository layout

- `crates/ozone-desktop` contains the GPUI application, local profiles, and simulation mode.
- `crates/ozone-keyboard` handles keyboard transactions and the Windows HID transport.
- `crates/ozone-protocol` encodes lighting and control reports.

Keep the protocol, transport, and UI separate. Consult the [README](README.md) for build requirements and the [readback research](READBACK_RESEARCH.md) for evidence and open questions. The implementation uses the [revenant-rgb protocol](https://github.com/lachyn/revenant-rgb#protocol) as a reference. Verify model-specific behavior against Ozone evidence.

## Build and verify

Run these commands from the workspace root. After the first build caches dependencies, use offline tests and simulation for routine verification.

```cmd
cargo build --locked -p ozone-desktop
cargo fmt --all -- --check
cargo test --offline --locked --workspace
cargo run --offline --locked -p ozone-desktop -- --simulate
```

Ask the user for visual confirmation when a result depends on the physical keyboard or how the interface renders on their system.

## HID research and hardware tests

- Start with passive enumeration. Use the observed VID/PID to look for existing protocol documentation. Confirm the exact interface, report type, report ID, and length before implementing transport.
- Base commands and checksums on captured or documented evidence. Keep hypotheses labeled and record verified findings in `READBACK_RESEARCH.md` and its Spanish counterpart. Include capture filenames and frame numbers for USB evidence, and file names and offsets for static analysis where available.
- Ask for explicit authorization before any test that writes to the keyboard. Avoid flash persistence. Do not fuzz the device, change drivers or firmware, or send unknown writes.
- Keep automated tests offline and independent of physical hardware. Avoid capturing unnecessary keystrokes and obtain review before publishing any capture.
