use crate::model::{self, DisplayMode, QuotaWindow, Snapshot};
use std::f64::consts::PI;
use tauri::image::Image;

const OUTER_RADIUS: f64 = 0.405;
const OUTER_WIDTH: f64 = 0.052;
const INNER_RADIUS: f64 = 0.255;
const INNER_WIDTH: f64 = 0.022;
const TRACK: [f64; 4] = [135.0, 148.0, 165.0, 95.0];
const CLOCK: [f64; 4] = [148.0, 196.0, 250.0, 255.0];
const MINT: [f64; 4] = [101.0, 220.0, 180.0, 255.0];
const AMBER: [f64; 4] = [251.0, 191.0, 100.0, 255.0];
const RED: [f64; 4] = [251.0, 113.0, 133.0, 255.0];
const STALE: [f64; 4] = [155.0, 163.0, 175.0, 140.0];

#[derive(Clone, Copy)]
struct ArcGeometry {
    upper: bool,
    gap: f64,
}

impl ArcGeometry {
    fn new(upper: bool) -> Self {
        // Cut back both ends of the 5 h arcs so they read as distinctly shorter at tray size.
        Self {
            upper,
            gap: if upper { 40.0_f64 } else { 9.0_f64 }.to_radians(),
        }
    }

    fn span(self) -> f64 {
        PI - 2.0 * self.gap
    }

    fn point(self, radius: f64, fraction: f64) -> (f64, f64) {
        let angle = self.gap + self.span() * fraction;
        (
            -radius * angle.cos(),
            (if self.upper { -1.0 } else { 1.0 }) * radius * angle.sin(),
        )
    }

    fn contains(self, x: f64, y: f64, radius: f64, width: f64, fraction: f64) -> bool {
        if fraction <= 0.0 || (x.hypot(y) - radius).abs() > width {
            return false;
        }
        let angle = (if self.upper { -y } else { y }).atan2(-x);
        let end = self.gap + self.span() * fraction;
        if angle >= self.gap && angle <= end {
            return true;
        }
        // Rounded endpoints, including tiny nonzero amounts; exactly zero stays empty.
        [self.point(radius, 0.0), self.point(radius, fraction)]
            .iter()
            .any(|(cx, cy)| (x - cx).hypot(y - cy) <= width)
    }
}

#[derive(Clone, Copy)]
struct WindowState {
    quota: Option<f64>,
    time: Option<f64>,
    color: [f64; 4],
}

impl WindowState {
    fn new(window: Option<&QuotaWindow>, mode: DisplayMode, timestamp: u64, stale: bool) -> Self {
        let Some(window) = window.filter(|_| !stale) else {
            return Self {
                quota: None,
                time: None,
                color: STALE,
            };
        };
        let time = (window.minutes > 0 && window.resets_at > timestamp).then(|| {
            (window.resets_at.saturating_sub(timestamp) as f64 / (window.minutes as f64 * 60.0))
                .clamp(0.0, 1.0)
        });
        Self {
            quota: Some(mode.percent(window.used) / 100.0),
            time,
            // Health always depends on actual consumption, not the chosen display mode.
            color: if window.used >= 90.0 {
                RED
            } else if window.used >= 75.0 {
                AMBER
            } else {
                MINT
            },
        }
    }
}

fn stale(snapshot: &Snapshot, timestamp: u64) -> bool {
    snapshot.error.is_some()
        || snapshot
            .usage
            .as_ref()
            .is_none_or(|u| model::is_stale(u, timestamp))
}

pub fn exhausted(snapshot: &Snapshot, timestamp: u64) -> bool {
    !stale(snapshot, timestamp)
        && snapshot.usage.as_ref().is_some_and(|usage| {
            usage
                .windows
                .iter()
                .any(|w| matches!(w.minutes, 300 | 10080) && w.used >= 100.0)
        })
}

struct Indicator {
    top: WindowState,
    bottom: WindowState,
    center: Option<[f64; 4]>,
}

impl Indicator {
    fn new(snapshot: &Snapshot, timestamp: u64) -> Self {
        let is_stale = stale(snapshot, timestamp);
        let window = |minutes| {
            snapshot
                .usage
                .as_ref()
                .and_then(|u| u.windows.iter().find(|w| w.minutes == minutes))
        };
        let top = WindowState::new(
            window(300),
            snapshot.settings.display_mode,
            timestamp,
            is_stale,
        );
        let bottom = WindowState::new(
            window(10080),
            snapshot.settings.display_mode,
            timestamp,
            is_stale,
        );
        let center = if exhausted(snapshot, timestamp) {
            Some(RED)
        } else if is_stale || (top.quota.is_none() && bottom.quota.is_none()) {
            Some(AMBER)
        } else {
            None
        };
        Self {
            top,
            bottom,
            center,
        }
    }

