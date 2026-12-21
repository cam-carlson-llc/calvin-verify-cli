# Changelog

All notable changes to `calverify` are listed here. Versions follow [Semantic Versioning](https://semver.org).

## [0.2.0]

### Added

- Prebuilt binaries for macOS (Apple silicon and Intel), Linux (x86_64 and ARM64, statically linked) and Windows.
- Signed build provenance attestations for every release binary.
- Support for WebP, GIF, TIFF, WAV and PDF files, alongside JPEG and PNG.
- Output schema 1.1, which adds provenance context: `signer`, `certificates`, `assertions`, `identities`, `validation` and `history`. Every 1.0 field keeps its meaning.
- `--no-assertions` and `--no-certificates` to leave those fields out.
- `human` output now shows validation details, the certificate chain, identity claims and linked history.

### Changed

- **Breaking:** exit codes now mean the same thing for one file or a batch. `0` is clean, `1` means something couldn't be verified, `2` means something was tampered with. Tool errors use `sysexits.h` values (`64`, `66`, `73`, `74`) and always outrank results. The two-digit batch codes and `30`, `32` are gone.
- A file that can't be read now fails the run instead of exiting `0`.
- The Homebrew formula now installs the right binary on macOS and Linux.

## [0.1.0]

First public release.

[0.2.0]: https://github.com/cam-carlson-llc/calvin-verify-cli/releases/tag/v0.2.0
[0.1.0]: https://github.com/cam-carlson-llc/calvin-verify-cli/releases/tag/v0.1.0
