use crate::camera::Camera;

use macroquad::prelude::*;

use sim::celestial_body::{BodySize, CelestialBody};
use sim::vec2::Vec2;

pub fn draw_system(star: &CelestialBody, world_tick: u64, camera: &Camera) {
    draw_body(star, Vec2::new(0.0, 0.0), None, world_tick, camera);
}

fn draw_body(
    body: &CelestialBody,
    parent_world_position: Vec2,
    parent_body_size: Option<BodySize>,
    world_tick: u64,
    camera: &Camera,
) {
    let body_world_position = body.position(parent_world_position, parent_body_size, world_tick);
    let screen_position = camera.world_to_screen(body_world_position);
    let parent_screen_position = camera.world_to_screen(parent_world_position);
    let pixel_radius = body.orbit_radius() * camera.zoom();

    draw_circle(screen_position.x, screen_position.y, 5.0, YELLOW);
    draw_poly_lines(
        parent_screen_position.x,
        parent_screen_position.y,
        200,
        pixel_radius as f32,
        0.0,
        1.0,
        GRAY,
    );
    draw_text(
        body.name(),
        screen_position.x,
        screen_position.y,
        20.0,
        WHITE,
    );

    for child in body.children() {
        draw_body(
            child,
            body_world_position,
            Some(body.size()),
            world_tick,
            camera,
        );
    }
}
