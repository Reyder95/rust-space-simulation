use std::f64::consts::TAU;

use crate::vec2::Vec2;

/// A tuning scalar for the speed at which the simulation makes bodies orbit
const ORBIT_PERIOD_K: f64 = 0.003;

/// CelestialBodies are anything that can take up space in a system. Stars, planets, space stations, moons, etc.
pub struct CelestialBody {
    name: String,
    /// A general size enum for the CelestialBody
    size: BodySize,
    /// Radius from its center orbit point, in kilometers
    orbit_radius: f64,
    /// Angle around the center. In radians
    starting_orbit_angle: f64,
    /// The bodies that orbit this body
    children: Vec<CelestialBody>,
}

impl CelestialBody {
    /// Creates a CelestialBody without any children. Takes the angle in degrees.
    pub fn new(
        name: impl Into<String>,
        size: BodySize,
        orbit_radius: f64,
        starting_orbit_angle_degrees: f64,
    ) -> Self {
        Self::with_children(
            name,
            size,
            orbit_radius,
            starting_orbit_angle_degrees,
            Vec::new(),
        )
    }

    /// Creates a CelestialBody with a specified vector of children. Takes the angle in degrees.
    pub fn with_children(
        name: impl Into<String>,
        size: BodySize,
        orbit_radius: f64,
        starting_orbit_angle_degrees: f64,
        children: Vec<CelestialBody>,
    ) -> Self {
        Self {
            name: name.into(),
            size,
            orbit_radius,
            starting_orbit_angle: starting_orbit_angle_degrees.to_radians(),
            children,
        }
    }

    pub fn add_child(&mut self, body: CelestialBody) -> &mut CelestialBody {
        self.children.push(body);

        self.children
            .last_mut()
            .expect("There is no child to retrieve for this CelestialBody")
    }

    pub fn print_recursively(
        &self,
        indent_count: usize,
        parent_info: Option<ParentInfo>,
        world_tick: u64,
    ) {
        let indent = "\t";
        let position = self.position(parent_info, world_tick);

        print!("{}", indent.repeat(indent_count));

        if self.orbit_radius > 0.0 {
            println!(
                "{} ({} km | {:.2}°) ({:.2} km, {:.2} km)",
                self.name,
                self.orbit_radius,
                self.starting_orbit_angle.to_degrees(),
                position.x,
                position.y
            );
        } else {
            println!("{}", self.name)
        }

        for child in &self.children {
            child.print_recursively(
                indent_count + 1,
                Some(ParentInfo {
                    size: self.size,
                    position: position,
                }),
                world_tick,
            );
        }
    }

    pub fn position(&self, parent_info: Option<ParentInfo>, world_tick: u64) -> Vec2 {
        let Some(parent) = parent_info else {
            return Vec2::new(0.0, 0.0);
        };

        if self.orbit_radius == 0.0 {
            return parent.position;
        }

        let current_angle = self.current_angle(parent.size, world_tick);

        let offset = Vec2 {
            x: self.orbit_radius * current_angle.cos(),
            y: self.orbit_radius * current_angle.sin(),
        };

        parent.position + offset
    }

    pub fn current_angle(&self, parent_size: BodySize, world_tick: u64) -> f64 {
        let period = calculate_orbit_period(parent_size.mass(), self.orbit_radius);
        self.starting_orbit_angle + TAU * (world_tick as f64 / period)
    }

    // Getters

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn children(&self) -> &[CelestialBody] {
        &self.children
    }

    pub fn orbit_radius(&self) -> f64 {
        self.orbit_radius
    }

    pub fn starting_orbit_angle(&self) -> f64 {
        self.starting_orbit_angle
    }

    pub fn size(&self) -> BodySize {
        self.size
    }
}

/// The general size class of a body
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum BodySize {
    Tiny,
    Small,
    Medium,
    Large,

    /// Typical Star
    Massive,

    /// Typical Black Hole
    ExtraMassive,
}

impl BodySize {
    /// Returns a mass in Earth masses based on a BodySize
    pub fn mass(self) -> f64 {
        match self {
            Self::Tiny => 0.012,
            Self::Small => 0.055,
            Self::Medium => 1.0,
            Self::Large => 318.0,
            Self::Massive => 333_000.0,
            Self::ExtraMassive => 3_300_000.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ParentInfo {
    pub size: BodySize,
    pub position: Vec2,
}

fn calculate_orbit_period(parent_mass: f64, child_orbit_radius: f64) -> f64 {
    ORBIT_PERIOD_K * (child_orbit_radius.powi(3) / parent_mass).sqrt()
}
