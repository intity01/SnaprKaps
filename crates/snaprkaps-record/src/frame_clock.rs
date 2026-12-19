//! Recording clock shared by video and audio: active time (pauses removed) and the fixed frame
//! grid that video frames land on. Pure, so the timing rules are unit-tested without a screen.

/// Time spent recording, not counting pauses. Video pts and audio pts both come from this value.
#[derive(Debug, Default, Clone, Copy)]
pub struct ActiveTime {
    active_ns: u128,
    last_ns: Option<u128>,
    /// Whether the time since `last_ns` is paused time (the state seen at the last tick).
    last_paused: bool,
}

impl ActiveTime {
    /// Advance to the monotonic time `now_ns`; while `paused` the time does not count.
    pub fn tick(&mut self, now_ns: u128, paused: bool) -> u128 {
        // The time since the last tick belongs to the state seen then: recording time before a
        // pause still counts, and paused time before a resume does not.
        if let Some(last) = self.last_ns {
            if !self.last_paused {
                self.active_ns += now_ns.saturating_sub(last);
            }
        }
        self.last_ns = Some(now_ns);
        self.last_paused = paused;
        self.active_ns
    }

    pub fn ns(&self) -> u128 {
        self.active_ns
    }

    /// While recording (not paused): how long until active time reaches `target_ns`. Ticks the
    /// clock as running, so the first call after a resume starts counting again.
    pub fn wait_until(&mut self, target_ns: u128, now_ns: u128) -> u128 {
        target_ns.saturating_sub(self.tick(now_ns, false))
    }
}

/// Fixed-rate frame grid. Slot `n` starts at `n * period`; a frame grabbed at active time `t`
/// belongs to slot `floor(t / period)`. Slots passed over while encoding was busy are dropped
/// (counted), so the file keeps real speed instead of sending the same frame again later.
#[derive(Debug, Clone, Copy)]
pub struct FrameClock {
    period_ns: u128,
    next_slot: u64,
    dropped: u64,
}

impl FrameClock {
    pub fn new(fps: u32) -> Self {
        Self {
            period_ns: 1_000_000_000 / u128::from(fps.max(1)),
            next_slot: 0,
            dropped: 0,
        }
    }

    /// Active time at which the next frame is due.
    pub fn due_ns(&self) -> u128 {
        u128::from(self.next_slot) * self.period_ns
    }

    /// Active time at which `slot` starts.
    pub fn slot_start_ns(&self, slot: u64) -> u128 {
        u128::from(slot) * self.period_ns
    }

    /// Claim the slot for a frame grabbed at active time `active_ns`, or `None` when it is too
    /// early for the next slot.
    pub fn take(&mut self, active_ns: u128) -> Option<u64> {
        let slot = (active_ns / self.period_ns) as u64;
        if slot < self.next_slot {
            return None;
        }
        self.dropped += slot - self.next_slot;
        self.next_slot = slot + 1;
        Some(slot)
    }

    /// Frames skipped because the previous one took longer than a frame to encode.
    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    /// Slots handed out so far (the length of the video in frames).
    pub fn slots(&self) -> u64 {
        self.next_slot
    }
}

/// Presentation time of `slot` in 100 ns units, exact for any fps (no per-frame rounding drift).
pub fn slot_pts_100ns(slot: u64, fps: u32) -> i64 {
    ((u128::from(slot) * 10_000_000) / u128::from(fps.max(1))) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: u128 = 1_000_000;

    #[test]
    fn frame_clock_lands_frames_on_the_grid_from_real_time() {
        let mut c = FrameClock::new(30);
        assert_eq!(c.take(0), Some(0));
        // Too early for slot 1 (33.3 ms): nothing to write yet.
        assert_eq!(c.take(20 * MS), None);
        assert_eq!(c.due_ns(), 33_333_333);
        assert_eq!(c.take(34 * MS), Some(1));
        assert_eq!(c.take(67 * MS), Some(2));
        assert_eq!(c.dropped(), 0);
    }

    #[test]
    fn frame_clock_drops_and_counts_slots_it_was_too_slow_for() {
        let mut c = FrameClock::new(60);
        assert_eq!(c.take(0), Some(0));
        // Encoding the first frame took 40 ms: slots 1 is gone, the frame goes to slot 2.
        assert_eq!(c.take(40 * MS), Some(2));
        assert_eq!(c.dropped(), 1);
        assert_eq!(c.slots(), 3);
    }

    #[test]
    fn frame_clock_pts_follow_the_grid_without_drift() {
        assert_eq!(slot_pts_100ns(1, 30), 333_333);
        assert_eq!(slot_pts_100ns(3, 30), 1_000_000);
        // 10 minutes at 60 fps is exactly 600 s.
        assert_eq!(slot_pts_100ns(36_000, 60), 6_000_000_000);
    }

    #[test]
    fn av_clock_pause_is_removed_for_video_and_audio_alike() {
        let mut t = ActiveTime::default();
        t.tick(1_000 * MS, false);
        t.tick(1_500 * MS, false);
        // Pause seen at 2.0 s: the 0.5 s recorded before it still counts.
        assert_eq!(t.tick(2_000 * MS, true), 1_000 * MS);
        t.tick(3_000 * MS, true);
        // Resume seen at 3.5 s: none of the paused 1.5 s counts.
        assert_eq!(t.tick(3_500 * MS, false), 1_000 * MS);
        assert_eq!(t.tick(3_600 * MS, false), 1_100 * MS);
        // The video slot and the audio sample count are both derived from this one value.
        let mut c = FrameClock::new(30);
        let slot = c.take(t.ns()).unwrap_or(0);
        let video_s = slot_pts_100ns(slot, 30) as f64 / 1e7;
        let audio_s = (t.ns() * 48_000 / 1_000_000_000) as f64 / 48_000.0;
        assert!((video_s - audio_s).abs() < 1.0 / 30.0);
    }

    /// The recording loop's own steps: wait for the next slot, pause before it is due, resume.
    /// The wait must run out after the resume, or the file would end at the pause.
    #[test]
    fn av_clock_resume_after_pause_reaches_the_next_slot() {
        let mut t = ActiveTime::default();
        let mut c = FrameClock::new(30);
        t.tick(0, false);
        assert_eq!(c.take(t.ns()), Some(0));
        // 10 ms in, slot 1 (33.3 ms) is not due yet; then the user pauses for 2 s.
        assert!(t.wait_until(c.due_ns(), 10 * MS) > 0);
        t.tick(12 * MS, true);
        t.tick(2_000 * MS, true);
        // Resumed at 2.012 s: the slot falls due 21.3 ms of recording later, not never.
        assert!(t.wait_until(c.due_ns(), 2_012 * MS) > 0);
        assert_eq!(t.wait_until(c.due_ns(), 2_034 * MS), 0);
        assert_eq!(c.take(t.ns()), Some(1));
        assert_eq!(t.ns(), 34 * MS);
    }
}
