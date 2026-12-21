//! Keeps a recording made at a steady picture quality from growing without limit: film grain or a
//! game would take many times the bits of a normal screen.

use windows::Win32::Media::MediaFoundation::{
    CODECAPI_AVEncCommonQuality, ICodecAPI, IMFSinkWriter, MF_SINK_WRITER_STATISTICS,
};
use windows::Win32::System::Variant::VARIANT;
use windows_core::{Interface, GUID};

/// Picture quality asked of a hardware encoder, 0 to 100. At 75 small text is at least as sharp as
/// with the fixed rate used before, on still and on moving screens (NVIDIA and AMD measured).
pub(crate) const QUALITY: u32 = 75;
/// The lowest quality a very busy picture gets.
const WORST: u32 = 30;
/// Seconds of bits a short busy moment may take beyond the limit before the quality drops.
const FREE_SECS: f64 = 1.0;
/// Quality lost for each further second of bits beyond the limit.
const DROP_PER_SEC: f64 = 20.0;
/// The most the debt grows: one second past the worst quality. Beyond that the picture would stay
/// at the worst long after the screen calms down.
const MOST_SECS: f64 = FREE_SECS + (QUALITY - WORST) as f64 / DROP_PER_SEC + 1.0;

/// Seconds of bits beyond the limit, in and out of which the recording flows.
#[derive(Default)]
struct Debt(f64);

impl Debt {
    /// Adds `bytes` written over `secs`, then says which quality the next pictures get.
    fn after(&mut self, bytes: u64, secs: f64, limit_bps: u32) -> u32 {
        self.0 = (self.0 + bytes as f64 * 8.0 / f64::from(limit_bps) - secs).clamp(0.0, MOST_SECS);
        let drop = (self.0 - FREE_SECS).max(0.0) * DROP_PER_SEC;
        (f64::from(QUALITY) - drop).max(f64::from(WORST)) as u32
    }
}

/// Watches the size of the file being written and turns the quality down while it is over the limit.
pub(crate) struct RateLimit {
    encoder: ICodecAPI,
    limit_bps: u32,
    debt: Debt,
    quality: u32,
    bytes: u64,
    at_100ns: i64,
}

impl RateLimit {
    /// `None` = the encoder of `stream` takes no changes while it runs.
    pub(crate) fn new(writer: &IMFSinkWriter, stream: u32, limit_bps: u32) -> Option<Self> {
        let mut raw = std::ptr::null_mut();
        // SAFETY: asks the live writer for its encoder's settings interface; on success `raw` is
        // one reference to it, which `from_raw` takes over.
        let encoder = unsafe {
            writer
                .GetServiceForStream(stream, &GUID::zeroed(), &ICodecAPI::IID, &mut raw)
                .ok()?;
            if raw.is_null() {
                return None;
            }
            ICodecAPI::from_raw(raw)
        };
        let mut this = Self {
            encoder,
            limit_bps,
            debt: Debt::default(),
            quality: 0,
            bytes: 0,
            at_100ns: 0,
        };
        this.set_quality(QUALITY).then_some(this)
    }

    /// Call before each picture.
    pub(crate) fn update(&mut self, writer: &IMFSinkWriter, stream: u32) {
        let mut now = MF_SINK_WRITER_STATISTICS {
            cb: std::mem::size_of::<MF_SINK_WRITER_STATISTICS>() as u32,
            ..Default::default()
        };
        // SAFETY: reads the live writer's counters into a local of the size given in `cb`.
        let read = unsafe { writer.GetStatistics(stream, &mut now) };
        if read.is_err() || now.llLastTimestampProcessed <= self.at_100ns {
            return;
        }
        let bytes = now.qwByteCountProcessed.saturating_sub(self.bytes);
        let secs = (now.llLastTimestampProcessed - self.at_100ns) as f64 / 1e7;
        self.bytes = now.qwByteCountProcessed;
        self.at_100ns = now.llLastTimestampProcessed;
        let wanted = self.debt.after(bytes, secs, self.limit_bps);
        if wanted != self.quality {
            self.set_quality(wanted);
        }
    }

    fn set_quality(&mut self, quality: u32) -> bool {
        let value = VARIANT::from(quality);
        // SAFETY: sets a number on the live encoder.
        let set = unsafe { self.encoder.SetValue(&CODECAPI_AVEncCommonQuality, &value) }.is_ok();
        if set {
            self.quality = quality;
        }
        set
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMIT: u32 = 16_000_000;
    /// Bytes of one picture at 60 a second that make `share` of the limit.
    fn picture(share: f64) -> u64 {
        (f64::from(LIMIT) / 8.0 / 60.0 * share) as u64
    }

    #[test]
    fn rate_limit_leaves_normal_screens_and_short_bursts_alone() {
        let mut debt = Debt::default();
        for _ in 0..600 {
            assert_eq!(debt.after(picture(0.9), 1.0 / 60.0, LIMIT), QUALITY);
        }
        for _ in 0..30 {
            assert_eq!(debt.after(picture(2.5), 1.0 / 60.0, LIMIT), QUALITY);
        }
    }

    #[test]
    fn rate_limit_settles_at_the_limit_and_recovers() {
        // A picture that takes four times the limit at full quality and halves every 11 steps.
        let (mut debt, mut quality, mut last) = (Debt::default(), QUALITY, 0);
        for n in 0..1200 {
            let share = 4.0 * 2f64.powf(-f64::from(QUALITY - quality) / 11.0);
            quality = debt.after(picture(share), 1.0 / 60.0, LIMIT);
            if n >= 600 {
                last += picture(share);
            }
        }
        let mbps = last as f64 * 8.0 / 10.0 / 1e6;
        assert!((15.0..17.0).contains(&mbps), "{mbps} Mbps");
        for _ in 0..240 {
            quality = debt.after(picture(0.1), 1.0 / 60.0, LIMIT);
        }
        assert_eq!(quality, QUALITY);
    }

    #[test]
    fn rate_limit_recovers_soon_after_a_long_overrun() {
        let mut debt = Debt::default();
        // A minute far over the limit, even at the worst quality.
        for _ in 0..3600 {
            debt.after(picture(10.0), 1.0 / 60.0, LIMIT);
        }
        // Five calm seconds later the picture is sharp again.
        let mut quality = WORST;
        for _ in 0..300 {
            quality = debt.after(picture(0.1), 1.0 / 60.0, LIMIT);
        }
        assert_eq!(quality, QUALITY);
    }

    #[test]
    fn rate_limit_never_goes_below_the_worst_quality() {
        let mut debt = Debt::default();
        assert_eq!(debt.after(u64::from(LIMIT) * 10, 1.0, LIMIT), WORST);
    }
}
