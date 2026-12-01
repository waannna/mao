//! Interaction engine - cursor tracking, screen zones, idle detection

use crate::utils::{Result, Error};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use parking_lot::RwLock;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InteractionConfig {
    pub follow_cursor: bool,
    pub follow_speed: f32,
    pub follow_distance: f32,
    pub idle_timeout: u64,
    pub click_reaction: bool,
    pub screen_edge_margin: f32,
    pub physics_stiffness: f32,
    pub physics_damping: f32,
    pub max_speed: f32,
}

impl Default for InteractionConfig {
    fn default() -> Self {
        Self {
            follow_cursor: true,
            follow_speed: 1.0,
            follow_distance: 50.0,
            idle_timeout: 30,
            click_reaction: true,
            screen_edge_margin: 20.0,
            physics_stiffness: 0.15,
            physics_damping: 0.85,
            max_speed: 800.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScreenZone {
    Center,
    LeftEdge,
    RightEdge,
    TopEdge,
    BottomEdge,
    CornerTopLeft,
    CornerTopRight,
    CornerBottomLeft,
    CornerBottomRight,
    TaskbarArea,
}

impl ScreenZone {
    pub fn from_point(x: f32, y: f32, screen_width: f32, screen_height: f32, margin: f32) -> Self {
        let left = x < margin;
        let right = x > screen_width - margin;
        let top = y < margin;
        let bottom = y > screen_height - margin - 40.0;

        match (left, right, top, bottom) {
            (true, false, true, false) => ScreenZone::CornerTopLeft,
            (false, true, true, false) => ScreenZone::CornerTopRight,
            (true, false, false, true) => ScreenZone::CornerBottomLeft,
            (false, true, false, true) => ScreenZone::CornerBottomRight,
            (true, false, _, _) => ScreenZone::LeftEdge,
            (false, true, _, _) => ScreenZone::RightEdge,
            (_, _, true, _) => ScreenZone::TopEdge,
            (_, _, _, true) => ScreenZone::TaskbarArea,
            _ => ScreenZone::Center,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CursorPosition {
    pub x: f32,
    pub y: f32,
    pub timestamp: u64,
}

pub struct InteractionEngine {
    config: RwLock<InteractionConfig>,
    current_position: RwLock<CursorPosition>,
    target_position: RwLock<CursorPosition>,
    last_activity: RwLock<Instant>,
    screen_bounds: RwLock<(f32, f32)>,
    is_idle: RwLock<bool>,
}

impl InteractionEngine {
    pub fn new() -> Self {
        Self {
            config: RwLock::new(InteractionConfig::default()),
            current_position: RwLock::new(CursorPosition { x: 0.0, y: 0.0, timestamp: 0 }),
            target_position: RwLock::new(CursorPosition { x: 0.0, y: 0.0, timestamp: 0 }),
            last_activity: RwLock::new(Instant::now()),
            screen_bounds: RwLock::new((1920.0, 1080.0)),
            is_idle: RwLock::new(false),
        }
    }

    pub fn update_cursor(&self, x: f32, y: f32) {
        let now = Instant::now().elapsed().as_millis() as u64;
        *self.target_position.write() = CursorPosition { x, y, timestamp: now };
        *self.last_activity.write() = Instant::now();
    }

    pub fn update_physics(&self, dt: f32) -> (f32, f32) {
        let config = self.config.read();
        let mut current = self.current_position.write();
        let target = *self.target_position.read();

        if !config.follow_cursor {
            return (current.x, current.y);
        }

        let dx = target.x - current.x;
        let dy = target.y - current.y;
        let dist = (dx * dx + dy * dy).sqrt();

        if dist < config.follow_distance {
            return (current.x, current.y);
        }

        let force_x = dx * config.physics_stiffness;
        let force_y = dy * config.physics_stiffness;

        current.x += force_x * dt;
        current.y += force_y * dt;

        current.x *= config.physics_damping;
        current.y *= config.physics_damping;

        let speed = (current.x * current.x + current.y * current.y).sqrt();
        if speed > config.max_speed * dt {
            let factor = config.max_speed * dt / speed;
            current.x *= factor;
            current.y *= factor;
        }

        let (sw, sh) = *self.screen_bounds.read();
        current.x = current.x.clamp(0.0, sw);
        current.y = current.y.clamp(0.0, sh);

        (current.x, current.y)
    }

    pub fn get_current_position(&self) -> CursorPosition {
        *self.current_position.read()
    }

    pub fn get_target_position(&self) -> CursorPosition {
        *self.target_position.read()
    }

    pub fn check_idle(&self) -> bool {
        let config = self.config.read();
        let elapsed = self.last_activity.read().elapsed();
        let is_idle = elapsed.as_secs() >= config.idle_timeout;
        *self.is_idle.write() = is_idle;
        is_idle
    }

    pub fn is_idle(&self) -> bool {
        *self.is_idle.read()
    }

    pub fn get_screen_zone(&self, x: f32, y: f32) -> ScreenZone {
        let config = self.config.read();
        let (sw, sh) = *self.screen_bounds.read();
        ScreenZone::from_point(x, y, sw, sh, config.screen_edge_margin)
    }

    pub fn set_screen_bounds(&self, width: f32, height: f32) {
        *self.screen_bounds.write() = (width, height);
    }

    pub fn get_config(&self) -> InteractionConfig {
        self.config.read().clone()
    }

    pub fn set_config(&self, config: InteractionConfig) {
        *self.config.write() = config;
    }

    pub fn trigger_click_reaction(&self, x: f32, y: f32) -> Option<String> {
        let config = self.config.read();
        if !config.click_reaction {
            return None;
        }

        let zone = self.get_screen_zone(x, y);
        let reaction = match zone {
            ScreenZone::CornerTopLeft | ScreenZone::CornerTopRight |
            ScreenZone::CornerBottomLeft | ScreenZone::CornerBottomRight => {
                Some("react_corner".to_string())
            }
            ScreenZone::TaskbarArea => Some("react_taskbar".to_string()),
            ScreenZone::LeftEdge | ScreenZone::RightEdge => Some("react_edge".to_string()),
            ScreenZone::TopEdge | ScreenZone::BottomEdge => Some("react_edge".to_string()),
            ScreenZone::Center => Some("react_click".to_string()),
        };
        reaction
    }
}

impl Default for InteractionEngine {
    fn default() -> Self {
        Self::new()
    }
}