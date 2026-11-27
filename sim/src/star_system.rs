use crate::celestial_body::CelestialBody;

pub struct StarSystem {
    /// The root body of the star system. This could be stars, black holes, or other things.
    root_body: CelestialBody,
}

impl StarSystem {
    pub fn new(root_body: CelestialBody) -> Self {
        Self { root_body }
    }

    pub fn root_body(&self) -> &CelestialBody {
        &self.root_body
    }
}
