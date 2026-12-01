//! Adapt Perfect ZX Tape v1 timings to the caller's tape clock.

use crate::TapeSpan;
use format198x_sinclair_zx_spectrum_pzx::{Error as LayoutError, Kind, decode};
use std::{fmt, num::NonZeroU32};

/// The PZX reference clock, in Hertz.
pub const REFERENCE_HZ: u32 = 3_500_000;
const MAX_SPANS: usize = 4_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    Layout(LayoutError),
    SpanLimit,
    DurationOverflow,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Layout(err) => write!(f, "{err}"),
            Self::SpanLimit => f.write_str("PZX exceeds the tape playback expansion limit"),
            Self::DurationOverflow => {
                f.write_str("PZX duration exceeds the tape playback clock range")
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Layout(err) => Some(err),
            _ => None,
        }
    }
}

/// Prepare PZX bytes for the tape player at `clock_hz`. The caller decides
/// whether to observe the conditional 48K stop for its machine.
///
/// Header and browse metadata produce no electrical signal. Every block
/// starts at its specified level. The fractional clock remainder carries
/// across pulses and blocks, so their cumulative timing stays aligned.
///
/// # Errors
///
/// Returns an error for invalid PZX, excessive pulse expansion, or a
/// duration that does not fit the player's clock representation.
pub fn to_stream(
    bytes: &[u8],
    clock_hz: NonZeroU32,
    stop_on_48k: bool,
) -> Result<Vec<TapeSpan>, Error> {
    let mut output = Stream {
        spans: Vec::new(),
        level: false,
        clock_hz: u64::from(clock_hz.get()),
        remainder: 0,
    };
    for block in decode(bytes).map_err(Error::Layout)? {
        match block.kind() {
            Kind::Pulses(pulses) => {
                output.set_level(false)?;
                for run in pulses.runs() {
                    if run.duration == 0 {
                        if run.count % 2 != 0 {
                            output.pulse(0)?;
                        }
                        continue;
                    }
                    for _ in 0..run.count {
                        output.pulse(run.duration)?;
                    }
                }
            }
            Kind::Data(data) => {
                output.set_level(data.high)?;
                if u64::from(data.bit_count) > MAX_SPANS as u64 {
                    return Err(Error::SpanLimit);
                }
                for bit in data.bits() {
                    for duration in data.symbol(bit) {
                        output.pulse(u32::from(duration))?;
                    }
                }
                if data.tail != 0 {
                    output.pulse(u32::from(data.tail))?;
                }
            }
            Kind::Pause { high, duration } => {
                let duration = output.scale(duration)?;
                output.push(TapeSpan::Level {
                    duration,
                    level: high,
                })?;
                output.level = high;
            }
            Kind::Stop { only_48k } if !only_48k || stop_on_48k => output.push(TapeSpan::Stop)?,
            _ => {}
        }
    }
    Ok(output.spans)
}

struct Stream {
    spans: Vec<TapeSpan>,
    level: bool,
    clock_hz: u64,
    remainder: u64,
}

impl Stream {
    fn scale(&mut self, duration: u32) -> Result<u32, Error> {
        let scaled = u64::from(duration) * self.clock_hz + self.remainder;
        self.remainder = scaled % u64::from(REFERENCE_HZ);
        u32::try_from(scaled / u64::from(REFERENCE_HZ)).map_err(|_| Error::DurationOverflow)
    }

    fn push(&mut self, span: TapeSpan) -> Result<(), Error> {
        if self.spans.len() >= MAX_SPANS {
            return Err(Error::SpanLimit);
        }
        self.spans.push(span);
        Ok(())
    }

    fn set_level(&mut self, level: bool) -> Result<(), Error> {
        if self.level != level {
            self.push(TapeSpan::Level { duration: 0, level })?;
            self.level = level;
        }
        Ok(())
    }

    fn pulse(&mut self, duration: u32) -> Result<(), Error> {
        let duration = self.scale(duration)?;
        self.push(TapeSpan::Pulse(duration))?;
        self.level = !self.level;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TapePlayer;
    use format198x_sinclair_zx_spectrum_pzx::{Block, encode};

    fn tape(blocks: &[([u8; 4], &[u8])]) -> Vec<u8> {
        let validated = [Block::new(*b"PZXT", &[1, 0]).expect("header")]
            .into_iter()
            .chain(
                blocks
                    .iter()
                    .map(|&(tag, data)| Block::new(tag, data).expect("payload")),
            )
            .collect::<Vec<_>>();
        encode(&validated).expect("tape")
    }

    #[test]
    fn absolute_block_levels_and_zero_edges_reach_the_player() {
        let bytes = tape(&[
            (*b"PULS", &[1, 0, 3, 0x80, 0, 0, 2, 0]),
            // Initially high, one '1' bit consisting of three high T-states.
            (*b"DATA", &[1, 0, 0, 0x80, 2, 0, 0, 1, 3, 0, 0x80]),
            (*b"PAUS", &[5, 0, 0, 0x80]),
        ]);
        let mut player = TapePlayer::new();
        player.load_stream(
            to_stream(&bytes, NonZeroU32::new(REFERENCE_HZ).expect("clock"), false).expect("spans"),
        );
        player.play();
        assert!(!player.ear_level());
        player.advance_tstates(1);
        assert!(
            !player.ear_level(),
            "one normal edge and three zero edges cancel"
        );
        player.advance_tstates(2);
        assert!(player.ear_level(), "DATA starts high");
        player.advance_tstates(3);
        assert!(
            !player.ear_level(),
            "DATA tail follows the final symbol edge"
        );
        player.advance_tstates(2);
        assert!(player.ear_level(), "PAUS specifies its own level");
        player.advance_tstates(5);
        assert!(!player.is_playing());
    }

    #[test]
    fn stops_conditionally_and_continues_with_fractional_timing() {
        let bytes = tape(&[
            (*b"PULS", &[2, 0]),
            (*b"BRWS", b"side B"),
            (*b"STOP", &[1, 0]),
            (*b"PAUS", &[2, 0, 0, 0x80]),
        ]);
        let hz = NonZeroU32::new(2_800_000).expect("clock");
        let extended = to_stream(&bytes, hz, false).expect("128K");
        assert_eq!(
            extended,
            [
                TapeSpan::Pulse(1),
                TapeSpan::Level {
                    duration: 2,
                    level: true
                }
            ]
        );
        let mut player = TapePlayer::new();
        player.load_stream(to_stream(&bytes, hz, true).expect("48K"));
        player.play();
        player.advance_tstates(1);
        assert!(!player.is_playing());
        player.play();
        assert_eq!(player.span_countdown(), 2);
        assert!(player.ear_level());
    }

    #[test]
    fn rejects_malformed_and_excessive_expansion() {
        let hz = NonZeroU32::new(REFERENCE_HZ).expect("clock");
        assert_eq!(
            to_stream(b"PZXT", hz, true),
            Err(Error::Layout(LayoutError::Truncated { offset: 0 }))
        );
        let compressed = [0xff, 0xff, 1, 0].repeat(123);
        assert_eq!(
            to_stream(&tape(&[(*b"PULS", &compressed)]), hz, true),
            Err(Error::SpanLimit)
        );
    }
}
