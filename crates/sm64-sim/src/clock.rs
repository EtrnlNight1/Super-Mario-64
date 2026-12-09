//! Wall-clock scheduling for a nominal 30 Hz US simulation.
//!
//! This is host scheduling policy, not a model of N64 hardware timing. Each
//! scheduled step still calls `Runner::step` once, with no delta multiplier.

use std::time::Duration;

const NANOS_PER_SECOND: u128 = 1_000_000_000;
pub const TICKS_PER_SECOND: u32 = 30;
/// Bound catch-up after a debugger break or window stall (at most eight steps).
pub const MAX_FRAME_DELTA: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FramePlan {
    pub steps: u32,
    /// Blend previous/current presentation snapshots, never simulation state.
    pub alpha: f64,
    /// Wall time deliberately omitted by the host's stall policy.
    pub dropped_time: Duration,
}

/// Integer phase avoids rounding 1/30 second to an integral nanosecond duration.
/// Feed monotonic elapsed time (for example `Instant::elapsed`) once per frame.
#[derive(Debug, Default, Clone)]
pub struct FrameClock {
    phase: u128,
}

impl FrameClock {
    pub fn advance(&mut self, elapsed: Duration) -> FramePlan {
        let accepted = elapsed.min(MAX_FRAME_DELTA);
        self.phase += accepted.as_nanos() * u128::from(TICKS_PER_SECOND);
        let steps = (self.phase / NANOS_PER_SECOND) as u32;
        self.phase %= NANOS_PER_SECOND;
        FramePlan {
            steps,
            alpha: self.phase as f64 / NANOS_PER_SECOND as f64,
            dropped_time: elapsed - accepted,
        }
    }

    /// Use on pause/resume or level changes; also reset the caller's Instant and
    /// presentation snapshots so paused time and stale poses are not replayed.
    pub fn reset(&mut self) {
        self.phase = 0;
    }
}
