//! Playback state for the native viewer, based on local design notes.
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Transport {
    pub frame: usize,
    pub last: usize,
    pub playing: bool,
    pub speed: f64,
    remainder: u128,
}

impl Transport {
    pub fn new(count: usize, requested: usize, play: bool) -> Self {
        let last = count.saturating_sub(1);
        let frame = requested.min(last);
        Self {
            frame,
            last,
            playing: play && count > 1 && frame < last,
            speed: 1.0,
            remainder: 0,
        }
    }

    pub fn seek(&mut self, frame: usize) {
        self.frame = frame.min(self.last);
        self.remainder = 0;
        if self.frame == self.last {
            self.playing = false;
        }
    }

    pub fn step(&mut self, amount: isize) {
        self.seek(self.frame.saturating_add_signed(amount));
    }

    pub fn toggle(&mut self) {
        if self.playing {
            self.playing = false;
        } else if self.frame < self.last {
            self.playing = true;
        }
    }

    pub fn advance(&mut self, elapsed: Duration) -> bool {
        if !self.playing {
            return false;
        }
        let rate = (300.0 * self.speed).round() as u128;
        let total = self
            .remainder
            .saturating_add(elapsed.as_nanos().saturating_mul(rate));
        let steps = usize::try_from(total / 1_000_000_000).unwrap_or(usize::MAX);
        self.remainder = total % 1_000_000_000;
        let previous = self.frame;
        self.frame = self.frame.saturating_add(steps).min(self.last);
        if self.frame == self.last {
            self.playing = false;
            self.remainder = 0;
        }
        self.frame != previous
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_time_and_fractional_frames_are_preserved() {
        let mut t = Transport::new(1000, 0, true);
        assert!(!t.advance(Duration::from_millis(1)));
        assert!(t.advance(Duration::from_millis(9)));
        assert_eq!(t.frame, 3);
        t.speed = 2.0;
        t.advance(Duration::from_millis(100));
        assert_eq!(t.frame, 63);
    }

    #[test]
    fn seeking_clamps_and_end_stops_playback() {
        let mut t = Transport::new(5, 0, true);
        t.step(-1);
        assert_eq!(t.frame, 0);
        t.advance(Duration::from_secs(1));
        assert_eq!(t.frame, 4);
        assert!(!t.playing);
        t.seek(100);
        t.toggle();
        assert!(!t.playing);
        t.seek(2);
        t.toggle();
        assert!(t.playing);
    }

    #[test]
    fn fractional_speed_accumulates_and_extreme_duration_stops_at_end() {
        let mut t = Transport::new(1000, 0, true);
        t.speed = 0.5;
        for _ in 0..1000 {
            t.advance(Duration::from_millis(1));
        }
        assert_eq!(t.frame, 150);
        t.advance(Duration::MAX);
        assert_eq!(t.frame, 999);
        assert!(!t.playing);
    }
}
