use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

pub const EMERGENCY_CPU_TEMP_C: f32 = 95.0;
pub const CRITICAL_CPU_TEMP_C: f32 = 99.0;
pub const EMERGENCY_CPU_RELEASE_C: f32 = 88.0;
pub const EMERGENCY_CPU_HOLD_SECS: u8 = 6;
pub const CRITICAL_CPU_HOLD_SECS: u8 = 3;
pub const EMERGENCY_RELEASE_SECS: u8 = 4;

pub const EMERGENCY_GPU_TEMP_C: f32 = 86.0;
pub const EMERGENCY_GPU_RELEASE_C: f32 = 80.0;
pub const EMERGENCY_GPU_HOLD_SECS: u8 = 4;

/// Smooth ramp rate (%/s) when sustained heat activates Thermal Guard (avoids harsh 1-tick slams).
pub const EMERGENCY_RAMP_STEP_PCT: f32 = 12.0;

pub const DEFAULT_HYSTERESIS_UP: f64 = 2.0;
pub const DEFAULT_HYSTERESIS_DOWN: f64 = 2.0;
pub const DEFAULT_RESPONSE_UP: i32 = 1;
pub const DEFAULT_RESPONSE_DOWN: i32 = 2;
pub const START_SPIN_UP_TIMEOUT: i32 = 6;
pub const START_SPIN_UP_KICK: f32 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoolingMode {
    Quiet,
    Balanced,
    Performance,
    SteadySilent,
    SteadyBalanced,
    SteadyCool,
    Custom,
}

impl CoolingMode {
    pub const ALL: [CoolingMode; 7] = [
        CoolingMode::Quiet,
        CoolingMode::Balanced,
        CoolingMode::Performance,
        CoolingMode::SteadySilent,
        CoolingMode::SteadyBalanced,
        CoolingMode::SteadyCool,
        CoolingMode::Custom,
    ];

    pub const AUTO_MODES: [CoolingMode; 4] = [
        CoolingMode::Quiet,
        CoolingMode::Balanced,
        CoolingMode::Performance,
        CoolingMode::Custom,
    ];

    pub const STEADY_MODES: [CoolingMode; 3] = [
        CoolingMode::SteadySilent,
        CoolingMode::SteadyBalanced,
        CoolingMode::SteadyCool,
    ];

