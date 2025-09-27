//! Projectile system for weapons
//! Author: MiniMax Agent

use crate::core::*;
use glam::Vec3;
use std::collections::HashMap;

/// Types of projectiles
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectileType {
    Bullet,
    Rocket,
    Grenade,
    Energy,
    Arrow,
    Sword, // For melee "projectiles"
}

/// Individual projectile instance
#[derive(Debug, Clone)]
pub struct Projectile {
    pub id: u64,
    pub projectile_type: ProjectileType,
    pub position: Vec3,
    pub velocity: Vec3,
    pub damage: f32,
    pub max_range: f32,
    pub traveled_distance: f32,
    pub damage_type: DamageType,
    pub source_id: Option<EntityId>,
    pub target_id: Option<EntityId>,
    pub lifetime: f32,
    pub max_lifetime: f32,
    pub active: bool,
    pub has_exploded: bool,
    pub explosion_radius: f32,
    pub penetration: u32,
    pub ricochet_count: u32,
    pub max_ricochets: u32,
    pub gravity_scale: f32,
    pub physics_enabled: bool,
}

static mut PROJECTILE_ID_COUNTER: u64 = 0;

impl Projectile {
    pub fn new(
        origin: Vec3,
        direction: Vec3,
        damage: f32,
        speed: f32,
        max_range: f32,
        projectile_type: ProjectileType,
    ) -> Self {
        let id = unsafe {
            PROJECTILE_ID_COUNTER += 1;
            PROJECTILE_ID_COUNTER
        };
        
        let velocity = direction.normalize() * speed;
        
        let (lifetime, explosion_radius, gravity_scale, physics_enabled) = match projectile_type {
            ProjectileType::Bullet => (10.0, 0.0, 0.0, false),
            ProjectileType::Rocket => (15.0, 5.0, 0.2, true),
            ProjectileType::Grenade => (8.0, 4.0, 1.0, true),
            ProjectileType::Energy => (5.0, 0.0, 0.0, false),
            ProjectileType::Arrow => (12.0, 0.0, 0.8, true),
            ProjectileType::Sword => (0.5, 0.0, 0.0, false),
        };
        
        Self {
            id,
            projectile_type,
            position: origin,
            velocity,
            damage,
            max_range,
            traveled_distance: 0.0,
            damage_type: projectile_type.get_damage_type(),
            source_id: None,
            target_id: None,
            lifetime: 0.0,
            max_lifetime: lifetime,
            active: true,
            has_exploded: false,
            explosion_radius,
            penetration: projectile_type.get_penetration(),
            ricochet_count: 0,
            max_ricochets: projectile_type.get_max_ricochets(),
            gravity_scale,
            physics_enabled,
        }
    }
    
    pub fn update(&mut self, delta_time: f32) {
        if !self.active {
            return;
        }
        
        self.lifetime += delta_time;
        
        // Check lifetime expiration
        if self.lifetime >= self.max_lifetime {
            self.deactivate();
            return;
        }
        
        // Apply physics
        if self.physics_enabled {
            // Apply gravity
            self.velocity.y -= 9.8 * self.gravity_scale * delta_time;
        }
        
        // Update position
        let movement = self.velocity * delta_time;
        self.position += movement;
        self.traveled_distance += movement.length();
        
        // Check range limit
        if self.traveled_distance >= self.max_range {
            if self.should_explode_on_timeout() {
                self.explode();
            } else {
                self.deactivate();
            }
        }
    }
    
    pub fn check_collision(&mut self) -> bool {
        // This would integrate with the physics system
        // For now, simplified collision detection
        
        // Ground collision
        if self.position.y <= 0.0 {
            self.handle_ground_collision();
            return true;
        }
        
        false
    }
    
    fn handle_ground_collision(&mut self) {
        match self.projectile_type {
            ProjectileType::Rocket | ProjectileType::Grenade => {
                self.explode();
            },
            ProjectileType::Arrow => {
                // Stick in the ground
                self.velocity = Vec3::ZERO;
                self.physics_enabled = false;
            },
            ProjectileType::Bullet => {
                if self.can_ricochet() {
                    self.ricochet(Vec3::Y);
                } else {
                    self.deactivate();
                }
            },
            _ => {
                self.deactivate();
            }
        }
    }
    
    fn can_ricochet(&self) -> bool {
        self.ricochet_count < self.max_ricochets && self.velocity.length() > 100.0
    }
    
    fn ricochet(&mut self, surface_normal: Vec3) {
        self.ricochet_count += 1;
        
        // Calculate reflection vector
        let reflection = self.velocity - 2.0 * self.velocity.dot(surface_normal) * surface_normal;
        self.velocity = reflection * 0.7; // Lose some energy on bounce
        
        // Reduce damage on ricochet
        self.damage *= 0.8;
    }
    
    fn should_explode_on_timeout(&self) -> bool {
        matches!(self.projectile_type, ProjectileType::Rocket | ProjectileType::Grenade)
    }
    
    pub fn explode(&mut self) {
        if self.has_exploded {
            return;
        }
        
        self.has_exploded = true;
        self.active = false;
        
        // Create explosion effects
        // This would spawn particle effects and area damage
        log::info!("Projectile {} exploded at {:?} with radius {}", 
                  self.id, self.position, self.explosion_radius);
    }
    
    pub fn deactivate(&mut self) {
        self.active = false;
    }
    
    pub fn is_active(&self) -> bool {
        self.active
    }
    
