//! Adapt Compressed Square Wave recordings to the caller's tape clock.

use crate::TapeSpan;
use format198x_csw::{Error as LayoutError, SIGNATURE, decode_with_limit};
use std::{fmt, num::NonZeroU32};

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
            Self::Layout(error) => write!(f, "{error}"),
            Self::SpanLimit => f.write_str("CSW exceeds the tape playback expansion limit"),
            Self::DurationOverflow => {
                f.write_str("CSW pulse exceeds the tape playback clock range")
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Layout(error) => Some(error),
            _ => None,
        }
    }
}

/// Recognise the CSW file signature without interpreting its version or data.
#[must_use]
pub fn is_csw(bytes: &[u8]) -> bool {
    bytes.starts_with(SIGNATURE)
}

/// Convert a CSW recording to tape spans at the caller's clock rate.
///
/// Fractions carry across pulses, so every edge lands on the floor of its
/// cumulative time in ticks. Pulses that scale to zero still toggle the
/// level when the player reaches them.
///
/// # Errors
///
/// Returns an error for an invalid recording, too many spans, or a pulse
/// duration that does not fit the player's clock representation.
pub fn to_stream(bytes: &[u8], clock_hz: NonZeroU32) -> Result<Vec<TapeSpan>, Error> {
    let recording = decode_with_limit(bytes, MAX_SPANS).map_err(|error| match error {
        LayoutError::PulseLimit { .. } => Error::SpanLimit,
        _ => Error::Layout(error),
    })?;
    let set_high = recording.initial_high() && recording.pulse_count() != 0;
    if recording.pulse_count() > MAX_SPANS - usize::from(set_high) {
        return Err(Error::SpanLimit);
    }

    let mut spans = Vec::with_capacity(recording.pulse_count() + usize::from(set_high));
    if set_high {
        spans.push(TapeSpan::Level {
            duration: 0,
            level: true,
        });
    }
    let rate = u64::from(recording.sample_rate().get());
    let clock = u64::from(clock_hz.get());
    let mut remainder = 0;
    for samples in recording.pulse_lengths() {
        let scaled = u64::from(samples.get()) * clock + remainder;
        remainder = scaled % rate;
        let ticks = u32::try_from(scaled / rate).map_err(|_| Error::DurationOverflow)?;
        spans.push(TapeSpan::Pulse(ticks));
    }
    Ok(spans)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TapePlayer;

    fn tape(minor: u8, rate: u16, flags: u8, pulses: &[u8]) -> Vec<u8> {
        let mut bytes = SIGNATURE.to_vec();
        bytes.extend([1, minor]);
        bytes.extend(rate.to_le_bytes());
        bytes.extend([1, flags, 0, 0, 0]);
        bytes.extend_from_slice(pulses);
        bytes
    }

    #[test]
    fn fractional_timing_reaches_the_cumulative_edge_positions() {
        let bytes = tape(1, 3, 1, &[1, 1, 1, 1]);
        let hz = NonZeroU32::new(5).expect("clock");
        assert!(is_csw(&bytes));
        assert!(!is_csw(b"PZXT"));
        let mut player = TapePlayer::new();
        player.load_stream(to_stream(&bytes, hz).expect("spans"));
        player.play();
        let mut edges = Vec::new();
        assert!(player.ear_level());
        for tick in 1..=6 {
            let old = player.ear_level();
            player.advance_tstates(1);
            if old != player.ear_level() {
                edges.push(tick);
            }
        }
        assert_eq!(edges, [1, 3, 5, 6]);
        assert!(!player.is_playing());
    }

    #[test]
    fn sub_tick_edges_preserve_parity_at_the_next_observed_level() {
        let hz = NonZeroU32::new(1).expect("clock");
        let bytes = tape(0, 3, 1, &[3, 1, 2, 3]);
        let mut player = TapePlayer::new();
        player.load_stream(to_stream(&bytes, hz).expect("spans"));
        player.play();
        assert!(!player.ear_level(), "v1.00 starts low");
        player.advance_tstates(1);
        assert!(!player.ear_level(), "two coincident edges cancel");
        player.advance_tstates(1);
        assert!(player.ear_level());
        player.advance_tstates(1);
        assert!(!player.is_playing());
    }

    #[test]
    fn both_v2_encodings_reach_the_same_edges_after_a_pause() {
        let hz = NonZeroU32::new(5).expect("clock");
        let rle = [1, 0, 0, 1, 0, 0, 2];
        // Python zlib.compress(bytes([1, 0, 0, 1, 0, 0, 2])).
        let zrle = [
            0x78, 0x9c, 0x63, 0x64, 0x60, 0x60, 0x64, 0x60, 0x60, 2, 0, 0, 0x14, 0, 5,
        ];
        for (kind, payload) in [(1, rle.as_slice()), (2, zrle.as_slice())] {
            let mut bytes = SIGNATURE.to_vec();
            bytes.extend([2, 0]);
            bytes.extend(3u32.to_le_bytes());
            bytes.extend(3u32.to_le_bytes());
            bytes.extend([kind, 1, 0]);
            bytes.extend([0; 16]);
            bytes.extend_from_slice(payload);

            let mut player = TapePlayer::new();
            player.load_stream(to_stream(&bytes, hz).expect("v2 spans"));
            player.play();
            assert!(player.ear_level(), "initial polarity");
            let mut edges = Vec::new();
            for tick in 1..=431 {
                if tick == 200 {
                    player.stop();
                    let paused = player.clone();
                    player.advance_tstates(50);
                    assert_eq!(player, paused);
                    player.play();
                }
                let old = player.ear_level();
                player.advance_tstates(1);
                if old != player.ear_level() {
                    edges.push(tick);
                }
            }
            assert_eq!(edges, [1, 428, 431], "compression {kind}");
            assert!(!player.is_playing());
        }
    }

    #[test]
    fn rejects_invalid_or_excessive_playback_data() {
        let hz = NonZeroU32::new(2).expect("clock");
        let empty = tape(1, 1, 1, &[]);
        assert_eq!(to_stream(&empty, hz), Ok(Vec::new()));
        assert_eq!(
            to_stream(SIGNATURE, hz),
            Err(Error::Layout(LayoutError::TruncatedHeader))
        );
        let bytes = tape(1, 1, 0, &[0, 255, 255, 255, 255]);
        assert_eq!(to_stream(&bytes, hz), Err(Error::DurationOverflow));
        let bytes = tape(1, 1, 1, &vec![1; MAX_SPANS]);
        assert_eq!(to_stream(&bytes, hz), Err(Error::SpanLimit));
    }
}
