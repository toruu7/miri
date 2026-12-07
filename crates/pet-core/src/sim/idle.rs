use super::spring::Spring1D;

/// Small autonomous fidgets played during the calm `3 s .. 13 s` idle window so a resting cat
/// never looks frozen. None of them touch `idle_sec`, so the sleep/park lifecycle is unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdleActivity {
    None,
    /// Raise the left front paw to the mouth and give it a few licks.
    Groom,
    /// Quick double flick of the tail tip.
    TailFlick,
    /// Single ear swivel toward an imagined sound.
    EarFlick,
}

pub const IDLE_ACTIVITY_WINDOW: std::ops::Range<f32> = 3.0..13.0;
const GROOM_SEC: f32 = 2.6;
const TAIL_FLICK_SEC: f32 = 0.7;

#[derive(Debug, Clone)]
pub struct IdleController {
    pub activity: IdleActivity,
    elapsed: f32,
    cooldown: f32,
    /// Smoothed paw-to-mouth blend `[0, 1]` while grooming.
    pub groom: Spring1D,
    /// Lick cycle phase (radians) while grooming.
    pub lick_phase: f32,
    /// Tail-tip flick offset spring.
    pub tail_flick: Spring1D,
    tail_flicks_done: u8,
    /// `Some(left_side)` for a single frame when an ear flick should fire.
    pending_ear_flick: Option<bool>,
    rng: u32,
}

impl Default for IdleController {
    fn default() -> Self {
        Self {
            activity: IdleActivity::None,
            elapsed: 0.0,
            cooldown: 1.2,
            groom: Spring1D::new(0.0, 10.0, 0.92, 0.004, 0.02),
            lick_phase: 0.0,
            tail_flick: Spring1D::new(0.0, 26.0, 0.42, 0.004, 0.03),
            tail_flicks_done: 0,
            pending_ear_flick: None,
            rng: 0x2545_F491,
        }
    }
}

impl IdleController {
    fn next_rand(&mut self) -> u32 {
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.rng >> 8
    }

    /// Abort any fidget immediately (user input, privacy, sleep, designer preview...).
    pub fn cancel(&mut self) {
        self.activity = IdleActivity::None;
        self.elapsed = 0.0;
        self.cooldown = self.cooldown.max(1.2);
        self.groom.set_target(0.0);
    }

    /// Designer preview: keep the paw up at the mouth, licking.
    pub fn hold_groom(&mut self) {
        self.activity = IdleActivity::Groom;
        self.elapsed = self.elapsed.min(1.0);
    }

    pub fn take_ear_flick(&mut self) -> Option<bool> {
        self.pending_ear_flick.take()
    }

    pub fn is_grooming(&self) -> bool {
        self.activity == IdleActivity::Groom
    }

    /// `0..1` eased paw-to-mouth amount for rendering & eyelids.
    pub fn groom_t(&self) -> f32 {
        self.groom.pos().clamp(0.0, 1.0)
    }

    /// Licks only happen once the paw is up at the mouth.
    pub fn licking(&self) -> f32 {
        if self.groom_t() > 0.75 {
            (self.lick_phase.sin() * 0.5 + 0.5) * ((self.groom_t() - 0.75) / 0.25)
        } else {
            0.0
        }
    }

    pub fn is_active(&self) -> bool {
        self.activity != IdleActivity::None || self.groom.is_active() || self.tail_flick.is_active()
    }

    /// Returns NaN-reset count.
    pub fn step(&mut self, dt: f32, idle_sec: f32, allowed: bool) -> u64 {
        let mut nan = 0;
        if !allowed || !IDLE_ACTIVITY_WINDOW.contains(&idle_sec) {
            if self.activity != IdleActivity::None {
                self.cancel();
            }
            // Re-arm a short random delay for the next idle window
            if idle_sec < IDLE_ACTIVITY_WINDOW.start {
                self.cooldown = 0.6 + (self.rng % 200) as f32 / 100.0;
            }
        } else {
            match self.activity {
                IdleActivity::None => {
                    self.cooldown -= dt;
                    if self.cooldown <= 0.0 {
                        let roll = self.next_rand() % 100;
                        self.activity = if roll < 40 {
                            IdleActivity::Groom
                        } else if roll < 75 {
                            IdleActivity::TailFlick
                        } else {
                            IdleActivity::EarFlick
                        };
                        self.elapsed = 0.0;
                        self.tail_flicks_done = 0;
                        self.lick_phase = 0.0;
                    }
                }
                IdleActivity::Groom => {
                    self.elapsed += dt;
                    let up = self.elapsed < GROOM_SEC - 0.55;
                    self.groom.set_target(if up { 1.0 } else { 0.0 });
                    if self.groom_t() > 0.6 {
                        self.lick_phase += dt * 11.0;
                    }
                    if self.elapsed >= GROOM_SEC && self.groom.pos() < 0.05 {
                        self.finish();
                    }
                }
                IdleActivity::TailFlick => {
                    self.elapsed += dt;
                    let due = (self.elapsed / 0.28) as u8;
                    if self.tail_flicks_done < 2 && due >= self.tail_flicks_done {
                        let dir = if self.tail_flicks_done == 0 { 1.0 } else { -0.8 };
                        self.tail_flick.impulse(dir * 24.0);
                        self.tail_flicks_done += 1;
                    }
                    if self.elapsed >= TAIL_FLICK_SEC {
                        self.finish();
                    }
                }
                IdleActivity::EarFlick => {
                    self.pending_ear_flick = Some(self.next_rand().is_multiple_of(2));
                    self.finish();
                }
            }
        }

        if self.activity != IdleActivity::Groom {
            self.groom.set_target(0.0);
        }
        if self.groom.step(dt) {
            nan += 1;
        }
        self.tail_flick.set_target(0.0);
        if self.tail_flick.step(dt) {
            nan += 1;
        }
        nan
    }

    fn finish(&mut self) {
        self.activity = IdleActivity::None;
        self.elapsed = 0.0;
        self.cooldown = 2.4 + (self.next_rand() % 260) as f32 / 100.0;
    }
}
