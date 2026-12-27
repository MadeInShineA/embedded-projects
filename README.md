# Embedded projects

[![Built With Nix](https://img.shields.io/badge/Built_With-Nix-5277C3.svg?logo=nixos&labelColor=73C3D5)](https://www.nixos.org/)
[![Built With Rust](https://img.shields.io/badge/Built_With-Rust-CE422B.svg?logo=rust&logoColor=white)](https://www.rust-lang.org/)
<a href="https://www.aihonestybadge.com" target="_blank" rel="noopener"><img src="https://www.aihonestybadge.com/badges/ai-assisted-small.svg" alt="AI Assisted" height="20"></a>
[![License: MIT NON-AI](https://img.shields.io/badge/License-MIT_NON--AI-blue.svg)](LICENSE)

This repository contains several embedded Rust projects for different boards, and portable `no_std` libraries developed for them.

## Boards

- [BBC micro:bit v2](docs/boards/micro-bit-v2/README.md)
- [Waveshare ESP32-S3-ePaper-1.69-ER2](docs/boards/esp32-s3-epaper/README.md)

## Libraries

- [bonsai](docs/libs/bonsai/README.md): procedural bonsai generator
- [hink-t0169a02](docs/libs/hink-t0169a02/README.md): e-paper panel driver

## Getting started

Toolchains come from the Nix flake, loaded by direnv or with `nix develop .#<shell>`:

- `default`: libraries
- `micro-bit`: `boards/micro-bit-v2/`
- `esp32-s3-epaper`: `boards/esp32-s3-epaper/`

Run a project from its board folder:

```sh
cargo run -p <project>
```

## License

This repository is licensed under the [MIT NON-AI License](LICENSE): the MIT License, plus a ban on using the code to train or improve machine learning models, or including it in a training dataset.

## AI usage

AI is used to answer questions (hardware, design choices, ...) and to reword documentation. The code is completly written by me.
