use crate::camera::Camera;

use macroquad::prelude::*;

use sim::celestial_body::{BodySize, CelestialBody, ParentInfo};
use sim::vec2::Vec2;

pub fn draw_system(star: &CelestialBody, world_tick: u64, camera: &Camera) {
    draw_body(star, None, world_tick, camera);
}

fn draw_body(
    body: &CelestialBody,
    parent_info: Option<ParentInfo>,
    world_tick: u64,
    camera: &Camera,
) {
    let body_world_position = body.position(parent_info, world_tick);
    let screen_position = camera.world_to_screen(body_world_position);
    let pixel_radius = body.orbit_radius() * camera.zoom();

    draw_circle(screen_position.x, screen_position.y, 5.0, YELLOW);

    if let Some(parent) = parent_info {
        let parent_screen_position = camera.world_to_screen(parent.position);
        let current_angle = body.current_angle(parent.size, world_tick);
        let rotation = -current_angle.to_degrees() as f32;

        draw_poly_lines(
            parent_screen_position.x,
            parent_screen_position.y,
            100,
            pixel_radius as f32,
            rotation,
            1.0,
            GRAY,
        );
    }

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
            Some(ParentInfo {
                size: body.size(),
                position: body_world_position,
            }),
            world_tick,
            camera,
        );
    }
}
