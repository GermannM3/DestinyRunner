//! Game components
//! Author: MiniMax Agent

use glam::{Vec3, Quat};
use crate::core::Transform;

/// Health component
#[derive(Debug, Clone, Copy)]
pub struct Health {
    pub current: f32,
    pub max: f32,
    pub regeneration_rate: f32,
    pub last_damage_time: f32,
    pub regeneration_delay: f32,
}

impl Health {
    pub fn new(max_health: f32) -> Self {
        Self {
            current: max_health,
            max: max_health,
            regeneration_rate: 10.0, // HP per second
            last_damage_time: 0.0,
            regeneration_delay: 3.0, // Seconds before regen starts
        }
    }
    
    pub fn take_damage(&mut self, damage: f32, current_time: f32) {
        self.current = (self.current - damage).max(0.0);
        self.last_damage_time = current_time;
    }
    
    pub fn update(&mut self, delta_time: f32, current_time: f32) {
        if self.current < self.max && current_time - self.last_damage_time > self.regeneration_delay {
            self.current = (self.current + self.regeneration_rate * delta_time).min(self.max);
        }
    }
    
    pub fn is_alive(&self) -> bool {
        self.current > 0.0
    }
    
    pub fn health_percentage(&self) -> f32 {
        self.current / self.max
    }
}

/// Movement component
#[derive(Debug, Clone, Copy)]
pub struct Movement {
    pub velocity: Vec3,
    pub acceleration: Vec3,
    pub max_speed: f32,
    pub friction: f32,
    pub air_friction: f32,
    pub jump_force: f32,
    pub is_grounded: bool,
    pub can_double_jump: bool,
    pub has_double_jumped: bool,
}

impl Default for Movement {
    fn default() -> Self {
        Self {
            velocity: Vec3::ZERO,
            acceleration: Vec3::ZERO,
            max_speed: 8.0,
            friction: 0.8,
            air_friction: 0.95,
            jump_force: 15.0,
            is_grounded: false,
            can_double_jump: false,
            has_double_jumped: false,
        }
    }
}

impl Movement {
    pub fn apply_force(&mut self, force: Vec3) {
        self.acceleration += force;
    }
    
    pub fn update(&mut self, delta_time: f32) {
        // Apply acceleration
        self.velocity += self.acceleration * delta_time;
        
        // Apply friction
        let friction = if self.is_grounded { self.friction } else { self.air_friction };
        self.velocity.x *= friction;
        self.velocity.z *= friction;
        
        // Clamp horizontal speed
        let horizontal_speed = (self.velocity.x * self.velocity.x + self.velocity.z * self.velocity.z).sqrt();
        if horizontal_speed > self.max_speed {
            let scale = self.max_speed / horizontal_speed;
            self.velocity.x *= scale;
            self.velocity.z *= scale;
        }
        
        // Reset acceleration
        self.acceleration = Vec3::ZERO;
    }
    
    pub fn jump(&mut self) {
        if self.is_grounded {
            self.velocity.y = self.jump_force;
            self.is_grounded = false;
            self.has_double_jumped = false;
        } else if self.can_double_jump && !self.has_double_jumped {
            self.velocity.y = self.jump_force * 0.8;
            self.has_double_jumped = true;
        }
    }
    
    pub fn land(&mut self) {
        self.is_grounded = true;
        self.has_double_jumped = false;
        if self.velocity.y < 0.0 {
            self.velocity.y = 0.0;
        }
    }
}

/// Renderable component
#[derive(Debug, Clone)]
pub struct Renderable {
    pub model_id: Option<u32>,
    pub texture_id: Option<u32>,
    pub material_id: Option<u32>,
    pub visible: bool,
    pub cast_shadows: bool,
    pub receive_shadows: bool,
    pub scale: Vec3,
}

impl Default for Renderable {
    fn default() -> Self {
        Self {
            model_id: None,
            texture_id: None,
            material_id: None,
            visible: true,
            cast_shadows: true,
            receive_shadows: true,
            scale: Vec3::ONE,
        }
    }
}

/// Collider component
#[derive(Debug, Clone, Copy)]
pub struct Collider {
    pub shape: ColliderShape,
    pub is_trigger: bool,
    pub collision_layer: u32,
    pub collision_mask: u32,
}

#[derive(Debug, Clone, Copy)]
pub enum ColliderShape {
    Box { size: Vec3 },
    Sphere { radius: f32 },
    Capsule { height: f32, radius: f32 },
}

impl Default for Collider {
    fn default() -> Self {
        Self {
            shape: ColliderShape::Box { size: Vec3::ONE },
            is_trigger: false,
            collision_layer: 1,
            collision_mask: 0xFFFFFFFF,
        }
    }
}

/// Audio source component
#[derive(Debug, Clone)]
pub struct AudioSource {
    pub sound_id: Option<u32>,
    pub volume: f32,
    pub pitch: f32,
    pub is_looping: bool,
    pub is_playing: bool,
    pub is_3d: bool,
    pub max_distance: f32,
}

impl Default for AudioSource {
    fn default() -> Self {
        Self {
            sound_id: None,
            volume: 1.0,
            pitch: 1.0,
            is_looping: false,
            is_playing: false,
            is_3d: true,
            max_distance: 100.0,
        }
    }
}

/// Animation component
#[derive(Debug, Clone)]
pub struct Animation {
    pub current_animation: String,
    pub animation_time: f32,
    pub animation_speed: f32,
    pub is_playing: bool,
    pub is_looping: bool,
    pub animations: std::collections::HashMap<String, AnimationClip>,
}

#[derive(Debug, Clone)]
pub struct AnimationClip {
    pub name: String,
    pub duration: f32,
    pub loop_mode: AnimationLoopMode,
}

#[derive(Debug, Clone, Copy)]
pub enum AnimationLoopMode {
    Once,
    Loop,
    PingPong,
}

impl Default for Animation {
    fn default() -> Self {
        Self {
            current_animation: "idle".to_string(),
            animation_time: 0.0,
            animation_speed: 1.0,
            is_playing: true,
            is_looping: true,
            animations: std::collections::HashMap::new(),
        }
    }
}

impl Animation {
    pub fn play(&mut self, animation_name: &str) {
        if self.animations.contains_key(animation_name) {
            self.current_animation = animation_name.to_string();
            self.animation_time = 0.0;
            self.is_playing = true;
        }
    }
    
    pub fn update(&mut self, delta_time: f32) {
        if !self.is_playing {
            return;
        }
        
        if let Some(clip) = self.animations.get(&self.current_animation) {
            self.animation_time += delta_time * self.animation_speed;
            
            match clip.loop_mode {
                AnimationLoopMode::Once => {
                    if self.animation_time >= clip.duration {
                        self.animation_time = clip.duration;
                        self.is_playing = false;
                    }
                },
                AnimationLoopMode::Loop => {
                    if self.animation_time >= clip.duration {
                        self.animation_time = 0.0;
                    }
                },
                AnimationLoopMode::PingPong => {
                    if self.animation_time >= clip.duration {
                        self.animation_speed *= -1.0;
                        self.animation_time = clip.duration;
                    } else if self.animation_time <= 0.0 {
                        self.animation_speed *= -1.0;
                        self.animation_time = 0.0;
                    }
                }
            }
        }
    }
}
