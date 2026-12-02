//! The optional paths of the scene's shaders (common.wgsl `SHADOW_PATH`…):
//! which of them the scene's pipelines are compiled with.
//!
//! A runtime test that a frame never passes still costs on Apple GPUs: the
//! compiler sizes the registers of the whole object shader for the code
//! behind it, and every object, terrain and sky fragment spills (1 to
//! 1.5 KB a thread on an M6; a skybox drew at 85 FPS with every path, 300
//! without the ones it did not use). The pipelines are compiled without the
//! paths no frame has used for a while ([`PathUse`]); a path a frame or the
//! settings need again is compiled back at once, on the pipeline worker
//! (renderer.rs `apply_settings`). Until it is there, its feature is not
//! drawn, as a soft shadow waits for its pipelines: each path is ANDed into
//! the runtime test of its feature, so a frame draws the same with or
//! without a path it does not use.

use std::time::{Duration, Instant};

/// A set of the optional paths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ShaderPaths(u8);

impl ShaderPaths {
    pub(crate) const NONE: Self = Self(0);
    /// The sun's shadow maps and the traced mask in their place.
    pub(crate) const SHADOW: Self = Self(1);
    /// The screen-space ambient occlusion, contact shadows and indirect
    /// light.
    pub(crate) const SCREEN: Self = Self(1 << 1);
    /// The ray-traced shadows, lights and indirect light.
    pub(crate) const TRACED: Self = Self(1 << 2);
    /// The reflection probes.
    pub(crate) const PROBE: Self = Self(1 << 3);
    /// The planar mirror.
    pub(crate) const MIRROR: Self = Self(1 << 4);
    /// The water effects (caustics, the light under the water).
    pub(crate) const WATER_FX: Self = Self(1 << 5);
    /// Aurora Weather's fog.
    pub(crate) const WEATHER: Self = Self(1 << 6);
    /// The debug views, the light tiles' and the NaN checks.
    pub(crate) const DEBUG: Self = Self(1 << 7);
    pub(crate) const ALL: Self = Self(u8::MAX);

    /// Each path, its constant in common.wgsl and its name in the log.
    const PATHS: [(Self, &'static str, &'static str); 8] = [
        (Self::SHADOW, "SHADOW_PATH", "shadow"),
        (Self::SCREEN, "SCREEN_PATH", "screen"),
        (Self::TRACED, "TRACED_PATH", "traced"),
        (Self::PROBE, "PROBE_PATH", "probe"),
        (Self::MIRROR, "MIRROR_PATH", "mirror"),
        (Self::WATER_FX, "WATER_FX_PATH", "water_fx"),
        (Self::WEATHER, "WEATHER_PATH", "weather"),
        (Self::DEBUG, "DEBUG_PATH", "debug"),
    ];

    pub(crate) fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// `self` with `path` when `on`.
    pub(crate) fn with(self, path: Self, on: bool) -> Self {
        if on { self | path } else { self }
    }

    /// The common shader with the paths outside `self` compiled out. A
    /// constant line not found leaves its path compiled in (the tests fail
    /// on it).
    pub(crate) fn apply<'a>(self, common: std::borrow::Cow<'a, str>) -> std::borrow::Cow<'a, str> {
        if self == Self::ALL {
            return common;
        }
        let mut s = common.into_owned();
        for (path, name, _) in Self::PATHS {
            if !self.contains(path) {
                s = s.replace(&format!("const {name}: bool = true;"), &format!("const {name}: bool = false;"));
            }
        }
        s.into()
    }

    /// The paths' names for the log: "all", "none" or a list.
    pub(crate) fn names(self) -> String {
        match self {
            Self::ALL => "all".to_owned(),
            Self::NONE => "none".to_owned(),
            _ => Self::PATHS
                .iter()
                .filter(|(p, ..)| self.contains(*p))
                .map(|(_, _, n)| *n)
                .collect::<Vec<_>>()
                .join(", "),
        }
    }
}