    pub fn get_explosion_targets(&self, entity_positions: &HashMap<EntityId, Vec3>) -> Vec<(EntityId, f32)> {
        if !self.has_exploded || self.explosion_radius <= 0.0 {
            return Vec::new();
        }
        
        let mut targets = Vec::new();
        
        for (&entity_id, &position) in entity_positions {
            let distance = (position - self.position).length();
            if distance <= self.explosion_radius {
                // Calculate damage falloff
                let damage_ratio = 1.0 - (distance / self.explosion_radius);
                targets.push((entity_id, damage_ratio));
            }
        }
        
        targets
    }
    
    pub fn get_forward_direction(&self) -> Vec3 {
        if self.velocity.length() > 0.0 {
            self.velocity.normalize()
        } else {
            Vec3::NEG_Z
        }
    }
    
    pub fn set_source(&mut self, source_id: EntityId) {
        self.source_id = Some(source_id);
    }
    
    pub fn set_target(&mut self, target_id: EntityId) {
        self.target_id = Some(target_id);
    }
}

impl ProjectileType {
    pub fn get_damage_type(&self) -> DamageType {
        match self {
            ProjectileType::Bullet => DamageType::Physical,
            ProjectileType::Rocket => DamageType::Explosive,
            ProjectileType::Grenade => DamageType::Explosive,
            ProjectileType::Energy => DamageType::Energy,
            ProjectileType::Arrow => DamageType::Physical,
            ProjectileType::Sword => DamageType::Physical,
        }
    }
    
    pub fn get_penetration(&self) -> u32 {
        match self {
            ProjectileType::Bullet => 1,
            ProjectileType::Rocket => 0,
            ProjectileType::Grenade => 0,
            ProjectileType::Energy => 2,
            ProjectileType::Arrow => 1,
            ProjectileType::Sword => 0,
        }
    }
    
    pub fn get_max_ricochets(&self) -> u32 {
        match self {
            ProjectileType::Bullet => 2,
            ProjectileType::Energy => 1,
            _ => 0,
        }
    }
    
    pub fn is_hitscan(&self) -> bool {
        matches!(self, ProjectileType::Energy)
    }
}

/// Projectile manager for handling multiple projectiles
#[derive(Debug, Default)]
pub struct ProjectileManager {
    projectiles: Vec<Projectile>,
    max_projectiles: usize,
}

impl ProjectileManager {
    pub fn new(max_projectiles: usize) -> Self {
        Self {
            projectiles: Vec::with_capacity(max_projectiles),
            max_projectiles,
        }
    }
    
    pub fn spawn_projectile(&mut self, projectile: Projectile) -> bool {
        if self.projectiles.len() >= self.max_projectiles {
            // Remove oldest inactive projectile
            if let Some(index) = self.projectiles.iter().position(|p| !p.active) {
                self.projectiles.remove(index);
            } else {
                return false; // No space available
            }
        }
        
        self.projectiles.push(projectile);
        true
    }
    
    pub fn update(&mut self, delta_time: f32) {
        // Update all projectiles
        for projectile in &mut self.projectiles {
            projectile.update(delta_time);
        }
        
        // Remove inactive projectiles
        self.projectiles.retain(|p| p.active);
    }
    
    pub fn get_active_projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }
    
    pub fn get_projectiles_in_area(&self, center: Vec3, radius: f32) -> Vec<&Projectile> {
        self.projectiles
            .iter()
            .filter(|p| p.active && (p.position - center).length() <= radius)
            .collect()
    }
    
    pub fn clear_all(&mut self) {
        self.projectiles.clear();
    }
    
    pub fn count_active(&self) -> usize {
        self.projectiles.iter().filter(|p| p.active).count()
    }
}

/// Damage type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageType {
    Physical,
    Energy,
    Explosive,
    Elemental(ElementType),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementType {
    Fire,
    Ice,
    Lightning,
    Poison,
    Dark,
    Light,
}

impl DamageType {
    pub fn get_color(&self) -> [f32; 3] {
        match self {
            DamageType::Physical => [0.8, 0.8, 0.8], // Gray
            DamageType::Energy => [0.0, 0.8, 1.0],   // Cyan
            DamageType::Explosive => [1.0, 0.5, 0.0], // Orange
            DamageType::Elemental(ElementType::Fire) => [1.0, 0.2, 0.0], // Red
            DamageType::Elemental(ElementType::Ice) => [0.5, 0.8, 1.0],  // Light blue
            DamageType::Elemental(ElementType::Lightning) => [1.0, 1.0, 0.2], // Yellow
            DamageType::Elemental(ElementType::Poison) => [0.5, 1.0, 0.2], // Green
            DamageType::Elemental(ElementType::Dark) => [0.3, 0.0, 0.5],  // Dark purple
            DamageType::Elemental(ElementType::Light) => [1.0, 1.0, 0.8], // White
        }
    }
    
    pub fn display_name(&self) -> &'static str {
        match self {
            DamageType::Physical => "Physical",
            DamageType::Energy => "Energy",
            DamageType::Explosive => "Explosive",
            DamageType::Elemental(ElementType::Fire) => "Fire",
            DamageType::Elemental(ElementType::Ice) => "Ice",
            DamageType::Elemental(ElementType::Lightning) => "Lightning",
            DamageType::Elemental(ElementType::Poison) => "Poison",
            DamageType::Elemental(ElementType::Dark) => "Dark",
            DamageType::Elemental(ElementType::Light) => "Light",
        }
    }
}
