use crate::star_system::StarSystem;

/// The data for the game world. Eventually this will hold a bunch of star systems linking into a galaxy with gates.
pub struct World {
    star_system: StarSystem,

    /// Tick counter. How many ticks elapsed since the start of the simulation.
    tick: u64,
}

impl World {
    pub fn new(star_system: StarSystem) -> Self {
        Self {
            star_system,
            tick: 0,
        }
    }

    pub fn advance_tick(&mut self) {
        self.tick += 1;
    }

    pub fn star_system(&self) -> &StarSystem {
        &self.star_system
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }
}
