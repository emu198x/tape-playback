# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.5](https://github.com/emu198x/tape-playback/compare/emu198x-tape-playback-v0.1.4...emu198x-tape-playback-v0.1.5) - 2026-12-01

### Added

- *(tzx)* play TZX and CDT tapes behind a tzx feature
- publish the Z80 cadence and tape playback as emu198x-* crates
- add Spectrum media runtime and beeper audio

### Fixed

- *(tzx)* refuse unsupported tape signal before playback
- *(spectrum)* terminate TZX playback at end of file
- clear clippy warnings hidden behind the muda compile failure
- *(tzx)* partial-last-byte parsing — unblocks Speedlock-7 tape loading
- *(tzx)* pause=0 in data blocks means "no pause", not "stop"
- Spectrum tape loading, and add a Manic Miner regression

## [0.1.4](https://github.com/emu198x/tape-playback/compare/emu198x-tape-playback-v0.1.3...emu198x-tape-playback-v0.1.4) - 2026-12-01

### Added

- *(csw)* play sampled cassette recordings at the machine clock

## [0.1.3](https://github.com/emu198x/tape-playback/compare/emu198x-tape-playback-v0.1.2...emu198x-tape-playback-v0.1.3) - 2026-12-01

### Added

- *(pzx)* play Perfect ZX Tape v1 timing spans

## [0.1.2] - 2026-12-01

### Changed

- Released from its own repository, [emu198x/tape-playback](https://github.com/emu198x/tape-playback), with its history. No change to the code.

## [0.1.1] - 2026-11-03

### Added

- `spans()`: the loaded timing stream, independent of the playback
  position, so mounted media can be kept when a machine is rebuilt after a
  reset.

## 0.1.0

### Added

- First release under the `emu198x-tape-playback` name. Until now the crate was
  `common-tape`, versioned with the Emu198x suite and unpublished; the entries below are from that name.