    fn sample(&self, x: f64, y: f64) -> [f64; 4] {
        if x.hypot(y) < 0.055 {
            if let Some(color) = self.center {
                return color;
            }
        }
        let upper = y < 0.0;
        let geometry = ArcGeometry::new(upper);
        let window = if upper { self.top } else { self.bottom };
        let mut color = [0.0; 4];
        if geometry.contains(x, y, OUTER_RADIUS, OUTER_WIDTH, 1.0) {
            color = if window.quota.is_none() { STALE } else { TRACK };
            if window
                .quota
                .is_some_and(|value| geometry.contains(x, y, OUTER_RADIUS, OUTER_WIDTH, value))
            {
                color = window.color;
            }
        }
        if geometry.contains(x, y, INNER_RADIUS, INNER_WIDTH, 1.0) {
            color = TRACK;
            if window
                .time
                .is_some_and(|value| geometry.contains(x, y, INNER_RADIUS, INNER_WIDTH, value))
            {
                color = CLOCK;
            }
        }
        color
    }
}

// Pure CPU rasterization, no browser, image codec, timers, or resident graphics engine.
pub fn render(snapshot: &Snapshot, size: u32, timestamp: u64) -> Image<'static> {
    let indicator = Indicator::new(snapshot, timestamp);
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let mut premultiplied = [0.0; 3];
            let mut alpha = 0.0;
            for sy in 0..3 {
                for sx in 0..3 {
                    let dx = (x as f64 + (sx as f64 + 0.5) / 3.0) / size as f64 - 0.5;
                    let dy = (y as f64 + (sy as f64 + 0.5) / 3.0) / size as f64 - 0.5;
                    let sample = indicator.sample(dx, dy);
                    alpha += sample[3];
                    for i in 0..3 {
                        premultiplied[i] += sample[i] * sample[3];
                    }
                }
            }
            let offset = ((y * size + x) * 4) as usize;
            if alpha > 0.0 {
                for i in 0..3 {
                    rgba[offset + i] = (premultiplied[i] / alpha).round() as u8;
                }
                rgba[offset + 3] = (alpha / 9.0).round() as u8;
            }
        }
    }
    Image::new_owned(rgba, size, size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Settings, Usage};

    fn snapshot(used: f64, mode: DisplayMode) -> Snapshot {
        Snapshot {
            locale: "en".into(),
            settings: Settings {
                display_mode: mode,
                ..Default::default()
            },
            usage: Some(Usage {
                windows: vec![
                    QuotaWindow {
                        used,
                        minutes: 300,
                        resets_at: 1000 + 9000,
                    },
                    QuotaWindow {
                        used: 36.0,
                        minutes: 10080,
                        resets_at: 1000 + 302400,
                    },
                ],
                credits: None,
                expires_at: None,
                account_id: None,
                updated_at: 1000,
            }),
            error: None,
            busy: None,
            last_prompt_at: None,
            next_prompt_at: None,
            pending_reset: false,
            autostart: false,
            logs: vec![],
        }
    }

    #[test]
    fn top_arcs_are_shorter_and_halves_have_a_visible_gap() {
        let top = ArcGeometry::new(true);
        let bottom = ArcGeometry::new(false);
        assert!(top.span() < bottom.span() * 2.0 / 3.0);
        for (radius, width) in [(OUTER_RADIUS, OUTER_WIDTH), (INNER_RADIUS, INNER_WIDTH)] {
            for x in [-radius, radius] {
                assert!(!top.contains(x, 0.0, radius, width, 1.0));
                assert!(!bottom.contains(x, 0.0, radius, width, 1.0));
            }
        }
    }

    #[test]
    fn quota_mode_does_not_invert_reset_time() {
        let used = Indicator::new(&snapshot(39.0, DisplayMode::Used), 1000);
        let remaining = Indicator::new(&snapshot(39.0, DisplayMode::Remaining), 1000);
        assert_eq!(used.top.quota, Some(0.39));
        assert_eq!(remaining.top.quota, Some(0.61));
        assert_eq!(used.top.time, Some(0.5));
        assert_eq!(remaining.top.time, used.top.time);
        assert_eq!(used.bottom.time, Some(0.5));
        let later = Indicator::new(&snapshot(39.0, DisplayMode::Used), 1500);
        assert!(later.top.time < used.top.time);
        assert_eq!(later.top.quota, used.top.quota);
    }

    #[test]
    fn red_center_means_exhausted_quota_in_either_mode_not_zero_usage() {
        for mode in [DisplayMode::Used, DisplayMode::Remaining] {
            let empty = snapshot(100.0, mode);
            assert!(exhausted(&empty, 1000));
            assert_eq!(Indicator::new(&empty, 1000).sample(0.0, 0.0), RED);
            assert!(!exhausted(&snapshot(0.0, mode), 1000));
            assert_eq!(Indicator::new(&snapshot(0.0, mode), 1000).center, None);
        }
        let mut weekly_empty = snapshot(0.0, DisplayMode::Remaining);
        weekly_empty.usage.as_mut().unwrap().windows[1].used = 100.0;
        assert!(exhausted(&weekly_empty, 1000));
    }

    #[test]
    fn expired_or_unknown_data_is_not_a_fresh_zero_or_a_false_exhaustion() {
        let mut data = snapshot(100.0, DisplayMode::Remaining);
        data.usage.as_mut().unwrap().windows[0].resets_at = 1000;
        let indicator = Indicator::new(&data, 1000);
        assert_eq!(indicator.top.quota, None);
        assert_eq!(indicator.top.time, None);
        assert_eq!(indicator.center, Some(AMBER));
        assert!(!exhausted(&data, 1000));
        data.usage = None;
        assert_eq!(Indicator::new(&data, 1000).bottom.quota, None);
    }

    #[test]
    fn unknown_reset_time_is_not_rendered_as_zero_time() {
        let mut data = snapshot(39.0, DisplayMode::Used);
        data.usage.as_mut().unwrap().windows[0].resets_at = 0;
        let indicator = Indicator::new(&data, 1000);
        assert_eq!(indicator.top.time, None);
        assert_eq!(indicator.top.quota, Some(0.39));
    }

    #[test]
    fn zero_fraction_has_no_fake_minimum_arc() {
        let arc = ArcGeometry::new(true);
        let (x, y) = arc.point(OUTER_RADIUS, 0.0);
        assert!(!arc.contains(x, y, OUTER_RADIUS, OUTER_WIDTH, 0.0));
        assert!(arc.contains(x, y, OUTER_RADIUS, OUTER_WIDTH, 0.01));
    }

    #[test]
    fn rasterizes_actual_tray_sizes_without_center_artifacts() {
        let data = snapshot(39.0, DisplayMode::Used);
        for size in [16, 20, 24, 32, 64] {
            let image = render(&data, size, 1000);
            assert_eq!(image.rgba().len(), (size * size * 4) as usize);
            assert!(image.rgba().as_chunks::<4>().0.iter().any(|p| p[3] > 0));
            let exhausted_image = render(&snapshot(100.0, DisplayMode::Used), size, 1000);
            let center = ((size / 2 * size + size / 2) * 4) as usize;
            assert!(exhausted_image.rgba()[center] > exhausted_image.rgba()[center + 1]);
        }
    }

    #[test]
    #[ignore = "Exports synthetic raster previews to a unique temporary directory; no live Codex"]
    fn export_preview_samples() {
        let directory = std::env::temp_dir()
            .join("opencode")
            .join(format!("codex-usage-icons-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&directory).unwrap();
        let mut unknown = snapshot(39.0, DisplayMode::Used);
        unknown.usage = None;
        let examples = [
            ("remaining", snapshot(39.0, DisplayMode::Remaining)),
            ("used", snapshot(39.0, DisplayMode::Used)),
            ("exhausted", snapshot(100.0, DisplayMode::Remaining)),
            ("unused", snapshot(0.0, DisplayMode::Used)),
            ("unknown", unknown),
        ];
        let mut manifest = vec![];
        for (name, snapshot) in examples {
            for size in [16, 20, 24, 64] {
                let file = format!("{name}-{size}.rgba");
                std::fs::write(directory.join(&file), render(&snapshot, size, 1000).rgba())
                    .unwrap();
                manifest.push(serde_json::json!({"name":name,"size":size,"file":file}));
            }
        }
        std::fs::write(
            directory.join("manifest.json"),
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();
        println!("Synthetic indicator previews: {}", directory.display());
    }
}
