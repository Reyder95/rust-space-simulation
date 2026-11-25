use macroquad::math::Vec2 as ScreenVec2;

use macroquad::prelude::*;

use sim::vec2::Vec2;

/// Pixels per second
const PAN_SPEED: f64 = 250.0;

const ZOOM_STEP: f64 = 1.1;
const ZOOM_SMOOTHING: f64 = 3.0;

pub struct Camera {
    /// The center of the camera, in km offset from the center of the star system
    center: Vec2,

    /// Current zoom factor in pixels per km
    zoom: f64,

    /// Target zoom factor in pixels per km
    target_zoom: f64,

    /// The last mouse position on the screen. Helps for drag panning. None means there is no drag in progress.
    last_mouse_position: Option<ScreenVec2>,
}

impl Camera {
    pub fn new(center: Vec2, zoom: f64) -> Self {
        Self {
            center,
            zoom,
            last_mouse_position: None,
            target_zoom: zoom,
        }
    }

    pub fn world_to_screen(&self, object_position: Vec2) -> ScreenVec2 {
        let offset = (object_position - self.center) * self.zoom;

        ScreenVec2 {
            x: (screen_width() / 2.0) + offset.x as f32,
            y: (screen_height() / 2.0) - offset.y as f32,
        }
    }

    pub fn pan(&mut self, screen_delta: ScreenVec2) {
        let km_delta = Vec2::new(
            screen_delta.x as f64 / self.zoom,
            -screen_delta.y as f64 / self.zoom,
        );
        self.center = self.center + km_delta;
    }

    pub fn update(&mut self) {
        // Handle zoom
        if (mouse_wheel().1 < 0.0) {
            self.target_zoom = self.target_zoom / ZOOM_STEP;
        }

        if (mouse_wheel().1 > 0.0) {
            self.target_zoom = self.target_zoom * ZOOM_STEP;
        }
        let t = 1.0 - (-ZOOM_SMOOTHING * get_frame_time() as f64).exp();
        self.zoom = lerp(self.zoom.ln(), self.target_zoom.ln(), t).exp();

        self.handle_drag();
        self.handle_wasd();

        if (!is_mouse_button_down(MouseButton::Right)) {
            self.last_mouse_position = None;
        }
    }

    fn handle_drag(&mut self) {
        let current_mouse_position = ScreenVec2::from(mouse_position());

        if let Some(previous) = self.last_mouse_position {
            let drag_delta = previous - current_mouse_position;

            self.pan(drag_delta);
        }
        self.last_mouse_position = Some(current_mouse_position);
    }

    fn handle_wasd(&mut self) {
        // Handle movement
        let mut direction = ScreenVec2::new(0.0, 0.0);

        if is_key_down(KeyCode::W) {
            direction.y -= 1.0;
        }

        if is_key_down(KeyCode::S) {
            direction.y += 1.0;
        }

        if is_key_down(KeyCode::A) {
            direction.x -= 1.0;
        }

        if is_key_down(KeyCode::D) {
            direction.x += 1.0;
        }

        direction = direction.normalize_or_zero();
        let velocity = direction * PAN_SPEED as f32;
        self.pan(velocity * get_frame_time());
    }

    pub fn center(&self) -> Vec2 {
        self.center
    }

    pub fn zoom(&self) -> f64 {
        self.zoom
    }

    pub fn target_zoom(&self) -> f64 {
        self.target_zoom
    }

    pub fn last_mouse_position(&self) -> Option<ScreenVec2> {
        self.last_mouse_position
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
