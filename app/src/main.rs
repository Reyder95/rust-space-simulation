mod camera;
mod render;

use macroquad::prelude::*;

use camera::Camera;

use sim::celestial_body::CelestialBody;
use sim::vec2::Vec2;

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
    let mut main_camera = Camera::new(Vec2 { x: 0.0, y: 0.0 }, 0.0004);
    let star = &generate_base_main();
    loop {
        main_camera.update();

        // Sim: step time (later)

        clear_background(DARKBLUE);

        render::draw_system(star, &main_camera);

        next_frame().await;
    }
}

fn generate_base_main() -> CelestialBody {
    let mut star = CelestialBody::new("Jita", 0.0, 0.0);

    let planet_a = CelestialBody::new("Jita IV", 215000.0, 150.0);
    let planet_b = CelestialBody::new("Jita V", 800000.0, 80.0);

    let moon_a = CelestialBody::new("Moon I", 100000.0, 25.8);
    let moon_b = CelestialBody::new("Moon 2", 150000.0, 267.0);

    let planet_a = star.add_child(planet_a);
    planet_a.add_child(moon_a);

    let planet_b = star.add_child(planet_b);
    planet_b.add_child(moon_b);

    star.print_recursively(0, Vec2 { x: 0.0, y: 0.0 });

    return star;
}
