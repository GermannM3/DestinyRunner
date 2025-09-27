//! Platform system for platformer gameplay
//! Author: MiniMax Agent

use crate::world::*;
use crate::core::*;
use crate::combat::WeaponType;
use glam::{Vec3, Quat};

/// Platform material types
#[derive(Debug, Clone, Copy)]
pub enum PlatformMaterial {
    Metal,
    Stone,
    Wood,
    Glass,
    Energy,
    Ice,
    Lava,
    Organic,
}

/// Movement path for moving platforms
#[derive(Debug, Clone)]
pub struct MovementPath {
    pub points: Vec<Vec3>,
    pub current_point: usize,
    pub speed: f32,
    pub loop_mode: LoopMode,
    pub wait_time: f32,
    pub current_wait: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum LoopMode {
    Once,
    Loop,
    PingPong,
}

/// Trigger conditions for platform activation
#[derive(Debug, Clone)]
pub enum TriggerCondition {
    PlayerNearby(f32),        // Distance
    PlayerStandingOn,
    EnemiesCleared,
    SwitchActivated(u32),     // Switch ID
    TimeDelay(f32),           // Seconds
    ObjectiveCompleted(u32),  // Objective ID
    WeaponFired(WeaponType),
    HealthBelow(f32),         // Health percentage
}

/// Environmental hazard on platforms
#[derive(Debug, Clone)]
pub struct EnvironmentalHazard {
    pub position: Vec3,
    pub size: Vec3,
    pub hazard_type: HazardType,
    pub damage_per_second: f32,
    pub is_active: bool,
    pub activation_delay: f32,
    pub warning_time: f32,
    pub effect_duration: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum HazardType {
    Lava,
    Electricity,
    Poison,
    Spikes,
    LaserGrid,
    Crushing,
    Freezing,
    Radiation,
}

impl Platform {
    pub fn new(id: u32, position: Vec3, size: Vec3, platform_type: PlatformType) -> Self {
        Self {
            id,
            position,
            size,
            rotation: Quat::IDENTITY,
            platform_type,
            material: PlatformMaterial::Metal,
            is_active: true,
            movement_path: None,
            trigger_conditions: Vec::new(),
            connected_platforms: Vec::new(),
        }
    }
    
    pub fn update(&mut self, delta_time: f32) {
        if !self.is_active {
            return;
        }
        
        match self.platform_type {
            PlatformType::Moving => {
                self.update_movement(delta_time);
            },
            PlatformType::Rotating => {
                self.update_rotation(delta_time);
            },
            PlatformType::Disappearing => {
                self.update_disappearing(delta_time);
            },
            _ => {}
        }
    }
    
    fn update_movement(&mut self, delta_time: f32) {
        if let Some(ref mut path) = self.movement_path {
            if path.current_wait > 0.0 {
                path.current_wait -= delta_time;
                return;
            }
            
            if path.points.len() < 2 {
                return;
            }
            
            let current_target = path.points[path.current_point];
            let direction = (current_target - self.position).normalize();
            let movement = direction * path.speed * delta_time;
            
            // Check if we've reached the target
            let distance_to_target = (current_target - self.position).length();
            if distance_to_target <= movement.length() {
                self.position = current_target;
                path.current_wait = path.wait_time;
                
                // Move to next point
                match path.loop_mode {
                    LoopMode::Once => {
                        if path.current_point < path.points.len() - 1 {
                            path.current_point += 1;
                        }
                    },
                    LoopMode::Loop => {
                        path.current_point = (path.current_point + 1) % path.points.len();
                    },
                    LoopMode::PingPong => {
                        // Implementation for ping-pong movement
                        if path.current_point == path.points.len() - 1 {
                            path.points.reverse();
                            path.current_point = 1;
                        } else {
                            path.current_point += 1;
                        }
                    }
                }
            } else {
                self.position += movement;
            }
        }
    }
    
    fn update_rotation(&mut self, delta_time: f32) {
        let rotation_speed = 0.5; // Radians per second
        let rotation = Quat::from_rotation_y(rotation_speed * delta_time);
        self.rotation = self.rotation * rotation;
    }
    
    fn update_disappearing(&mut self, _delta_time: f32) {
        // Implement disappearing platform logic
        // This would check if player is standing on it and start disappearing timer
    }
    
