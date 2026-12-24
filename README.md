# tape-playback

Machine-agnostic tape timing spans and their player: every cassette format
reduced to "hold this level for N T-states", as a Rust crate you can use on
its own.

| Crate | Registry |
|---|---|
| [`emu198x-tape-playback`](https://github.com/emu198x/tape-playback/tree/main/crates/emu198x-tape-playback) | [crates.io](https://crates.io/crates/emu198x-tape-playback) |

Part of [Emu198x](https://emu198x.github.io/), a family of cycle-accurate
retro-computing emulators. The ZX Spectrum and the Amstrad CPC use it, through
adapters for the tape formats they read.

## What it models

This is a software library, not a chip. It holds a span model and a player,
and knows nothing about any system.

- **Spans:** a `TapeSpan` is a pulse that toggles the level, a level held
  without an edge, or a stop that waits for the user.
- **The player:** `TapePlayer` plays one stream of spans against a clock the
  caller advances. It reports the ear level, position and progress, and can
  rewind and seek to the previous or next block. It finds blocks by their
  gaps. `StopRelease` optionally lets the input settle to idle after the
  tape stops.
- **Format adapters,** each behind a feature:
  - `csw` plays CSW recordings at the caller's tape clock.
  - `pzx` plays Perfect ZX Tape images at the caller's tape clock.
  - `tzx` plays TZX tapes and the CPC's CDT tapes, which are the same
    format.

Span durations are in the T-states of whoever loaded them. The CSW and PZX
adapters scale to the clock you give them. The TZX adapter produces spans at
the format's 3.5 MHz reference clock, which a Spectrum uses unchanged and a
CPC scales by 40/35.

The crate reads the layout of each format from a separate Format198x crate:
`format198x-csw`, `format198x-sinclair-zx-spectrum-pzx` and `format198x-tzx`.
It has no silicon revisions. The formats' own versions are the only variants
it knows, and I have not checked every version of each.

## Using it

```rust
use emu198x_tape_playback::TapePlayer;

let mut player = TapePlayer::new();
player.load_pulses(vec![2_168, 667, 735]); // lengths in T-states
player.play();
player.advance_tstates(2_168);
let ear = player.ear_level();
```

The [API documentation](https://docs.rs/emu198x-tape-playback) is on
docs.rs.

## How it is checked

Each row is a group of unit tests in
[`src/`](https://github.com/emu198x/tape-playback/tree/main/crates/emu198x-tape-playback/src).
No test compares the crate with a real tape or a real cassette deck.

| Area | Checked against |
|---|---|
| Player: pulses, levels, stop, rewind, block seeking, position | The crate's own expectations. The tests name no outside source. |
| Pauses and data bits | The crate's own expectations, in the clock given. The tests name no outside source. |
| Stop release | FUSE's behaviour, per the source comment (`tape.c` in FUSE 1.7.0). |
| TZX blocks | The TZX specification, per comments in the tests: left-justified partial last bytes, and a zero pause meaning "no pause". |
| CSW and PZX timing | The crate's own expectations: fractional timing carries across pulses, and both CSW encodings give the same edges. The tests name no outside source. |

## Known accuracy bugs

Every Emu198x chip shares one issue tracker, in the
[emulator's repository](https://github.com/emu198x/emu198x/issues?q=is%3Aissue%20is%3Aopen%20label%3Achip%3Atape-playback),
where this crate's issues carry the `chip:tape-playback` label. This list was
last checked against it on 10 December 2026.

No accuracy bugs are open against this crate.

## Uncertainties

These are places where I don't know that the crate is right.

- **How the input settles after a stop.** `StopRelease` does what FUSE does: it
  clears the input one frame after the tape stops. I have no measurement from
  a real deck. It is off unless a machine opts in, and the source says that
  machines whose hardware nobody has checked do not use it.
- **The CPC's clock scale.** The 40/35 scale comes from Caprice32's
  `CYCLE_SCALE`, per the source comment. I have no measurement from a real
  CPC.

## Not modelled

- **TZX signal blocks 0x16 to 0x19.** The adapter rejects a tape containing
  one, with an error naming the offset, instead of dropping it.
- **TZX metadata and control-flow blocks.** Group, jump, call, return, select,
  message, archive, hardware and custom information, and glue blocks are
  skipped, and add no pulses. Jumps and calls are not followed. Loops are
  expanded.
- **TZX "stop the tape if 48K".** The adapter skips it and emits no stop. The
  source says the caller's runtime is the place to decide.
- **Very long recordings.** CSW and PZX expansion stops at 4,000,000 spans and
  returns an error.

## Reporting a difference from real hardware

Open an issue on
[emu198x/emu198x](https://github.com/emu198x/emu198x/issues/new/choose),
whether you use this crate on its own or inside the emulator. This
repository takes pull requests but not issues, so that every report is in
one place and nobody has to know which part is at fault before filing.

The most useful reports name the machine and the tape, include the file or the
span sequence, and say what real hardware does and how you know: a manual
page, a recording, or a test from a suite.

## Contributing

See the [contributing guide](https://github.com/emu198x/.github/blob/main/CONTRIBUTING.md).
A fix should cite the hardware source it follows and come with a test that
fails without it.

## Releases and licence

The crate is versioned on its own and bumps only when it changes; see the
[changelog](https://github.com/emu198x/tape-playback/blob/main/crates/emu198x-tape-playback/CHANGELOG.md).
Releases go through release-plz: merging its release pull request tags the
crate and publishes it.

Licensed under MIT or Apache-2.0, whichever you prefer. The repository's
`docs/provenance.md` says how we checked the code.
