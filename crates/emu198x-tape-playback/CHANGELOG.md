# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1](https://github.com/emu198x/tape-playback/compare/emu198x-tape-playback-v0.2.0...emu198x-tape-playback-v0.2.1) - 2026-12-24

### Added

- offer the crate under MIT or Apache-2.0

## [0.2.0](https://github.com/emu198x/tape-playback/compare/emu198x-tape-playback-v0.1.5...emu198x-tape-playback-v0.2.0) - 2026-12-02

### Added

- The `csw` feature plays standalone CSW 2.00 tapes in RLE and Z-RLE.
  Both encodings produce the same tape edges for the same recording.

### Changed

- `csw::Error::Layout` carries the error type from `format198x-csw` 0.2.
  Update that dependency if your code names or matches the payload type.

## [0.1.5](https://github.com/emu198x/tape-playback/compare/emu198x-tape-playback-v0.1.4...emu198x-tape-playback-v0.1.5) - 2026-12-01

### Added

- A `tzx` feature. `tzx::tzx_to_stream` turns TZX tapes, and the Amstrad
  CPC's CDT tapes, into tape spans at the format's 3.5 MHz reference clock,
  through `format198x-tzx`. The adapter moved here, with its history, from
  Emu198x's unpublished `format-tzx`. It refuses signal blocks it can't play,
  such as CSW and generalised data, naming the block and offset, so a tape is
  never loaded with part of its signal missing.

### Changed

- docs.rs builds with every feature, so the `csw`, `pzx` and `tzx` adapters
  are documented there.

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
