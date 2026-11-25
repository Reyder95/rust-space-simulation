/// CelestialBodies are anything that can take up space in a system. Stars, planets, space stations, moons, etc.
use crate::vec2::Vec2;

pub struct CelestialBody {
    name: String,
    /// Radius from its center orbit point, in kilometers
    orbit_radius: f64,
    /// Angle around the center. In radians
    orbit_angle: f64,
    /// The bodies that orbit this body
    children: Vec<CelestialBody>,
}

impl CelestialBody {
    /// Creates a CelestialBody without any children. Takes the angle in degrees.
    pub fn new(name: impl Into<String>, orbit_radius: f64, orbit_angle_degrees: f64) -> Self {
        Self::with_children(name, orbit_radius, orbit_angle_degrees, Vec::new())
    }

    /// Creates a CelestialBody with a specified vector of children. Takes the angle in degrees.
    pub fn with_children(
        name: impl Into<String>,
        orbit_radius: f64,
        orbit_angle_degrees: f64,
        children: Vec<CelestialBody>,
    ) -> Self {
        Self {
            name: name.into(),
            orbit_radius,
            orbit_angle: orbit_angle_degrees.to_radians(),
            children,
        }
    }

    pub fn add_child(&mut self, body: CelestialBody) -> &mut CelestialBody {
        self.children.push(body);

        self.children
            .last_mut()
            .expect("There is no child to retrieve for this CelestialBody")
    }

    pub fn print_recursively(&self, indent_count: usize, parent_position: Vec2) {
        let indent = "\t";
        let position = self.position(parent_position);

        print!("{}", indent.repeat(indent_count));

        if self.orbit_radius > 0.0 {
            println!(
                "{} ({} km | {:.2}°) ({:.2} km, {:.2} km)",
                self.name,
                self.orbit_radius,
                self.orbit_angle.to_degrees(),
                position.x,
                position.y
            );
        } else {
            println!("{}", self.name)
        }

        for child in &self.children {
            child.print_recursively(indent_count + 1, position);
        }
    }

    pub fn position(&self, parent_position: Vec2) -> Vec2 {
        let offset = Vec2 {
            x: self.orbit_radius * self.orbit_angle.cos(),
            y: self.orbit_radius * self.orbit_angle.sin(),
        };

        parent_position + offset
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

    pub fn orbit_angle(&self) -> f64 {
        self.orbit_angle
    }
}
