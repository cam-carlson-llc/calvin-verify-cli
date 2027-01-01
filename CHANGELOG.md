# Changelog

All notable changes to `calverify` are listed here. Versions follow [Semantic Versioning](https://semver.org).

## [0.5.1] - 2026-12-31

### Changed

- `--sort-to` warns when a status folder already contains files, because `calverify` didn't check them.

### Security

- Text stored in a file, or in its name, can no longer add lines to a report or send commands to your terminal.
- `--sort-to` no longer follows links inside the output folder.
- Updated a cryptography library to a version with a security fix.

## [0.5.0] - 2026-12-28

### Added

- `--trust-list signers.pem` shows whether each signer is on a list of certificates you supply. It works offline and doesn't change statuses or exit codes.

### Changed

- Clearer wording in text results.

### Fixed

- Unchanged files, including Pixel photos and images from Gemini and other AI tools, are no longer reported as `TAMPERED` once their signing certificate expires.

### Security

- A specially crafted PDF can no longer crash `calverify`.
- Updated the C2PA library and other dependencies to versions with security fixes.

## [0.4.0] - 2026-12-27

### Added

- Support for HEIC, HEIF, AVIF, MP4, M4V, MOV and M4A files.
- `--exclude` leaves files or folders out of a scan, such as `--exclude '*.app'`.

### Changed

- `--verbose` explains the result in one line instead of two similar ones.
- Large files are no longer loaded into memory all at once.

### Fixed

- When a folder can't be opened, the message is clearer, and `calverify` now also says if it found no other files to check.

## [0.3.0] - 2026-12-26

### Added

- Check several files and folders at once: `calverify a.jpg b.png scans/`. Use `-` to read a piped file.
- Short, colored results in the terminal, with a summary after a batch. Add `--verbose` for full details.
- `--only` lists just the results you want, such as `--only tampered`.
- `--quiet` prints only errors, for scripts that use the exit code.
- Tab completion for common shells and a manual page.
- Each release includes the license notices of the open-source libraries built into calverify.

### Changed

- In a terminal, results are now text instead of JSON. Piped and saved output is still JSON.
- A file you name directly is always checked, even if its extension isn't recognized.
- JSON output is now schema 1.2, which adds one new reason: `C2PA_REMOTE_MANIFEST`.

### Fixed

- An unchanged file is no longer reported as `TAMPERED` just because its signing certificate has since expired.
- Checking the same file twice now gives identical JSON.
- A file whose record is stored online now says so, instead of saying the record couldn't be read.
- `--sort-to` no longer checks its own copies when run again.
- `--glob` now accepts patterns like `*.{jpg,png}` and plain file names like `cat*.jpg`.
- The README now describes `UNSUPPORTED` and the `certificates` field correctly, and explains how to open a downloaded binary on macOS.

## [0.2.0] - 2026-12-21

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

## [0.1.0] - 2026-04-11

First public release.

[0.5.1]: https://github.com/cam-carlson-llc/calvin-verify-cli/releases/tag/v0.5.1
[0.5.0]: https://github.com/cam-carlson-llc/calvin-verify-cli/releases/tag/v0.5.0
[0.4.0]: https://github.com/cam-carlson-llc/calvin-verify-cli/releases/tag/v0.4.0
[0.3.0]: https://github.com/cam-carlson-llc/calvin-verify-cli/releases/tag/v0.3.0
[0.2.0]: https://github.com/cam-carlson-llc/calvin-verify-cli/releases/tag/v0.2.0
[0.1.0]: https://github.com/cam-carlson-llc/calvin-verify-cli/releases/tag/v0.1.0
