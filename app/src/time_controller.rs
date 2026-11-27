use macroquad::time::get_frame_time;
use sim::world::World;

const TICKS_PER_SECOND: f64 = 30.0;
const MAX_TICKS_PER_FRAME: u32 = 1_000;
const TICK_DURATION: f64 = 1.0 / TICKS_PER_SECOND;

pub fn ticks_to_seconds(ticks: u64) -> f64 {
    ticks as f64 / TICKS_PER_SECOND
}

pub fn seconds_to_ticks(seconds: f64) -> u64 {
    (seconds * TICKS_PER_SECOND) as u64
}

pub struct TimeController {
    /// Seconds currently not turned into ticks
    accumulator: f64,

    /// The multiplier by which we advance time.
    speed_multiplier: f64,

    paused: bool,
}

impl Default for TimeController {
    fn default() -> Self {
        Self::new()
    }
}

impl TimeController {
    pub fn new() -> Self {
        Self {
            accumulator: 0.0,
            speed_multiplier: 1.0,
            paused: false,
        }
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    pub fn set_speed_multiplier(&mut self, new_speed_multiplier: f64) {
        self.speed_multiplier = new_speed_multiplier;
    }

    pub fn update(&mut self, world: &mut World) {
        if self.paused {
            return;
        }

        self.accumulator += get_frame_time() as f64 * self.speed_multiplier;

        let mut ticks_this_frame = 0;

        while self.accumulator >= TICK_DURATION && ticks_this_frame < MAX_TICKS_PER_FRAME {
            world.advance_tick();
            self.accumulator -= TICK_DURATION;
            ticks_this_frame += 1;
        }

        if ticks_this_frame >= MAX_TICKS_PER_FRAME {
            self.accumulator = 0.0;
        }
    }
}