    pub fn is_steady(self) -> bool {
        matches!(
            self,
            CoolingMode::SteadySilent | CoolingMode::SteadyBalanced | CoolingMode::SteadyCool
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            CoolingMode::Quiet => "Quiet (Auto)",
            CoolingMode::Balanced => "Balanced (Auto)",
            CoolingMode::Performance => "Performance (Auto)",
            CoolingMode::SteadySilent => "Steady Silent (40%)",
            CoolingMode::SteadyBalanced => "Steady Balanced (55%)",
            CoolingMode::SteadyCool => "Steady Cool (72%)",
            CoolingMode::Custom => "Custom Curve",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            CoolingMode::Quiet => "Gentle auto curve — keeps radiator fans calm up to 84°C.",
            CoolingMode::Balanced => "Smooth 8-second averaged everyday auto curve.",
            CoolingMode::Performance => "High-airflow auto curve for heavy gaming & rendering.",
            CoolingMode::SteadySilent => "Constant Radiator 40% · AIO Pump 72% — ignores brief spikes, ramps only on sustained 95°C+ heat.",
            CoolingMode::SteadyBalanced => "Constant Radiator 55% · AIO Pump 82% — ignores brief spikes, ramps only on sustained 95°C+ heat.",
            CoolingMode::SteadyCool => "Constant Radiator 72% · AIO Pump 92% — ignores brief spikes, ramps only on sustained 95°C+ heat.",
            CoolingMode::Custom => "Follows your custom curve or per-fan manual sliders.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CurvePoint {
    pub temp_c: f32,
    pub percent: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HysteresisConfig {
    pub hysteresis_up: f64,
    pub hysteresis_down: f64,
    pub response_time_up: i32,
    pub response_time_down: i32,
    pub ignore_at_limits: bool,
}

impl Default for HysteresisConfig {
    fn default() -> Self {
        Self {
            hysteresis_up: DEFAULT_HYSTERESIS_UP,
            hysteresis_down: DEFAULT_HYSTERESIS_DOWN,
            response_time_up: DEFAULT_RESPONSE_UP,
            response_time_down: DEFAULT_RESPONSE_DOWN,
            ignore_at_limits: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ResponseTime {
    automatic_reset: bool,
    count: i32,
    pub value: i32,
}

impl ResponseTime {
    pub fn new(automatic_reset: bool, value: i32) -> Self {
        Self {
            automatic_reset,
            count: 0,
            value: value.max(1),
        }
    }

    pub fn reset(&mut self) {
        self.count = 0;
    }

    pub fn trigger(&mut self) -> bool {
        self.count += 1;
        let fired = self.count >= self.value;
        if fired && self.automatic_reset {
            self.reset();
        }
        fired
    }
}

/// Asymmetric hysteresis gate adapted from the clean-room `fancontrol-library` Rust engine.
#[derive(Debug, Clone)]
pub struct Hysteresis {
    up: ResponseTime,
    down: ResponseTime,
    latched: Option<f64>,
    pub config: HysteresisConfig,
}

impl Hysteresis {
    pub fn new(config: HysteresisConfig) -> Self {
        let up = ResponseTime::new(true, config.response_time_up);
        let down = ResponseTime::new(true, config.response_time_down);
        Self {
            up,
            down,
            latched: None,
            config,
        }
    }

    pub fn set_config(&mut self, config: HysteresisConfig) {
        if self.config != config {
            self.up.value = config.response_time_up.max(1);
            self.down.value = config.response_time_down.max(1);
            self.config = config;
            self.reset();
        }
    }

    pub fn reset(&mut self) {
        self.up.reset();
        self.down.reset();
        self.latched = None;
    }

    pub fn trigger(&mut self, current_temp: f32, is_outside_limits: bool) -> bool {
        let current = current_temp as f64;
        let Some(prev) = self.latched else {
            self.latched = Some(current);
            return true;
        };

        let (up_fired, down_fired) = if is_outside_limits && self.config.ignore_at_limits {
            (self.up.trigger(), self.down.trigger())
        } else if current - prev >= self.config.hysteresis_up {
            self.down.reset();
            (self.up.trigger(), false)
        } else if prev - current >= self.config.hysteresis_down {
            self.up.reset();
            (false, self.down.trigger())
        } else {
            self.up.reset();
            self.down.reset();
            (false, false)
        };

        if up_fired || down_fired {
            self.latched = Some(current);
            true
        } else {
            false
        }
    }
}

/// Evaluate a sorted piecewise-linear fan curve, returning `(duty_percent, is_outside_limits)`.
pub fn evaluate_curve(points: &[CurvePoint], temp_c: f32) -> (f32, bool) {
    if points.is_empty() {
        return (50.0, true);
    }
    if points.len() == 1 {
        return (points[0].percent.clamp(0.0, 100.0), true);
    }
    let first = points[0];
    if temp_c <= first.temp_c {
        return (first.percent.clamp(0.0, 100.0), true);
    }
    let last = points[points.len() - 1];
    if temp_c >= last.temp_c {
        return (last.percent.clamp(0.0, 100.0), true);
    }

    for pair in points.windows(2) {
        let a = pair[0];
        let b = pair[1];
        if temp_c <= b.temp_c {
            let span = b.temp_c - a.temp_c;
            if span.abs() < f32::EPSILON {
                return (a.percent.clamp(0.0, 100.0), false);
            }
            let t = ((temp_c - a.temp_c) / span).clamp(0.0, 1.0);
            let out = a.percent + (b.percent - a.percent) * t;
            return (out.clamp(0.0, 100.0), false);
        }
    }
    (last.percent.clamp(0.0, 100.0), true)
}

/// Built-in automatic and steady curves for CPU/Radiator/Case and GPU fans (tuned for smooth 14th-gen Intel acoustics).
pub fn preset_cpu_curve(mode: CoolingMode) -> Vec<CurvePoint> {
    match mode {
        CoolingMode::Quiet => vec![
            CurvePoint { temp_c: 35.0, percent: 26.0 },
            CurvePoint { temp_c: 60.0, percent: 34.0 },
            CurvePoint { temp_c: 75.0, percent: 44.0 },
            CurvePoint { temp_c: 84.0, percent: 56.0 },
            CurvePoint { temp_c: 90.0, percent: 78.0 },
            CurvePoint { temp_c: 95.0, percent: 100.0 },
        ],
        CoolingMode::Balanced | CoolingMode::Custom => vec![
            CurvePoint { temp_c: 35.0, percent: 34.0 },
            CurvePoint { temp_c: 55.0, percent: 46.0 },
            CurvePoint { temp_c: 70.0, percent: 62.0 },
            CurvePoint { temp_c: 80.0, percent: 78.0 },
            CurvePoint { temp_c: 90.0, percent: 100.0 },
        ],
        CoolingMode::Performance => vec![
            CurvePoint { temp_c: 30.0, percent: 48.0 },
            CurvePoint { temp_c: 50.0, percent: 64.0 },
            CurvePoint { temp_c: 65.0, percent: 78.0 },
            CurvePoint { temp_c: 78.0, percent: 92.0 },
            CurvePoint { temp_c: 85.0, percent: 100.0 },
        ],
        CoolingMode::SteadySilent => vec![
            CurvePoint { temp_c: 20.0, percent: 40.0 },
            CurvePoint { temp_c: 94.0, percent: 40.0 },
        ],
        CoolingMode::SteadyBalanced => vec![
            CurvePoint { temp_c: 20.0, percent: 55.0 },
            CurvePoint { temp_c: 94.0, percent: 55.0 },
        ],
        CoolingMode::SteadyCool => vec![
            CurvePoint { temp_c: 20.0, percent: 72.0 },
            CurvePoint { temp_c: 94.0, percent: 72.0 },
        ],
    }
}

pub fn preset_pump_curve(mode: CoolingMode) -> Vec<CurvePoint> {
    // Dedicated AIO liquid cooler pump curve: stays safely above the 36% stall threshold (>=65% floor)
    // and keeps steady pitch during normal bursts instead of revving up and down.
    match mode {
        CoolingMode::Quiet => vec![
            CurvePoint { temp_c: 40.0, percent: 68.0 },
            CurvePoint { temp_c: 75.0, percent: 72.0 },
            CurvePoint { temp_c: 86.0, percent: 82.0 },
            CurvePoint { temp_c: 95.0, percent: 100.0 },
        ],
        CoolingMode::Balanced | CoolingMode::Custom => vec![
            CurvePoint { temp_c: 40.0, percent: 72.0 },
            CurvePoint { temp_c: 68.0, percent: 82.0 },
            CurvePoint { temp_c: 82.0, percent: 92.0 },
            CurvePoint { temp_c: 90.0, percent: 100.0 },
        ],
        CoolingMode::Performance => vec![
            CurvePoint { temp_c: 35.0, percent: 82.0 },
            CurvePoint { temp_c: 62.0, percent: 92.0 },
            CurvePoint { temp_c: 78.0, percent: 100.0 },
        ],
        CoolingMode::SteadySilent => vec![
            CurvePoint { temp_c: 20.0, percent: 72.0 },
            CurvePoint { temp_c: 94.0, percent: 72.0 },
        ],
        CoolingMode::SteadyBalanced => vec![
            CurvePoint { temp_c: 20.0, percent: 82.0 },
            CurvePoint { temp_c: 94.0, percent: 82.0 },
        ],
        CoolingMode::SteadyCool => vec![
            CurvePoint { temp_c: 20.0, percent: 92.0 },
            CurvePoint { temp_c: 94.0, percent: 92.0 },
        ],
    }
}

pub fn preset_gpu_curve(mode: CoolingMode) -> Vec<CurvePoint> {
    match mode {
        CoolingMode::Quiet | CoolingMode::SteadySilent => vec![
            CurvePoint { temp_c: 45.0, percent: 0.0 },
            CurvePoint { temp_c: 55.0, percent: 30.0 },
            CurvePoint { temp_c: 70.0, percent: 48.0 },
            CurvePoint { temp_c: 80.0, percent: 68.0 },
            CurvePoint { temp_c: 86.0, percent: 100.0 },
        ],
        CoolingMode::Balanced
        | CoolingMode::SteadyBalanced
        | CoolingMode::SteadyCool
        | CoolingMode::Custom => vec![
            CurvePoint { temp_c: 40.0, percent: 30.0 },
            CurvePoint { temp_c: 55.0, percent: 46.0 },
            CurvePoint { temp_c: 68.0, percent: 68.0 },
            CurvePoint { temp_c: 78.0, percent: 85.0 },
            CurvePoint { temp_c: 84.0, percent: 100.0 },
        ],
        CoolingMode::Performance => vec![
            CurvePoint { temp_c: 35.0, percent: 45.0 },
            CurvePoint { temp_c: 52.0, percent: 65.0 },
            CurvePoint { temp_c: 65.0, percent: 82.0 },
            CurvePoint { temp_c: 76.0, percent: 100.0 },
        ],
    }
}

pub fn preset_hysteresis(mode: CoolingMode) -> HysteresisConfig {
    match mode {
        CoolingMode::Quiet | CoolingMode::SteadySilent => HysteresisConfig {
            hysteresis_up: 4.5,
            hysteresis_down: 5.5,
            response_time_up: 4,
            response_time_down: 6,
            ignore_at_limits: true,
        },
        CoolingMode::Balanced
        | CoolingMode::SteadyBalanced
        | CoolingMode::SteadyCool
        | CoolingMode::Custom => HysteresisConfig {
            hysteresis_up: 3.5,
            hysteresis_down: 4.5,
            response_time_up: 3,
            response_time_down: 5,
            ignore_at_limits: true,
        },
        CoolingMode::Performance => HysteresisConfig {
            hysteresis_up: 2.0,
            hysteresis_down: 3.0,
            response_time_up: 2,
            response_time_down: 3,
            ignore_at_limits: true,
        },
    }
}

/// Sustained-heat thermal guard with hysteresis:
/// - Brief spikes (< 6s at 95°C+, or < 3s at 99°C+) are ignored so fans stay completely steady.
/// - Sustained heat (6+ consecutive seconds at 95°C+, or 3+ seconds at 99°C+) latches ON smoothly.
/// - Once latched, holds steadily until temps cool below 88°C for 4 consecutive seconds (no yo-yo!).
#[derive(Debug, Clone, Default)]
pub struct ThermalGuardState {
    pub hot_streak_secs: u8,
    pub critical_streak_secs: u8,
    pub cool_streak_secs: u8,
    pub latched: bool,
}

impl ThermalGuardState {
    pub fn update_cpu(&mut self, cpu_temp_c: Option<f32>) -> bool {
        let Some(t) = cpu_temp_c else {
            self.hot_streak_secs = 0;
            self.critical_streak_secs = 0;
            self.cool_streak_secs = 0;
            return self.latched;
        };

        if t >= EMERGENCY_CPU_TEMP_C {
            self.hot_streak_secs = self.hot_streak_secs.saturating_add(1);
            self.cool_streak_secs = 0;
        } else {
            self.hot_streak_secs = 0;
        }

        if t >= CRITICAL_CPU_TEMP_C {
            self.critical_streak_secs = self.critical_streak_secs.saturating_add(1);
        } else {
            self.critical_streak_secs = 0;
        }

        if !self.latched {
            if self.hot_streak_secs >= EMERGENCY_CPU_HOLD_SECS
                || self.critical_streak_secs >= CRITICAL_CPU_HOLD_SECS
            {
                self.latched = true;
                self.cool_streak_secs = 0;
            }
        } else if t < EMERGENCY_CPU_RELEASE_C {
            self.cool_streak_secs = self.cool_streak_secs.saturating_add(1);
            if self.cool_streak_secs >= EMERGENCY_RELEASE_SECS {
                self.latched = false;
                self.cool_streak_secs = 0;
            }
        } else {
            self.cool_streak_secs = 0;
        }

        self.latched
    }

    pub fn update_gpu(&mut self, gpu_temp_c: Option<f32>) -> bool {
        let Some(t) = gpu_temp_c else {
            self.hot_streak_secs = 0;
            self.cool_streak_secs = 0;
            return self.latched;
        };

        if t >= EMERGENCY_GPU_TEMP_C {
            self.hot_streak_secs = self.hot_streak_secs.saturating_add(1);
            self.cool_streak_secs = 0;
        } else {
            self.hot_streak_secs = 0;
        }

        if !self.latched {
            if self.hot_streak_secs >= EMERGENCY_GPU_HOLD_SECS {
                self.latched = true;
                self.cool_streak_secs = 0;
            }
        } else if t < EMERGENCY_GPU_RELEASE_C {
            self.cool_streak_secs = self.cool_streak_secs.saturating_add(1);
            if self.cool_streak_secs >= EMERGENCY_RELEASE_SECS {
                self.latched = false;
                self.cool_streak_secs = 0;
            }
        } else {
            self.cool_streak_secs = 0;
        }

        self.latched
    }
}

#[derive(Debug, Clone)]
pub struct ChannelControllerState {
    pub current_percent: f32,
    pub target_percent: f32,
    pub spin_up_ticks: i32,
    pub hysteresis: Hysteresis,
    pub latched_output: f32,
    /// Rolling temperature window (~8s for AIO/CPU, ~3s for GPU) to prevent noisy 1-second revving.
    pub temp_window: VecDeque<f32>,
    /// Tracks the last CoolingMode applied to this channel so switching modes responds immediately.
    pub last_mode: Option<CoolingMode>,
    /// Short fast-slew window right after a mode switch so fans drop/rise right away when clicked.
    pub mode_snap_ticks: u8,
    /// Sustained-heat guard for CPU thermal spikes.
    pub cpu_guard: ThermalGuardState,
    /// Sustained-heat guard for GPU thermal spikes.
    pub gpu_guard: ThermalGuardState,
}

impl ChannelControllerState {
    pub fn new(initial_percent: f32, hysteresis_cfg: HysteresisConfig) -> Self {
        Self {
            current_percent: initial_percent.clamp(0.0, 100.0),
            target_percent: initial_percent.clamp(0.0, 100.0),
            spin_up_ticks: 0,
            hysteresis: Hysteresis::new(hysteresis_cfg),
            latched_output: initial_percent.clamp(0.0, 100.0),
            temp_window: VecDeque::with_capacity(10),
            last_mode: None,
            mode_snap_ticks: 0,
            cpu_guard: ThermalGuardState::default(),
            gpu_guard: ThermalGuardState::default(),
        }
    }

    pub fn notify_mode_changed(&mut self) {
        self.hysteresis.reset();
        self.mode_snap_ticks = 3;
    }

    pub fn push_smoothed_temp(&mut self, temp_c: f32, window_len: usize) -> f32 {
        let cap = window_len.max(1);
        self.temp_window.push_back(temp_c);
        while self.temp_window.len() > cap {
            self.temp_window.pop_front();
        }
        let sum: f32 = self.temp_window.iter().copied().sum();
        sum / (self.temp_window.len() as f32)
    }

    /// Compute the next smooth duty percentage with asymmetric slew-rate limiting and spin-up boost.
    pub fn step_towards(
        &mut self,
        raw_target: f32,
        paired_rpm: Option<u32>,
        min_pct: f32,
        max_pct: f32,
        step_up: f32,
        step_down: f32,
        start_pct: f32,
        stop_pct: f32,
        emergency: bool,
    ) -> f32 {
        if emergency {
            self.target_percent = 100.0;
            // Smooth controlled ramp (+12%/s) to 100% on sustained heat instead of a harsh 1-tick slam
            let next = (self.current_percent + EMERGENCY_RAMP_STEP_PCT).min(100.0);
            self.current_percent = next;
            self.spin_up_ticks = 0;
            return next;
        }

        let clamped_target = raw_target.clamp(min_pct.min(max_pct), max_pct.clamp(0.0, 100.0));
        self.target_percent = clamped_target;

        // Zero-RPM stop is ONLY allowed when `min_pct == 0.0` and `stop_pct > 0.0`.
        // Channels with a non-zero `min_pct` (like an AIO pump >= 65% or case fans >= 25%) MUST NEVER be shut off!
        let allow_zero_stop = min_pct <= 0.0 && stop_pct > 0.0;
        let effective_stop = if allow_zero_stop {
            if start_pct > 0.0 && stop_pct >= start_pct {
                (start_pct - 1.0).max(0.0)
            } else {
                stop_pct.max(0.0)
            }
        } else {
            0.0
        };

        let fan_stopped = paired_rpm.is_some_and(|rpm| rpm == 0)
            || (allow_zero_stop && self.current_percent <= effective_stop);
        if fan_stopped && clamped_target > effective_stop && start_pct > 0.0 {
            if self.spin_up_ticks < START_SPIN_UP_TIMEOUT {
                self.spin_up_ticks += 1;
                self.current_percent = clamped_target.max(start_pct).clamp(0.0, 100.0);
                return self.current_percent;
            } else if paired_rpm == Some(0) {
                self.current_percent = (self.current_percent + START_SPIN_UP_KICK).clamp(0.0, 100.0);
                return self.current_percent;
            }
        } else {
            self.spin_up_ticks = 0;
        }

        let delta = (clamped_target - self.current_percent)
            .clamp(-step_down.abs().max(1.0), step_up.abs().max(1.0));
        let mut next = (self.current_percent + delta).clamp(min_pct.max(0.0), max_pct.clamp(0.0, 100.0));

        if allow_zero_stop && clamped_target <= effective_stop && next <= effective_stop {
            next = 0.0;
        }

        self.current_percent = next;
        next
    }
}

/// Coordinates automatic temperature-driven fan targets across all detected fan channels.
#[derive(Debug, Default)]
pub struct SmartCoolingEngine {
    states: HashMap<String, ChannelControllerState>,
    pub emergency_active: bool,
}

impl SmartCoolingEngine {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn compute_channel(
        &mut self,
        channel_id: &str,
        is_gpu_channel: bool,
        is_pump_channel: bool,
        mode: CoolingMode,
        custom_cpu: &[CurvePoint],
        custom_gpu: &[CurvePoint],
        custom_hyst: &HysteresisConfig,
        manual_override: bool,
        manual_percent: f32,
        cpu_temp_c: Option<f32>,
        gpu_temp_c: Option<f32>,
        paired_rpm: Option<u32>,
        min_pct: f32,
        max_pct: f32,
        step_up: f32,
        step_down: f32,
        start_pct: f32,
        stop_pct: f32,
    ) -> f32 {
        let hyst_cfg = if mode == CoolingMode::Custom {
            custom_hyst.clone()
        } else {
            preset_hysteresis(mode)
        };

        let initial_pct = if is_pump_channel { 72.0 } else { 40.0 };
        let state = self
            .states
            .entry(channel_id.to_string())
            .or_insert_with(|| ChannelControllerState::new(initial_pct, hyst_cfg.clone()));
        state.hysteresis.set_config(hyst_cfg);

        // Sustained-heat Thermal Guard: ignores brief spikes (<6s at 95°C+ or <3s at 99°C+),
        // ramps smoothly when heat stays constant, and holds until cooled below 88°C for 4s.
        let cpu_emergency = state.cpu_guard.update_cpu(cpu_temp_c);
        let gpu_emergency = state.gpu_guard.update_gpu(gpu_temp_c);
        let emergency = if is_gpu_channel {
            gpu_emergency
        } else {
            cpu_emergency || gpu_emergency
        };
        if emergency {
            self.emergency_active = true;
        }

        // If the user switched cooling modes (e.g., Balanced -> Quiet or Steady Silent),
        // immediately clear hysteresis latch and allow a fast 3-tick transition so the change is heard right away!
        if state.last_mode.is_some_and(|prev| prev != mode) {
            state.notify_mode_changed();
        }
        state.last_mode = Some(mode);

        let desired = if manual_override {
            manual_percent.clamp(min_pct, max_pct)
        } else if !is_gpu_channel && mode.is_steady() {
            // Steady modes lock Radiator Fans & AIO Pump to an exact constant speed (zero revving!)
            let curve = if is_pump_channel {
                preset_pump_curve(mode)
            } else {
                preset_cpu_curve(mode)
            };
            let steady_pct = curve.first().map(|p| p.percent).unwrap_or(50.0);
            state.latched_output = steady_pct;
            steady_pct
        } else {
            // Automatic smart source selection:
            // GPU fans track GPU core temp; AIO pump tracks CPU temp; Radiator/Case fans track CPU & GPU
            let source_temp = if is_gpu_channel {
                gpu_temp_c.unwrap_or(50.0)
            } else if is_pump_channel {
                cpu_temp_c.unwrap_or(55.0)
            } else {
                match (cpu_temp_c, gpu_temp_c) {
                    (Some(c), Some(g)) => c.max(g - 5.0),
                    (Some(c), None) => c,
                    (None, Some(g)) => g,
                    (None, None) => 50.0,
                }
            };

            let curve = if is_pump_channel {
                preset_pump_curve(mode)
            } else if mode == CoolingMode::Custom {
                if is_gpu_channel { custom_gpu.to_vec() } else { custom_cpu.to_vec() }
            } else if is_gpu_channel {
                preset_gpu_curve(mode)
            } else {
                preset_cpu_curve(mode)
            };

            // Smooth temperature with a rolling average (~8s for AIO liquid / CPU spikes, ~3s for GPU)
            // so brief 1-second Intel CPU boost spikes don't cause annoying up-and-down fan revving!
            let smooth_window = if is_gpu_channel { 3 } else { 8 };
            let smoothed_temp = state.push_smoothed_temp(source_temp, smooth_window);

            let (raw_duty, outside) = evaluate_curve(&curve, smoothed_temp);
            if state.hysteresis.trigger(smoothed_temp, outside) {
                state.latched_output = raw_duty;
            }
            state.latched_output
        };

        // Fast transition right after user clicks a new mode; gentle ~3-4%/s ramps during normal operation
        let (effective_up, effective_down) = if state.mode_snap_ticks > 0 {
            state.mode_snap_ticks -= 1;
            (35.0_f32, 35.0_f32)
        } else if is_gpu_channel {
            (step_up, step_down)
        } else {
            (step_up.min(4.0), step_down.min(3.0))
        };

        state.step_towards(
            desired,
            paired_rpm,
            min_pct,
            max_pct,
            effective_up,
            effective_down,
            start_pct,
            stop_pct,
            emergency,
        )
    }

    /// Force an immediate smooth transition across all channels when the user clicks a new preset or profile.
    pub fn on_mode_changed(&mut self) {
        for state in self.states.values_mut() {
            state.notify_mode_changed();
        }
    }

    pub fn clear_emergency_flag(&mut self) {
        self.emergency_active = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curve_interpolates_and_clamps_correctly() {
        let curve = vec![
            CurvePoint { temp_c: 40.0, percent: 20.0 },
            CurvePoint { temp_c: 80.0, percent: 80.0 },
        ];
        assert_eq!(evaluate_curve(&curve, 30.0), (20.0, true));
        assert_eq!(evaluate_curve(&curve, 60.0), (50.0, false));
        assert_eq!(evaluate_curve(&curve, 90.0), (80.0, true));
    }

    #[test]
    fn smart_cooling_ramps_up_when_hot_and_cools_down_smoothly() {
        let mut eng = SmartCoolingEngine::new();
        let hyst = HysteresisConfig::default();

        // Warm idle: 40C -> Balanced curve ~42%
        let mut duty = 0.0;
        for _ in 0..8 {
            duty = eng.compute_channel(
                "nct6687d/1",
                false,
                false,
                CoolingMode::Balanced,
                &[],
                &[],
                &hyst,
                false,
                40.0,
                Some(40.0),
                Some(38.0),
                Some(1200),
                20.0,
                100.0,
                8.0,
                6.0,
                25.0,
                15.0,
            );
        }
        assert!((duty - 37.0).abs() < 2.0, "idle duty expected ~37%, got {duty}");

        // Under sustained hot load: 86C -> Balanced curve ~91% (ramps smoothly with 8s AIO averaging)
        for _ in 0..24 {
            duty = eng.compute_channel(
                "nct6687d/1",
                false,
                false,
                CoolingMode::Balanced,
                &[],
                &[],
                &hyst,
                false,
                40.0,
                Some(86.0),
                Some(65.0),
                Some(2400),
                20.0,
                100.0,
                8.0,
                6.0,
                25.0,
                15.0,
            );
        }
        assert!(duty >= 85.0, "sustained 86C load duty expected >=85%, got {duty}");

        // Cool back down to 40C -> spins back down smoothly after response delay
        for _ in 0..32 {
            duty = eng.compute_channel(
                "nct6687d/1",
                false,
                false,
                CoolingMode::Balanced,
                &[],
                &[],
                &hyst,
                false,
                40.0,
                Some(40.0),
                Some(38.0),
                Some(1800),
                20.0,
                100.0,
                8.0,
                6.0,
                25.0,
                15.0,
            );
        }
        assert!((duty - 37.0).abs() < 3.0, "cooldown duty expected ~37%, got {duty}");
    }

    #[test]
    fn brief_cpu_spike_does_not_rev_aio_fans_up_and_down() {
        let mut eng = SmartCoolingEngine::new();
        let hyst = HysteresisConfig::default();

        // Settle at steady 55C desktop load
        let mut baseline = 0.0;
        for _ in 0..16 {
            baseline = eng.compute_channel(
                "nct6687d/1",
                false,
                false,
                CoolingMode::Balanced,
                &[],
                &[],
                &hyst,
                false,
                40.0,
                Some(55.0),
                Some(35.0),
                Some(1100),
                20.0,
                100.0,
                8.0,
                6.0,
                25.0,
                0.0,
            );
        }

        // Single 1-second Intel boost spike (+23C to 78C) must NOT rev AIO radiator fans up
        let after_spike = eng.compute_channel(
            "nct6687d/1",
            false,
            false,
            CoolingMode::Balanced,
            &[],
            &[],
            &hyst,
            false,
            40.0,
            Some(78.0),
            Some(35.0),
            Some(1100),
            20.0,
            100.0,
            8.0,
            6.0,
            25.0,
            0.0,
        );
        assert!(
            (after_spike - baseline).abs() < 1.0,
            "1-second CPU spike must not rev AIO fans! baseline={baseline}, after_spike={after_spike}"
        );
    }

    #[test]
    fn aio_pump_never_drops_below_safe_floor() {
        let mut eng = SmartCoolingEngine::new();
        let hyst = HysteresisConfig::default();
        let mut pump_duty = 0.0;
        for _ in 0..10 {
            pump_duty = eng.compute_channel(
                "nct6687d/0",
                false,
                true,
                CoolingMode::Quiet,
                &[],
                &[],
                &hyst,
                false,
                20.0,
                Some(28.0), // cold idle
                Some(30.0),
                Some(3000),
                65.0, // safe pump floor well above 36% stall point
                100.0,
                8.0,
                6.0,
                70.0,
                0.0,
            );
        }
        assert!(pump_duty >= 65.0, "AIO pump must never drop below 65%, got {pump_duty}");
    }

    #[test]
    fn thermal_emergency_ignores_brief_spikes_and_ramps_on_sustained_heat() {
        let mut eng = SmartCoolingEngine::new();
        let hyst = HysteresisConfig::default();

        // Settle manual low 25% first
        for _ in 0..8 {
            eng.compute_channel(
                "nct6687d/1", false, false, CoolingMode::Quiet, &[], &[], &hyst,
                true, 25.0, Some(60.0), Some(50.0), Some(900),
                20.0, 100.0, 8.0, 6.0, 25.0, 15.0,
            );
        }

        // Brief 5-second spike at 96C (< 6s threshold) must NOT trigger emergency or rev fans!
        for _ in 0..5 {
            let duty = eng.compute_channel(
                "nct6687d/1", false, false, CoolingMode::Quiet, &[], &[], &hyst,
                true, 25.0, Some(96.0), Some(50.0), Some(900),
                20.0, 100.0, 8.0, 6.0, 25.0, 15.0,
            );
            assert!((duty - 25.0).abs() < 0.01, "brief 96C spike must stay put at 25%, got {duty}");
            assert!(!eng.emergency_active);
        }

        // 6th consecutive second at 96C engages Thermal Guard and smoothly ramps up (+12%/s) to 100%
        let mut duty = 25.0;
        for _ in 0..8 {
            duty = eng.compute_channel(
                "nct6687d/1", false, false, CoolingMode::Quiet, &[], &[], &hyst,
                true, 25.0, Some(96.0), Some(50.0), Some(900),
                20.0, 100.0, 8.0, 6.0, 25.0, 15.0,
            );
        }
        assert_eq!(duty, 100.0);
        assert!(eng.emergency_active);

        // Hysteresis hold: bouncing at 91C (above 88C release) stays latched (no yo-yo!)
        eng.clear_emergency_flag();
        let held = eng.compute_channel(
            "nct6687d/1", false, false, CoolingMode::Quiet, &[], &[], &hyst,
            true, 25.0, Some(91.0), Some(50.0), Some(1900),
            20.0, 100.0, 8.0, 6.0, 25.0, 15.0,
        );
        assert_eq!(held, 100.0);
        assert!(eng.emergency_active, "must stay latched at 91C until cooled below 88C for 4s");

        // Cooling below 88C for 4 consecutive seconds cleanly releases Thermal Guard
        let mut released_duty = 100.0;
        for _ in 0..4 {
            eng.clear_emergency_flag();
            released_duty = eng.compute_channel(
                "nct6687d/1", false, false, CoolingMode::Quiet, &[], &[], &hyst,
                true, 25.0, Some(82.0), Some(50.0), Some(1900),
                20.0, 100.0, 8.0, 6.0, 25.0, 15.0,
            );
        }
        assert!(!eng.emergency_active, "must release after 4 consecutive seconds below 88C");
        assert!(released_duty < 100.0, "must glide smoothly back down after release, got {released_duty}");
    }

    #[test]
    fn critical_99c_engages_after_3_seconds_not_on_single_spike() {
        let mut guard = ThermalGuardState::default();
        // 1-2 second brief spikes to 100C do not trip
        assert!(!guard.update_cpu(Some(100.0)));
        assert!(!guard.update_cpu(Some(99.5)));
        // Drops back -> streak resets
        assert!(!guard.update_cpu(Some(85.0)));
        // 3 consecutive seconds at >= 99C latches ON
        assert!(!guard.update_cpu(Some(99.0)));
        assert!(!guard.update_cpu(Some(100.0)));
        assert!(guard.update_cpu(Some(99.2)));
    }

    #[test]
    fn switching_to_quiet_drops_fan_speed_immediately() {
        let mut eng = SmartCoolingEngine::new();
        let hyst = HysteresisConfig::default();
        let mut balanced = 0.0;
        for _ in 0..12 {
            balanced = eng.compute_channel(
                "nct6687d/1",
                false,
                false,
                CoolingMode::Balanced,
                &[],
                &[],
                &hyst,
                false,
                40.0,
                Some(78.0),
                Some(35.0),
                Some(1600),
                20.0,
                100.0,
                8.0,
                6.0,
                25.0,
                0.0,
            );
        }
        assert!(balanced >= 70.0, "Balanced at 78C should be ~75%, got {balanced}");

        // User clicks Quiet (Auto) -> should drop noticeably on the VERY FIRST tick!
        let quiet_tick1 = eng.compute_channel(
            "nct6687d/1",
            false,
            false,
            CoolingMode::Quiet,
            &[],
            &[],
            &hyst,
            false,
            40.0,
            Some(78.0),
            Some(35.0),
            Some(1600),
            20.0,
            100.0,
            8.0,
            6.0,
            25.0,
            0.0,
        );
        assert!(
            quiet_tick1 <= 52.0,
            "Switching to Quiet at 78C must drop immediately (~48%), got {quiet_tick1} (was {balanced})"
        );
    }

    #[test]
    fn steady_modes_hold_constant_speed_with_thermal_guard() {
        let mut eng = SmartCoolingEngine::new();
        let hyst = HysteresisConfig::default();
        for temp in [42.0_f32, 65.0, 82.0, 55.0, 88.0] {
            let rad = eng.compute_channel(
                "nct6687d/1",
                false,
                false,
                CoolingMode::SteadySilent,
                &[],
                &[],
                &hyst,
                false,
                40.0,
                Some(temp),
                Some(40.0),
                Some(1050),
                20.0,
                100.0,
                8.0,
                6.0,
                25.0,
                0.0,
            );
            assert!(
                (rad - 40.0).abs() < 0.01,
                "SteadySilent radiator must stay locked at 40% at {temp}C, got {rad}"
            );
            let pump = eng.compute_channel(
                "nct6687d/0",
                false,
                true,
                CoolingMode::SteadySilent,
                &[],
                &[],
                &hyst,
                false,
                72.0,
                Some(temp),
                Some(40.0),
                Some(2900),
                65.0,
                100.0,
                8.0,
                6.0,
                70.0,
                0.0,
            );
            assert!(
                (pump - 72.0).abs() < 0.01,
                "SteadySilent pump must stay locked at 72% at {temp}C, got {pump}"
            );
        }

        // Brief 2-second 96C spike in SteadySilent stays completely calm at 40%
        for _ in 0..2 {
            let brief = eng.compute_channel(
                "nct6687d/1", false, false, CoolingMode::SteadySilent, &[], &[], &hyst,
                false, 40.0, Some(96.0), Some(40.0), Some(1050),
                20.0, 100.0, 8.0, 6.0, 25.0, 0.0,
            );
            assert!((brief - 40.0).abs() < 0.01, "brief spike must not rev SteadySilent, got {brief}");
            assert!(!eng.emergency_active);
        }

        // Sustained 96C heat (6+ consecutive seconds) smoothly ramps SteadySilent up to 100% for protection!
        let mut emergency_rad = 40.0;
        for _ in 0..10 {
            emergency_rad = eng.compute_channel(
                "nct6687d/1", false, false, CoolingMode::SteadySilent, &[], &[], &hyst,
                false, 40.0, Some(96.0), Some(40.0), Some(1050),
                20.0, 100.0, 8.0, 6.0, 25.0, 0.0,
            );
        }
        assert_eq!(emergency_rad, 100.0);
        assert!(eng.emergency_active);
    }

    #[test]
    fn hysteresis_blocks_small_jitter() {
        let mut h = Hysteresis::new(HysteresisConfig {
            hysteresis_up: 3.0,
            hysteresis_down: 3.0,
            response_time_up: 1,
            response_time_down: 1,
            ignore_at_limits: true,
        });
        assert!(h.trigger(50.0, false));
        assert!(!h.trigger(51.5, false));
        assert!(!h.trigger(48.5, false));
        assert!(h.trigger(53.2, false));
    }
}
