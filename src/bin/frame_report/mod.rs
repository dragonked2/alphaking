//! Summarize real desktop frame intervals. This is not a GPU timestamp or
//! a playable minimum-spec claim; vsync and scheduling are included.
pub const DEFAULT_FRAMES: usize = 96;
const MAX_FRAMES: usize = 720;

pub fn sample_limit(value: Option<&str>) -> usize {
    value
        .and_then(|s| s.parse::<usize>().ok())
        .map_or(DEFAULT_FRAMES, |n| n.clamp(DEFAULT_FRAMES, MAX_FRAMES))
}

pub struct Timing {
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub over_60hz_budget: usize,
    pub over_30hz_budget: usize,
    pub over_50ms: usize,
}

pub fn summarize(ms: &mut [f64]) -> Timing {
    assert!(!ms.is_empty() && ms.iter().all(|t| t.is_finite() && *t > 0.));
    ms.sort_by(f64::total_cmp);
    let pct = |p: f64| ms[(p * ms.len() as f64).ceil() as usize - 1];
    let over = |threshold| ms.iter().filter(|&&t| t > threshold).count();
    Timing {
        p50_ms: pct(0.50),
        p95_ms: pct(0.95),
        p99_ms: pct(0.99),
        over_60hz_budget: over(1000. / 60.),
        over_30hz_budget: over(1000. / 30.),
        over_50ms: over(50.),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stationary_samples_are_bounded_and_bad_flags_fall_back() {
        assert_eq!(sample_limit(None), 96);
        assert_eq!(sample_limit(Some("wrong")), 96);
        assert_eq!(sample_limit(Some("30")), 96);
        assert_eq!(sample_limit(Some("240")), 240);
        assert_eq!(sample_limit(Some("1000000")), 720);
    }

    #[test]
    fn percentiles_and_over_budget_counts_use_the_same_intervals() {
        let mut sample = [100., 5., 8., 12., 20., 34., 50.];
        let timing = summarize(&mut sample);
        assert_eq!(timing.p50_ms, 20.);
        assert_eq!(timing.p95_ms, 100.);
        assert_eq!(timing.p99_ms, 100.);
        assert_eq!(timing.over_60hz_budget, 4);
        assert_eq!(timing.over_30hz_budget, 3);
        assert_eq!(timing.over_50ms, 1);
    }
}
