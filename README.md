# Ozone Battle Royale

English · [Español](README.es.md)

An unofficial Rust desktop configurator for the Ozone Battle Royale keyboard. Edit global or per-key lighting, preview effects, and save local profiles. Simulation mode lets you explore the interface without connecting the keyboard.

## Screenshots

![Lighting preview with a multicolor horizontal wave](screenshots/lighting-en.png)

![Per-key lighting editor with keyboard preview and color controls](screenshots/per-key-lighting-en.png)

[Settings screen](screenshots/settings-en.png)

## Build and run on Windows 11

Install the Rust MSVC toolchain, the C++ build tools, and the Windows SDK. Run these commands from the repository root. The first build may download dependencies.

```cmd
cargo build --locked -p ozone-desktop
cargo run --offline --locked -p ozone-desktop -- --simulate
```

To use the keyboard over USB, run `cargo run --locked -p ozone-desktop`. The **Apply** button sends the configuration to the device. [Readback research](READBACK_RESEARCH.md)

To produce `target\release\ozone-desktop.exe`, run `cargo build --release --locked -p ozone-desktop`.

## Source and documentation

- `ozone-desktop` provides the GPUI interface, simulation mode, and profile management.
- `ozone-keyboard` handles keyboard transactions and the Windows HID transport.
- `ozone-protocol` encodes lighting and control reports.

## Credits

The logic that determines which HID commands and reports to send to the keyboard is based on the protocol reverse-engineered by lachyn for the CZC.Gaming Revenant. [revenant-rgb protocol](https://github.com/lachyn/revenant-rgb#protocol)

This project was developed with the help of ChatGPT 6.2 Sun.

The project is available under the [MIT License](LICENSE). See [third-party notices](THIRD_PARTY_NOTICES) for the original revenant-rgb license.

## Test without a keyboard

Once dependencies are cached, run the workspace tests offline.

```cmd
cargo test --offline --locked --workspace
```

## Publish a release

Once the workflow is on the default branch, open **Actions → Windows release → Run workflow**. Select the branch you want to release, enter a version such as `v0.1.0` in **release_tag**, and start the run. The workflow tests and builds the selected commit, creates the tag if needed, and publishes `ozone-desktop-windows-x64.zip` in GitHub Releases.
