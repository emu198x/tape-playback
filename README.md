# tape-playback

Machine-agnostic tape timing spans and their player.

| Crate | Registry |
|---|---|
| [`emu198x-tape-playback`](crates/emu198x-tape-playback) | [crates.io](https://crates.io/crates/emu198x-tape-playback) |

Part of [Emu198x](https://github.com/emu198x/emu198x), a family of
cycle-accurate retro-computing emulators. Used by the ZX Spectrum and Amstrad CPC, through Emu198x's format-tzx adapter and their own tape formats.

Enable `csw` to play standalone CSW recordings, `pzx` to play Perfect ZX Tape images, or `tzx` to play TZX tapes and the CPC’s CDT tapes. The CSW and PZX adapters produce spans at the caller’s tape clock; the TZX adapter produces them at the format’s 3.5 MHz reference clock, which a Spectrum uses unchanged and a CPC scales by 40/35.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
