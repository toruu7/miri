use crate::config::BehaviorConfig;
use crate::keys::PhysicalKey;
use crate::rig::Vec2;

/// Audio cues the host may play when `sounds_enabled` is on. The simulation only *requests*
/// them; it never blocks on audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundCue {
    /// Short happy trill (greeting, pounce landing).
    Chirp,
    /// Soft questioning meow (break reminder).
    Meow,
    /// Begin a looping purr (head scratch started).
    PurrStart,
    /// Stop the looping purr.
    PurrStop,
}

/// Copy of the behavior switches the simulation needs every step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BehaviorFlags {
    pub idle_fidgets: bool,
    pub hunting_play: bool,
    pub slow_blink: bool,
    pub typing_reactions: bool,
    pub time_of_day_mood: bool,
    pub greet_on_unlock: bool,
    pub break_reminder_minutes: u32,
}

impl Default for BehaviorFlags {
    fn default() -> Self {
        Self::from(&BehaviorConfig::default())
    }
}

impl From<&BehaviorConfig> for BehaviorFlags {
    fn from(b: &BehaviorConfig) -> Self {
        Self {
            idle_fidgets: b.idle_fidgets,
            hunting_play: b.hunting_play,
            slow_blink: b.slow_blink,
            typing_reactions: b.typing_reactions,
            time_of_day_mood: b.time_of_day_mood,
            greet_on_unlock: b.greet_on_unlock,
            break_reminder_minutes: b.break_reminder_minutes,
        }
    }
}

/// Host-provided wall clock. `wall_sec` is any monotonic seconds counter (it keeps running while
/// the simulation is parked, unlike `PetSim`'s own step time).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WallClock {
    pub wall_sec: f64,
    /// Local hour of day `[0, 24)`.
    pub local_hour: f32,
    /// Any value that changes once per local calendar day.
    pub day_index: u32,
}

const BKSP_WINDOW_SEC: f32 = 1.6;
const BKSP_BURST: usize = 4;
const RUN_GAP_SEC: f32 = 2.5;
const NOD_RUN_KEYS: u32 = 20;
pub const ANNOY_SEC: f32 = 1.6;
pub const NOD_SEC: f32 = 0.55;
pub const GREET_SEC: f32 = 2.2;
pub const BREAK_NUDGE_SEC: f32 = 6.0;
/// Inactivity long enough to count as a real break.
const BREAK_GAP_SEC: f64 = 5.0 * 60.0;
const BREAK_REPEAT_SEC: f64 = 10.0 * 60.0;
const GREET_MIN_AWAY_SEC: f64 = 60.0;
const STALK_DWELL_SEC: f32 = 0.5;
const STALK_MAX_SEC: f32 = 6.0;
pub const POUNCE_SEC: f32 = 0.55;

/// Reactions to *how* the user works and moves (never *what* they type).
#[derive(Debug, Clone)]
pub struct ReactionController {
    pub flags: BehaviorFlags,

    // Typing rhythm reactions
    bksp_times: [f32; BKSP_BURST],
    bksp_head: usize,
    run_keys: u32,
    last_key_time: f32,
    pub annoy_sec: f32,
    pub nod_sec: f32,

    // Wall clock: break reminder, unlock greeting, time-of-day mood
    clock: Option<WallClock>,
    last_input_wall: f64,
    streak_start_wall: f64,
    last_nudge_wall: f64,
    pub nudge_sec: f32,
    locked_at_wall: Option<f64>,
    pub greet_sec: f32,
    last_morning_day: Option<u32>,

    // Cursor play: stalk + pounce
    cursor_near: bool,
    pub cursor_rel: Vec2,
    near_dwell_sec: f32,
    stalk_sec: f32,
    stalk_cooldown: f32,
    pub stalk_t: f32,
    pub pounce_sec: f32,

    sounds: Vec<SoundCue>,
}

impl Default for ReactionController {
    fn default() -> Self {
        Self {
            flags: BehaviorFlags::default(),
            bksp_times: [f32::NEG_INFINITY; BKSP_BURST],
            bksp_head: 0,
            run_keys: 0,
            last_key_time: f32::NEG_INFINITY,
            annoy_sec: 0.0,
            nod_sec: 0.0,
            clock: None,
            last_input_wall: 0.0,
            streak_start_wall: 0.0,
            last_nudge_wall: f64::NEG_INFINITY,
            nudge_sec: 0.0,
            locked_at_wall: None,
            greet_sec: 0.0,
            last_morning_day: None,
            cursor_near: false,
            cursor_rel: Vec2::default(),
            near_dwell_sec: 0.0,
            stalk_sec: 0.0,
            stalk_cooldown: 0.0,
            stalk_t: 0.0,
            pounce_sec: 0.0,
            sounds: Vec::new(),
        }
    }
}

