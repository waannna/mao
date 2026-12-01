//! Character animation engine

use crate::utils::{Result, Error};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpritesheetMeta {
    pub frame_width: u32,
    pub frame_height: u32,
    pub animations: HashMap<String, AnimationMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnimationMeta {
    pub frames: Vec<u32>,
    pub fps: f32,
    pub loop_animation: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterState {
    pub x: f32,
    pub y: f32,
    pub velocity_x: f32,
    pub velocity_y: f32,
    pub current_animation: String,
    pub current_frame: u32,
    pub frame_timer: f32,
    pub facing_right: bool,
    pub is_moving: bool,
}

impl Default for CharacterState {
    fn default() -> Self {
        Self {
            x: 100.0,
            y: 100.0,
            velocity_x: 0.0,
            velocity_y: 0.0,
            current_animation: "idle".to_string(),
            current_frame: 0,
            frame_timer: 0.0,
            facing_right: true,
            is_moving: false,
        }
    }
}

pub struct CharacterEngine {
    pub state: CharacterState,
    pub spritesheet_meta: Option<SpritesheetMeta>,
    pub spritesheet_path: Option<PathBuf>,
    pub animations: HashMap<String, AnimationMeta>,
}

impl CharacterEngine {
    pub fn new() -> Self {
        Self {
            state: CharacterState::default(),
            spritesheet_meta: None,
            spritesheet_path: None,
            animations: HashMap::new(),
        }
    }

    pub fn load_spritesheet(&mut self, path: PathBuf, meta: SpritesheetMeta) -> Result<()> {
        self.spritesheet_path = Some(path);
        self.spritesheet_meta = Some(meta.clone());
        self.animations = meta.animations;
        Ok(())
    }

    pub fn update(&mut self, dt: f32) {
        // Update frame timer
        if let Some(anim) = self.animations.get(&self.state.current_animation) {
            self.state.frame_timer += dt;
            let frame_duration = 1.0 / anim.fps;

            if self.state.frame_timer >= frame_duration {
                self.state.frame_timer -= frame_duration;
                self.state.current_frame = (self.state.current_frame + 1) % anim.frames.len() as u32;

                if !anim.loop_animation && self.state.current_frame == 0 {
                    // Animation finished, return to idle
                    self.set_animation("idle");
                }
            }
        }

        // Physics update for movement
        if self.state.is_moving {
            self.state.x += self.state.velocity_x * dt;
            self.state.y += self.state.velocity_y * dt;
        }
    }

    pub fn set_animation(&mut self, name: &str) {
        if self.animations.contains_key(name) && self.state.current_animation != name {
            self.state.current_animation = name.to_string();
            self.state.current_frame = 0;
            self.state.frame_timer = 0.0;
        }
    }

    pub fn move_to(&mut self, target_x: f32, target_y: f32, speed: f32) {
        let dx = target_x - self.state.x;
        let dy = target_y - self.state.y;
        let dist = (dx * dx + dy * dy).sqrt();

        if dist > 1.0 {
            self.state.is_moving = true;
            self.state.velocity_x = (dx / dist) * speed;
            self.state.velocity_y = (dy / dist) * speed;
            self.state.facing_right = dx > 0.0;
            self.set_animation("walk");
        } else {
            self.state.is_moving = false;
            self.state.velocity_x = 0.0;
            self.state.velocity_y = 0.0;
            self.set_animation("idle");
        }
    }

    pub fn get_current_frame_rect(&self) -> Option<(u32, u32, u32, u32)> {
        if let Some(meta) = &self.spritesheet_meta {
            if let Some(anim) = self.animations.get(&self.state.current_animation) {
                if let Some(&frame_idx) = anim.frames.get(self.state.current_frame as usize) {
                    let cols = 16; // TODO: Calculate from image width
                    let row = frame_idx / cols;
                    let col = frame_idx % cols;
                    return Some((
                        col * meta.frame_width,
                        row * meta.frame_height,
                        meta.frame_width,
                        meta.frame_height,
                    ));
                }
            }
        }
        None
    }
}

impl Default for CharacterEngine {
    fn default() -> Self {
        Self::new()
    }
}