impl std::ops::BitOr for ShaderPaths {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl std::ops::BitOrAssign for ShaderPaths {
    fn bitor_assign(&mut self, other: Self) {
        self.0 |= other.0;
    }
}

/// How long a path no frame used stays compiled: a feature that comes and
/// goes (a mirror in view, the fog under a roof) does not compile the
/// pipelines again each time, and a feature switched off for a moment in
/// Preferences comes back at once.
const HOLD: Duration = Duration::from_secs(15);

/// `AURORA_SHADER_PATHS`: `all` keeps every path compiled in (as before the
/// paths followed the frames, for a comparison), a number of seconds (1 at
/// least) holds an unused path that long instead of [`HOLD`].
fn hold_from_env() -> Option<Duration> {
    static HOLD_ENV: std::sync::OnceLock<Option<Duration>> = std::sync::OnceLock::new();
    *HOLD_ENV.get_or_init(|| {
        let v = std::env::var("AURORA_SHADER_PATHS").ok()?;
        let v = v.trim();
        let hold = if v.eq_ignore_ascii_case("all") {
            Duration::MAX
        } else if let Ok(s) = v.parse::<f32>()
            && s.is_finite()
            && s >= 0.0
        {
            // (a frame's use must outlast the frame)
            Duration::from_secs_f32(s.max(1.0))
        } else {
            log::warn!("AURORA_SHADER_PATHS={v}: neither `all` nor seconds, ignored");
            return None;
        };
        log::info!("AURORA_SHADER_PATHS={v}: unused shader paths kept {hold:?}");
        Some(hold)
    })
}

/// When the frames last used each path.
pub(crate) struct PathUse {
    last: [Instant; 8],
    hold: Duration,
}

impl PathUse {
    /// Every path used `now`: the first pipelines have them all, the
    /// unused ones go once the hold is over.
    pub(crate) fn new(now: Instant) -> Self {
        Self::with_hold(now, hold_from_env().unwrap_or(HOLD))
    }

    fn with_hold(now: Instant, hold: Duration) -> Self {
        Self { last: [now; 8], hold }
    }

    /// `used` is needed `now`.
    pub(crate) fn note(&mut self, used: ShaderPaths, now: Instant) {
        for (i, (path, ..)) in ShaderPaths::PATHS.iter().enumerate() {
            if used.contains(*path) {
                self.last[i] = now;
            }
        }
    }

    /// The paths the pipelines should have `now`: those used within the
    /// hold.
    pub(crate) fn wanted(&self, now: Instant) -> ShaderPaths {
        ShaderPaths::PATHS
            .iter()
            .zip(self.last)
            .filter(|(_, last)| now.saturating_duration_since(*last) < self.hold)
            .fold(ShaderPaths::NONE, |set, ((path, ..), _)| set | *path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_path_has_its_line_in_common_wgsl() {
        let common = crate::common_shader_source();
        for (_, name, _) in ShaderPaths::PATHS {
            let line = format!("const {name}: bool = true;");
            assert_eq!(common.matches(&line).count(), 1, "common.wgsl must hold `{line}` once");
        }
    }

    #[test]
    fn apply_compiles_out_the_missing_paths_only() {
        let common = crate::common_shader_source();
        assert_eq!(ShaderPaths::ALL.apply(common.clone()), common);
        let lean = ShaderPaths::SHADOW | ShaderPaths::PROBE;
        let s = lean.apply(common.clone());
        assert!(s.contains("const SHADOW_PATH: bool = true;"));
        assert!(s.contains("const PROBE_PATH: bool = true;"));
        assert!(s.contains("const SCREEN_PATH: bool = false;"));
        assert!(s.contains("const DEBUG_PATH: bool = false;"));
        let none = ShaderPaths::NONE.apply(common);
        for (_, name, _) in ShaderPaths::PATHS {
            assert!(none.contains(&format!("const {name}: bool = false;")));
        }
    }

    #[test]
    fn names() {
        assert_eq!(ShaderPaths::ALL.names(), "all");
        assert_eq!(ShaderPaths::NONE.names(), "none");
        assert_eq!((ShaderPaths::SCREEN | ShaderPaths::WEATHER).names(), "screen, weather");
    }

    #[test]
    fn a_path_stays_for_the_hold_after_its_last_use() {
        let t0 = Instant::now();
        let hold = Duration::from_secs(10);
        let mut used = PathUse::with_hold(t0, hold);
        assert_eq!(used.wanted(t0), ShaderPaths::ALL);
        used.note(ShaderPaths::SHADOW, t0 + Duration::from_secs(5));
        assert_eq!(used.wanted(t0 + Duration::from_secs(9)), ShaderPaths::ALL);
        assert_eq!(used.wanted(t0 + Duration::from_secs(10)), ShaderPaths::SHADOW);
        assert_eq!(used.wanted(t0 + Duration::from_secs(15)), ShaderPaths::NONE);
        // needed again: at once
        used.note(ShaderPaths::MIRROR, t0 + Duration::from_secs(20));
        assert_eq!(used.wanted(t0 + Duration::from_secs(20)), ShaderPaths::MIRROR);
    }

    #[test]
    fn a_hold_without_end_keeps_every_path() {
        let t0 = Instant::now();
        let used = PathUse::with_hold(t0, Duration::MAX);
        assert_eq!(used.wanted(t0 + Duration::from_secs(3600)), ShaderPaths::ALL);
    }
}
