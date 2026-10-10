// The NTSC NES uses a hardware master clock of approximately
// 236.25 MHz / 11 = 21.477272 MHz. The PPU advances one dot
// every four master-clock periods, so its dot frequency is:
//
//     (236,250,000 / 11) / 4
//       = 59,062,500 / 11
//       = 5,369,318.18 PPU dots per second
//
// The numerator is written separately so the pacer can retain the exact
// rational frequency instead of rounding the dot duration to whole
// nanoseconds too early. The CPU clock is master / 12, which is why one
// NTSC CPU cycle corresponds to three PPU dots.
// The 5,369,318.18 PPU dots per second is the PPU frequency for NTSC
// And 1 / 5,369,318.18 = 0.00000018624 seconds per PPU dot or 186.24 nanoseconds per PPU dot for NTSC NES
const NTSC_PPU_DOT_HZ_NUMERATOR: u128 =
    59_062_500;

const NTSC_PPU_DOT_HZ_DENOMINATOR: u128 =
    11;

// Nanoseconds are used as the host-pacer time unit. u128 keeps the
// intermediate multiplication and division exact for long-running timing
// calculations before the result is converted to std::time::Duration.
const NANOS_PER_SECOND: u128 =
    1_000_000_000;


use std::time::{
    Duration,
    Instant,
};

pub fn ntsc_ppu_dots_to_duration(
    dots: u64,
) -> Duration {
    let nanoseconds =
        u128::from(dots)
            * NTSC_PPU_DOT_HZ_DENOMINATOR
            * NANOS_PER_SECOND
            / NTSC_PPU_DOT_HZ_NUMERATOR;

    Duration::from_nanos(
        nanoseconds as u64,
    )
}

struct PerformanceStats {
    frame_count: u64,
    last_report:
        Instant,
}

#[derive(Debug)]
pub struct HostPacer {
    host_origin:
        Option<Instant>,

    ppu_origin:
        u64,

    enabled:
        bool,
}

impl Default for HostPacer {
    fn default() -> Self {
        Self::new()
    }
}

impl HostPacer {
    pub fn new() -> Self {
        Self {
            host_origin:
                None,

            ppu_origin:
                0,

            enabled:
                true,
        }
    }

    pub fn reset(
        &mut self,
    ) {
        self.host_origin =
            None;

        self.ppu_origin =
            0;
    }

    pub fn set_enabled(
        &mut self,
        enabled: bool,
    ) {
        self.enabled =
            enabled;

        self.reset();
    }

    fn target_instant(
        &self,
        current_ppu_cycles: u64,
    ) -> Option<Instant> {
        let origin =
            self.host_origin?;

        let elapsed_ppu_cycles =
            current_ppu_cycles
                .saturating_sub(
                    self.ppu_origin,
                );

        let emulated_duration =
            ntsc_ppu_dots_to_duration(
                elapsed_ppu_cycles,
            );

        origin.checked_add(
            emulated_duration,
        )
    }

    pub fn sync(
        &mut self,
        current_ppu_cycles: u64,
    ) {
        if !self.enabled {
            return;
        }

        if self.host_origin.is_none() {
            self.host_origin =
                Some(
                    Instant::now(),
                );

            self.ppu_origin =
                current_ppu_cycles;

            return;
        }

        let Some(target) =
            self.target_instant(
                current_ppu_cycles,
            )
        else {
            return;
        };

        let now =
            Instant::now();

        if target > now {
            std::thread::sleep(
                target.duration_since(
                    now,
                ),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ntsc_ppu_dots_to_duration;
    use std::time::Duration;

    fn elapsed_emulated_duration(
        current_ppu_cycles: u64,
        origin_ppu_cycles: u64,
    ) -> Duration {
        ntsc_ppu_dots_to_duration(
            current_ppu_cycles
                .saturating_sub(
                    origin_ppu_cycles,
                ),
        )
    }

    #[test]
    fn ntsc_ppu_clock_conversion_exact_for_eleven_seconds() {
        assert_eq!(
            ntsc_ppu_dots_to_duration(
                59_062_500,
            ),
            Duration::from_secs(11)
        );
    }

    #[test]
    fn ntsc_duration_frame_in_milliseconds_is_around_16_6_ms() {
        let normal =
            ntsc_ppu_dots_to_duration(
                89_342,
            );

        let short =
            ntsc_ppu_dots_to_duration(
                89_341,
            );

        assert!(
            normal
                > Duration::from_millis(16)
        );

        assert!(
            normal
                < Duration::from_millis(17)
        );

        assert!(
            short < normal
        );
    }

    #[test]
    fn emulated_duration_using_difference_of_ppu_clock() {
        let duration =
            elapsed_emulated_duration(
                1_000_100,
                1_000_000,
            );

        assert_eq!(
            duration,
            ntsc_ppu_dots_to_duration(
                100,
            )
        );
    }

}