    pub fn check_triggers(&mut self, player_position: Vec3, player_health: f32) -> bool {
        for condition in &self.trigger_conditions {
            match condition {
                TriggerCondition::PlayerNearby(distance) => {
                    if (player_position - self.position).length() <= *distance {
                        return true;
                    }
                },
                TriggerCondition::PlayerStandingOn => {
                    if self.is_player_on_platform(player_position) {
                        return true;
                    }
                },
                TriggerCondition::HealthBelow(threshold) => {
                    if player_health <= *threshold {
                        return true;
                    }
                },
                _ => {}
            }
        }
        false
    }
    
    fn is_player_on_platform(&self, player_position: Vec3) -> bool {
        let platform_min = self.position - self.size * 0.5;
        let platform_max = self.position + self.size * 0.5;
        
        player_position.x >= platform_min.x && player_position.x <= platform_max.x &&
        player_position.z >= platform_min.z && player_position.z <= platform_max.z &&
        player_position.y >= platform_min.y && player_position.y <= platform_max.y + 2.0
    }
    
    pub fn activate(&mut self) {
        self.is_active = true;
    }
    
    pub fn deactivate(&mut self) {
        self.is_active = false;
    }
    
    pub fn get_surface_normal(&self) -> Vec3 {
        // For now, assume platforms are always horizontal
        Vec3::Y
    }
    
    pub fn get_friction(&self) -> f32 {
        match self.material {
            PlatformMaterial::Metal => 0.7,
            PlatformMaterial::Stone => 0.8,
            PlatformMaterial::Wood => 0.6,
            PlatformMaterial::Glass => 0.3,
            PlatformMaterial::Energy => 0.5,
            PlatformMaterial::Ice => 0.1,
            PlatformMaterial::Lava => 0.9,
            PlatformMaterial::Organic => 0.8,
        }
    }
    
    pub fn get_bounce_factor(&self) -> f32 {
        match self.platform_type {
            PlatformType::JumpPad => 2.0,
            _ => match self.material {
                PlatformMaterial::Energy => 1.2,
                PlatformMaterial::Metal => 0.3,
                PlatformMaterial::Stone => 0.1,
                _ => 0.2,
            }
        }
    }
    
    pub fn causes_damage(&self) -> Option<f32> {
        match self.material {
            PlatformMaterial::Lava => Some(20.0), // Damage per second
            _ => None,
        }
    }
    
    pub fn get_movement_modifier(&self) -> f32 {
        match self.material {
            PlatformMaterial::Ice => 0.3,  // Slippery
            PlatformMaterial::Lava => 0.7, // Slow movement
            _ => 1.0,
        }
    }
}

impl MovementPath {
    pub fn new(points: Vec<Vec3>, speed: f32) -> Self {
        Self {
            points,
            current_point: 0,
            speed,
            loop_mode: LoopMode::Loop,
            wait_time: 0.0,
            current_wait: 0.0,
        }
    }
    
    pub fn linear(start: Vec3, end: Vec3, speed: f32) -> Self {
        Self::new(vec![start, end], speed)
    }
    
    pub fn circular(center: Vec3, radius: f32, segments: u32, speed: f32) -> Self {
        let mut points = Vec::new();
        for i in 0..segments {
            let angle = (i as f32 / segments as f32) * 2.0 * std::f32::consts::PI;
            let point = center + Vec3::new(
                angle.cos() * radius,
                0.0,
                angle.sin() * radius,
            );
            points.push(point);
        }
        Self::new(points, speed)
    }
}

impl EnvironmentalHazard {
    pub fn new(position: Vec3, size: Vec3, hazard_type: HazardType) -> Self {
        Self {
            position,
            size,
            hazard_type,
            damage_per_second: hazard_type.get_damage(),
            is_active: true,
            activation_delay: 0.0,
            warning_time: hazard_type.get_warning_time(),
            effect_duration: 0.0,
        }
    }
    
    pub fn update(&mut self, delta_time: f32) {
        if self.activation_delay > 0.0 {
            self.activation_delay -= delta_time;
            return;
        }
        
        if self.warning_time > 0.0 {
            self.warning_time -= delta_time;
            return;
        }
        
        if self.effect_duration > 0.0 {
            self.effect_duration -= delta_time;
            if self.effect_duration <= 0.0 {
                self.is_active = false;
            }
        }
    }
    
