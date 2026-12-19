//! The last few captured frames with the time Windows drew them, so the recorder can take the frame
//! drawn closest to each video slot instead of whichever arrived last (arrival is late by a
//! varying part of a screen refresh, which made frame spacing uneven).

use std::collections::VecDeque;

/// Frames kept at once. The capture pool needs one more free buffer than this to keep delivering.
pub const KEPT_FRAMES: usize = 3;

pub struct FrameStore<T> {
    frames: VecDeque<(T, i64)>,
}

impl<T> Default for FrameStore<T> {
    fn default() -> Self {
        Self {
            frames: VecDeque::with_capacity(KEPT_FRAMES + 1),
        }
    }
}

impl<T> FrameStore<T> {
    /// Keep `frame` drawn at `time` (100 ns units); returns the frame that no longer fits, for the
    /// caller to close.
    pub fn push(&mut self, frame: T, time: i64) -> Option<T> {
        self.frames.push_back((frame, time));
        if self.frames.len() > KEPT_FRAMES {
            return self.frames.pop_front().map(|(f, _)| f);
        }
        None
    }

    /// Take the frame drawn closest to `target`; frames drawn before it are returned to be closed,
    /// newer ones stay for the next slot.
    pub fn take_nearest(&mut self, target: i64) -> (Option<(T, i64)>, Vec<T>) {
        let best = self
            .frames
            .iter()
            .enumerate()
            .min_by_key(|(_, (_, t))| (t - target).unsigned_abs())
            .map(|(i, _)| i);
        let Some(best) = best else {
            return (None, Vec::new());
        };
        // Usually empty (no allocation); otherwise a few frame handles to close.
        let older: Vec<T> = self.frames.drain(..best).map(|(f, _)| f).collect();
        (self.frames.pop_front(), older)
    }

    /// Take every frame (to close them).
    pub fn drain_all(&mut self) -> Vec<T> {
        self.frames.drain(..).map(|(f, _)| f).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_clock_takes_the_frame_drawn_nearest_the_slot_time() {
        let mut s = FrameStore::default();
        // A 144 Hz screen: frames drawn every 69_444 (100 ns units).
        for (i, t) in [0i64, 69_444, 138_889].into_iter().enumerate() {
            assert!(s.push(i, t).is_none());
        }
        let (picked, older) = s.take_nearest(80_000);
        assert_eq!(picked, Some((1, 69_444)));
        assert_eq!(older, vec![0]);
        // The newer frame stays for the next slot.
        let (next, _) = s.take_nearest(i64::MAX);
        assert_eq!(next, Some((2, 138_889)));
    }

    #[test]
    fn frame_clock_store_keeps_only_the_newest_few() {
        let mut s = FrameStore::default();
        let mut closed = Vec::new();
        for i in 0..5i64 {
            closed.extend(s.push(i, i * 10));
        }
        assert_eq!(closed, vec![0, 1]);
        let (newest, older) = s.take_nearest(i64::MAX);
        assert_eq!(newest, Some((4, 40)));
        assert_eq!(older, vec![2, 3]);
        assert!(s.take_nearest(0).0.is_none());
        assert_eq!(s.drain_all().len(), 0);
    }
}
