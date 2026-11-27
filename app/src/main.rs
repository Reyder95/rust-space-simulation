mod camera;
mod render;
mod time_controller;

use macroquad::prelude::*;

use camera::Camera;

use sim::celestial_body::BodySize;
use sim::celestial_body::CelestialBody;
use sim::star_system::StarSystem;
use sim::vec2::Vec2;
use sim::world::World;

use crate::time_controller::TimeController;

fn window_conf() -> Conf {
    Conf {
        window_title: "Space Simulation".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut main_camera = Camera::new(Vec2 { x: 0.0, y: 0.0 }, 0.000001);
    let star = generate_system();
    let mut world = World::new(StarSystem::new(star));
    world.star_system().root_body().print_recursively(
        0,
        Vec2 { x: 0.0, y: 0.0 },
        None,
        world.tick(),
    );
    let mut time_controller = TimeController::default();
    loop {
        main_camera.update();

        time_controller.update(&mut world);

        clear_background(DARKBLUE);

        draw_text(&format!("{}", world.tick()), 10.0, 20.0, 25.0, WHITE);

        render::draw_system(world.star_system().root_body(), world.tick(), &main_camera);

        next_frame().await;
    }
}

fn generate_system() -> CelestialBody {
    let mut star = CelestialBody::new("Jita", BodySize::Massive, 0.0, 0.0);

    let planet_a = CelestialBody::new("Jita IV", BodySize::Large, 150_000_000.0, 150.0);
    let planet_b = CelestialBody::new("Jita V", BodySize::Medium, 75_000_000.0, 80.0);

    let moon_a = CelestialBody::new("Moon I", BodySize::Tiny, 100_000.0, 25.8);
    let moon_b = CelestialBody::new("Moon 2", BodySize::Tiny, 150_000.0, 267.0);

    let planet_a = star.add_child(planet_a);
    planet_a.add_child(moon_a);

    let planet_b = star.add_child(planet_b);
    planet_b.add_child(moon_b);

    return star;
}