    pub fn is_player_in_hazard(&self, player_position: Vec3) -> bool {
        if !self.is_active || self.warning_time > 0.0 {
            return false;
        }
        
        let min = self.position - self.size * 0.5;
        let max = self.position + self.size * 0.5;
        
        player_position.x >= min.x && player_position.x <= max.x &&
        player_position.y >= min.y && player_position.y <= max.y &&
        player_position.z >= min.z && player_position.z <= max.z
    }
    
    pub fn get_damage_per_second(&self) -> f32 {
        if self.is_active && self.warning_time <= 0.0 {
            self.damage_per_second
        } else {
            0.0
        }
    }
}

impl HazardType {
    pub fn get_damage(&self) -> f32 {
        match self {
            HazardType::Lava => 25.0,
            HazardType::Electricity => 15.0,
            HazardType::Poison => 8.0,
            HazardType::Spikes => 30.0,
            HazardType::LaserGrid => 40.0,
            HazardType::Crushing => 100.0,
            HazardType::Freezing => 5.0,
            HazardType::Radiation => 12.0,
        }
    }
    
    pub fn get_warning_time(&self) -> f32 {
        match self {
            HazardType::LaserGrid => 2.0,
            HazardType::Crushing => 3.0,
            HazardType::Electricity => 1.0,
            _ => 0.0,
        }
    }
    
    pub fn get_color(&self) -> [f32; 3] {
        match self {
            HazardType::Lava => [1.0, 0.3, 0.0],
            HazardType::Electricity => [0.8, 0.8, 1.0],
            HazardType::Poison => [0.5, 1.0, 0.3],
            HazardType::Spikes => [0.6, 0.6, 0.6],
            HazardType::LaserGrid => [1.0, 0.2, 0.2],
            HazardType::Crushing => [0.4, 0.4, 0.4],
            HazardType::Freezing => [0.7, 0.9, 1.0],
            HazardType::Radiation => [0.9, 1.0, 0.2],
        }
    }
}

/// Platform collection for managing multiple platforms
#[derive(Debug)]
pub struct PlatformManager {
    pub platforms: HashMap<u32, Platform>,
    pub hazards: Vec<EnvironmentalHazard>,
}

impl PlatformManager {
    pub fn new() -> Self {
        Self {
            platforms: HashMap::new(),
            hazards: Vec::new(),
        }
    }
    
    pub fn add_platform(&mut self, platform: Platform) {
        self.platforms.insert(platform.id, platform);
    }
    
    pub fn add_hazard(&mut self, hazard: EnvironmentalHazard) {
        self.hazards.push(hazard);
    }
    
    pub fn update(&mut self, delta_time: f32, player_position: Vec3, player_health: f32) {
        // Update platforms
        for platform in self.platforms.values_mut() {
            platform.update(delta_time);
            
            // Check triggers
            if platform.check_triggers(player_position, player_health) {
                platform.activate();
            }
        }
        
        // Update hazards
        for hazard in &mut self.hazards {
            hazard.update(delta_time);
        }
        
        // Remove inactive hazards
        self.hazards.retain(|h| h.is_active || h.activation_delay > 0.0);
    }
    
    pub fn get_platform_at_position(&self, position: Vec3) -> Option<&Platform> {
        self.platforms.values().find(|platform| {
            let min = platform.position - platform.size * 0.5;
            let max = platform.position + platform.size * 0.5;
            
            position.x >= min.x && position.x <= max.x &&
            position.z >= min.z && position.z <= max.z &&
            position.y >= min.y - 1.0 && position.y <= max.y + 1.0
        })
    }
    
    pub fn get_hazard_damage(&self, player_position: Vec3) -> f32 {
        self.hazards
            .iter()
            .filter(|h| h.is_player_in_hazard(player_position))
            .map(|h| h.get_damage_per_second())
            .sum()
    }
    
    pub fn activate_platform(&mut self, platform_id: u32) {
        if let Some(platform) = self.platforms.get_mut(&platform_id) {
            platform.activate();
        }
    }
    
    pub fn deactivate_platform(&mut self, platform_id: u32) {
        if let Some(platform) = self.platforms.get_mut(&platform_id) {
            platform.deactivate();
        }
    }
    
    pub fn trigger_connected_platforms(&mut self, platform_id: u32) {
        if let Some(platform) = self.platforms.get(&platform_id) {
            let connected = platform.connected_platforms.clone();
            for connected_id in connected {
                self.activate_platform(connected_id);
            }
        }
    }
}