/// What a keystroke triggered, so `PetSim` can add the matching physical impulses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyReaction {
    pub annoyed: bool,
    pub nodded: bool,
}

impl ReactionController {
    pub fn push_sound(&mut self, cue: SoundCue) {
        if self.sounds.len() < 8 {
            self.sounds.push(cue);
        }
    }

    pub fn take_sounds(&mut self) -> Vec<SoundCue> {
        std::mem::take(&mut self.sounds)
    }

    pub fn set_clock(&mut self, clock: WallClock) {
        if self.clock.is_none() {
            self.last_input_wall = clock.wall_sec;
            self.streak_start_wall = clock.wall_sec;
        }
        self.clock = Some(clock);
    }

    fn wall(&self, fallback: f32) -> f64 {
        self.clock.map(|c| c.wall_sec).unwrap_or(fallback as f64)
    }

    /// Night owl hours make the cat doze off sooner.
    pub fn idle_time_scale(&self, idle_sec: f32) -> f32 {
        match self.clock {
            Some(c) if self.flags.time_of_day_mood && idle_sec > 3.0 => {
                let h = c.local_hour;
                if !(6.0..22.0).contains(&h) {
                    1.7
                } else {
                    1.0
                }
            }
            _ => 1.0,
        }
    }

    /// First wake of the day during the morning gets a longer stretch.
    pub fn take_morning_wake(&mut self) -> bool {
        match self.clock {
            Some(c) if self.flags.time_of_day_mood && (5.0..11.0).contains(&c.local_hour) => {
                if self.last_morning_day != Some(c.day_index) {
                    self.last_morning_day = Some(c.day_index);
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    /// Record real user input for the break-reminder streak.
    pub fn note_user_activity(&mut self, time_sec: f32) {
        let now = self.wall(time_sec);
        if now - self.last_input_wall >= BREAK_GAP_SEC {
            self.streak_start_wall = now;
        }
        self.last_input_wall = now;
    }

    pub fn on_key(&mut self, key: PhysicalKey, time_sec: f32) -> KeyReaction {
        let mut out = KeyReaction::default();
        if time_sec - self.last_key_time > RUN_GAP_SEC {
            self.run_keys = 0;
        }
        self.last_key_time = time_sec;
        if !self.flags.typing_reactions {
            self.run_keys = self.run_keys.saturating_add(1);
            return out;
        }
        match key {
            PhysicalKey::Backspace => {
                self.bksp_times[self.bksp_head] = time_sec;
                self.bksp_head = (self.bksp_head + 1) % BKSP_BURST;
                let burst = self
                    .bksp_times
                    .iter()
                    .all(|&t| time_sec - t <= BKSP_WINDOW_SEC);
                if burst && self.annoy_sec < ANNOY_SEC * 0.5 {
                    self.annoy_sec = ANNOY_SEC;
                    out.annoyed = true;
                }
                // Deletions don't count toward a "finished a thought" run
                self.run_keys = self.run_keys.saturating_sub(1);
            }
            PhysicalKey::Enter => {
                if self.run_keys >= NOD_RUN_KEYS && self.annoy_sec <= 0.0 {
                    self.nod_sec = NOD_SEC;
                    out.nodded = true;
                }
                self.run_keys = 0;
            }
            _ => {
                self.run_keys = self.run_keys.saturating_add(1);
            }
        }
        out
    }

    pub fn on_session_locked(&mut self, locked: bool, time_sec: f32) -> bool {
        let now = self.wall(time_sec);
        if locked {
            self.locked_at_wall = Some(now);
            self.cursor_near = false;
            false
        } else if let Some(t0) = self.locked_at_wall.take() {
            if self.flags.greet_on_unlock && now - t0 >= GREET_MIN_AWAY_SEC {
                self.greet_sec = GREET_SEC;
                self.push_sound(SoundCue::Chirp);
                return true;
            }
            false
        } else {
            false
        }
    }

    pub fn start_greeting(&mut self) {
        self.greet_sec = GREET_SEC;
    }

    /// Cursor position relative to the cat (`None` = far away or over the head).
    pub fn on_cursor_near(&mut self, rel: Option<Vec2>) {
        match rel {
            Some(r) => {
                self.cursor_near = true;
                self.cursor_rel = r;
            }
            None => {
                self.cursor_near = false;
                self.near_dwell_sec = 0.0;
                // Leaving and coming back re-arms interest quickly
                self.stalk_cooldown = self.stalk_cooldown.min(0.8);
            }
        }
    }

    /// Returns `true` if a click turned an active stalk into a pounce.
    pub fn on_click(&mut self) -> bool {
        if self.stalk_t > 0.6 && self.pounce_sec <= 0.0 {
            self.pounce_sec = POUNCE_SEC;
            self.stalk_sec = 0.0;
            self.stalk_cooldown = 3.0;
            self.push_sound(SoundCue::Chirp);
            true
        } else {
            false
        }
    }

    pub fn force_stalk(&mut self) {
        self.cursor_near = true;
        self.cursor_rel = Vec2::new(0.6, 0.2);
        self.near_dwell_sec = STALK_DWELL_SEC;
        self.stalk_cooldown = 0.0;
        self.stalk_sec = self.stalk_sec.min(1.0);
    }

    pub fn is_active(&self) -> bool {
        self.annoy_sec > 0.0
            || self.nod_sec > 0.0
            || self.nudge_sec > 0.0
            || self.greet_sec > 0.0
            || self.pounce_sec > 0.0
            || self.stalk_t > 0.01
    }

    /// Bell curve `0 -> 1 -> 0` over a countdown timer of length `total`.
    pub fn bell(remaining: f32, total: f32) -> f32 {
        if remaining <= 0.0 {
            return 0.0;
        }
        let u = (1.0 - remaining / total).clamp(0.0, 1.0);
        (u * std::f32::consts::PI).sin()
    }

    /// Envelope with quick attack, hold, and release (for multi-second states).
    pub fn hold_env(remaining: f32, total: f32) -> f32 {
        if remaining <= 0.0 {
            return 0.0;
        }
        let elapsed = total - remaining;
        (elapsed / 0.25).min(1.0).min(remaining / 0.35).clamp(0.0, 1.0)
    }

    /// Returns `true` when a break nudge starts this step.
    pub fn step(&mut self, dt: f32, time_sec: f32, awake_and_free: bool) -> bool {
        let tick = |v: &mut f32| *v = (*v - dt).max(0.0);
        tick(&mut self.annoy_sec);
        tick(&mut self.nod_sec);
        tick(&mut self.nudge_sec);
        tick(&mut self.greet_sec);
        tick(&mut self.pounce_sec);
        tick(&mut self.stalk_cooldown);

        // Stalking: cursor lingering near an awake cat
        let can_stalk = self.flags.hunting_play && awake_and_free && self.cursor_near;
        if can_stalk {
            self.near_dwell_sec += dt;
        } else {
            self.near_dwell_sec = 0.0;
        }
        let want_stalk = can_stalk
            && self.near_dwell_sec >= STALK_DWELL_SEC
            && self.stalk_cooldown <= 0.0
            && self.pounce_sec <= 0.0;
        if want_stalk {
            self.stalk_sec += dt;
            if self.stalk_sec >= STALK_MAX_SEC {
                // Loses interest until the cursor leaves and comes back
                self.stalk_sec = 0.0;
                self.stalk_cooldown = 8.0;
            }
        } else {
            self.stalk_sec = 0.0;
        }
        let target = if want_stalk && self.stalk_sec > 0.0 { 1.0 } else { 0.0 };
        self.stalk_t = super::spring::exp_smooth(self.stalk_t, target, 5.0, dt);
        if self.stalk_t < 0.005 && target == 0.0 {
            self.stalk_t = 0.0;
        }

        // Break reminder after a long continuous streak
        let mins = self.flags.break_reminder_minutes;
        if mins > 0 && awake_and_free && self.nudge_sec <= 0.0 {
            let now = self.wall(time_sec);
            let recently_active = now - self.last_input_wall < 30.0;
            if recently_active
                && now - self.streak_start_wall >= mins as f64 * 60.0
                && now - self.last_nudge_wall >= BREAK_REPEAT_SEC
            {
                self.last_nudge_wall = now;
                self.nudge_sec = BREAK_NUDGE_SEC;
                self.push_sound(SoundCue::Meow);
                return true;
            }
        }
        false
    }
}
