//! Character system with classes and abilities
//! Author: MiniMax Agent

use crate::core::*;
use crate::input::InputManager;
use crate::physics::PhysicsWorld;
use crate::combat::*;
use glam::{Vec3, Quat};
use wasm_bindgen::JsValue;
use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;
use crate::core::systems::ParticleSystem;

pub mod abilities;
pub mod classes;

pub use abilities::*;
pub use classes::*;

/// Character class types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterClass {
    Titan,
    Warlock,
    Hunter,
}

/// Player character structure
pub struct PlayerCharacter {
    pub class: CharacterClass,
    pub transform: Transform,
    pub health: f32,
    pub max_health: f32,
    pub movement: Movement,
    pub abilities: Vec<Box<dyn Ability>>,
    pub weapons: WeaponInventory,
    pub current_weapon: Option<WeaponType>,
    pub experience: u32,
    pub level: u32,
    pub stats: CharacterStats,
    pub ability_cooldowns: HashMap<String, f32>,
    pub last_ground_position: Vec3,
    pub is_alive: bool,
    pub particle_system: Rc<RefCell<ParticleSystem>>,
    pub entity_id: EntityId,
}

/// Character statistics
#[derive(Debug, Clone)]
pub struct CharacterStats {
    pub strength: f32,
    pub agility: f32,
    pub intellect: f32,
    pub vitality: f32,
    pub defense: f32,
    pub movement_speed: f32,
    pub jump_height: f32,
    pub ability_cooldown_reduction: f32,
}

impl Default for CharacterStats {
    fn default() -> Self {
        Self {
            strength: 10.0,
            agility: 10.0,
            intellect: 10.0,
            vitality: 10.0,
            defense: 10.0,
            movement_speed: 8.0,
            jump_height: 15.0,
            ability_cooldown_reduction: 1.0,
        }
    }
}

impl PlayerCharacter {
    pub fn new(class: CharacterClass, entity_id: EntityId) -> Self {
        let (abilities, stats, health) = match class {
            CharacterClass::Titan => {
                let abilities: Vec<Box<dyn Ability>> = vec![
                    Box::new(ShieldBash::new()),
                    Box::new(BarrierShield::new()),
                    Box::new(ThunderClap::new()),
                ];
                let mut stats = CharacterStats::default();
                stats.vitality = 15.0;
                stats.defense = 15.0;
                stats.strength = 15.0;
                stats.movement_speed = 6.0;
                (abilities, stats, 150.0)
            },
            CharacterClass::Warlock => {
                let abilities: Vec<Box<dyn Ability>> = vec![
                    Box::new(NovaBomb::new()),
                    Box::new(HealingRift::new()),
                    Box::new(Blink::new()),
                ];
                let mut stats = CharacterStats::default();
                stats.intellect = 15.0;
                stats.agility = 12.0;
                stats.ability_cooldown_reduction = 0.8;
                (abilities, stats, 100.0)
            },
            CharacterClass::Hunter => {
                let abilities: Vec<Box<dyn Ability>> = vec![
                    Box::new(TripleJump::new()),
                    Box::new(StealthCloak::new()),
                    Box::new(PrecisionStrike::new()),
                ];
                let mut stats = CharacterStats::default();
                stats.agility = 15.0;
                stats.movement_speed = 10.0;
                stats.jump_height = 18.0;
                (abilities, stats, 120.0)
            },
        };
        
        let mut movement = Movement::default();
        movement.max_speed = stats.movement_speed;
        movement.jump_force = stats.jump_height;
        
        // Set class-specific movement abilities
        match class {
            CharacterClass::Hunter => {
                movement.can_double_jump = true;
            },
            _ => {}
        }
        
        Self {
            class,
            transform: Transform::translation(Vec3::new(0.0, 5.0, 0.0)),
            health,
            max_health: health,
            movement,
            abilities,
            weapons: WeaponInventory::new(),
            current_weapon: Some(WeaponType::AutoRifle),
            experience: 0,
            level: 1,
            stats,
            ability_cooldowns: HashMap::new(),
            last_ground_position: Vec3::new(0.0, 0.0, 0.0),
            is_alive: true,
            particle_system: Rc::new(RefCell::new(ParticleSystem::default())),
            entity_id,
        }
    }
    
    pub fn update(&mut self, delta_time: f32, input: &InputManager, physics: &mut PhysicsWorld) -> Result<(), JsValue> {
        if !self.is_alive {
            return Ok(());
        }
        
        // Update ability cooldowns
        for (_, cooldown) in self.ability_cooldowns.iter_mut() {
            *cooldown = (*cooldown - delta_time * self.stats.ability_cooldown_reduction).max(0.0);
        }
        
        // Handle movement input
        self.handle_movement_input(input);
        
        // Handle ability input
        self.handle_ability_input(input)?;
        
        // Handle weapon input
        self.handle_weapon_input(input)?;
        
        // Update movement
        self.movement.update(delta_time);
        
        // Apply gravity
        if !self.movement.is_grounded {
            self.movement.apply_force(Vec3::new(0.0, -25.0, 0.0));
        }
        
        // Update position
        self.transform.position += self.movement.velocity * delta_time;
        
        // Ground check
        self.check_ground_collision(physics);
        
        // Update weapons
        self.weapons.update(delta_time);
        
        // Health regeneration (for some classes)
        if self.class == CharacterClass::Warlock {
            self.regenerate_health(delta_time);
        }
        
        // Update last ground position
        if self.movement.is_grounded {
            self.last_ground_position = self.transform.position;
        }
        
        Ok(())
    }
    
    fn handle_movement_input(&mut self, input: &InputManager) {
        let mut movement_input = Vec3::ZERO;
        
        // WASD movement
        if input.is_key_pressed(87) { // W
            movement_input.z -= 1.0;
        }
        if input.is_key_pressed(83) { // S
            movement_input.z += 1.0;
        }
        if input.is_key_pressed(65) { // A
            movement_input.x -= 1.0;
        }
        if input.is_key_pressed(68) { // D
            movement_input.x += 1.0;
        }
        
        // Normalize and apply movement force
        if movement_input.length() > 0.0 {
            movement_input = movement_input.normalize() * self.stats.movement_speed * 50.0;
            self.movement.apply_force(movement_input);
        }
        
        // Jump input
        if input.is_key_just_pressed(32) { // Space
            self.movement.jump();
        }
    }
    
    fn handle_ability_input(&mut self, input: &InputManager) -> Result<(), JsValue> {
        // Ability keys: Q, E, R
        if input.is_key_just_pressed(81) && self.abilities.len() > 0 { // Q
            self.use_ability(0)?;
        }
        if input.is_key_just_pressed(69) && self.abilities.len() > 1 { // E
            self.use_ability(1)?;
        }
        if input.is_key_just_pressed(82) && self.abilities.len() > 2 { // R
            self.use_ability(2)?;
        }
        
        Ok(())
    }
    
    fn handle_weapon_input(&mut self, input: &InputManager) -> Result<(), JsValue> {
        // Weapon switching (1, 2, 3)
        if input.is_key_just_pressed(49) { // 1
            self.current_weapon = Some(WeaponType::AutoRifle);
        }
        if input.is_key_just_pressed(50) { // 2
            self.current_weapon = Some(WeaponType::SniperRifle);
        }
        if input.is_key_just_pressed(51) { // 3
            self.current_weapon = Some(WeaponType::RocketLauncher);
        }
        
        // Shooting (left mouse button - handled differently)
        // Reloading
        if input.is_key_just_pressed(82) { // R
            if let Some(weapon_type) = self.current_weapon {
                self.weapons.reload_weapon(weapon_type);
            }
        }
        
        Ok(())
    }
    
    fn use_ability(&mut self, ability_index: usize) -> Result<(), JsValue> {
        if ability_index >= self.abilities.len() {
            return Ok(());
        }
        
        let ability_name = self.abilities[ability_index].name().to_string();
        
        // Check cooldown
        if let Some(&cooldown) = self.ability_cooldowns.get(&ability_name) {
            if cooldown > 0.0 {
                return Ok(()); // Still on cooldown
            }
        }
        
        // Use ability
        let context = AbilityContext {
            caster_position: self.transform.position,
            caster_rotation: self.transform.rotation,
            target_position: None, // Could be set based on mouse/input
            stats: &self.stats,
            particle_system: self.particle_system.clone(),
        };
        
        let result = self.abilities[ability_index].execute(&context)?;
        
        // Set cooldown
        self.ability_cooldowns.insert(ability_name, result.cooldown);
        
        // Apply effects to self
        for effect in result.effects {
            self.apply_ability_effect(effect);
        }
        
        Ok(())
    }
    
    fn apply_ability_effect(&mut self, effect: AbilityEffect) {
        match effect {
            AbilityEffect::Heal(amount) => {
                self.health = (self.health + amount).min(self.max_health);
            },
            AbilityEffect::Damage(_) => {
                // Damage effects would be applied to targets, not self
            },
            AbilityEffect::Teleport(position) => {
                self.transform.position = position;
            },
            AbilityEffect::Shield(amount) => {
                // Could implement shield system
            },
            AbilityEffect::SpeedBoost(multiplier, duration) => {
                // Could implement temporary stat boosts
            },
            AbilityEffect::SpawnParticleEffect(effect_name, position) => {
                // Placeholder for now, will implement actual particle spawning
                log::info!("Spawning particle effect: {} at {:?}", effect_name, position);
                // For now, let's just create a basic emitter
                let mut particle_system = self.particle_system.borrow_mut();
                particle_system.emitters.insert(
                    self.entity_id,
                    ParticleEmitter {
                        position,
                        emission_rate: 100.0,
                        particle_lifetime: 1.0,
                        particles: Vec::new(),
                        max_particles: 500,
                        active: true,
                    },
                );
            }
        }
    }
    
    fn check_ground_collision(&mut self, physics: &PhysicsWorld) {
        // Simplified ground check - would integrate with physics system
        if self.transform.position.y <= 0.0 {
            self.transform.position.y = 0.0;
            self.movement.land();
        }
    }
    
    fn regenerate_health(&mut self, delta_time: f32) {
        if self.health < self.max_health {
            let regen_rate = 5.0; // HP per second
            self.health = (self.health + regen_rate * delta_time).min(self.max_health);
        }
    }
    
    pub fn take_damage(&mut self, damage: f32) {
        let actual_damage = damage * (1.0 - self.stats.defense * 0.01);
        self.health = (self.health - actual_damage).max(0.0);
        
        if self.health <= 0.0 {
            self.is_alive = false;
        }
    }
    
    pub fn add_experience(&mut self, exp: u32) {
        self.experience += exp;
        
        // Simple leveling system
        let required_exp = self.level * 100;
        if self.experience >= required_exp {
            self.level_up();
        }
    }
    
    fn level_up(&mut self) {
        self.level += 1;
        self.experience = 0;
        
        // Increase stats
        self.stats.strength += 1.0;
        self.stats.agility += 1.0;
        self.stats.intellect += 1.0;
        self.stats.vitality += 1.0;
        
        // Increase health
        let health_increase = 10.0;
        self.max_health += health_increase;
        self.health += health_increase;
        
        log::info!("Player leveled up to level {}!", self.level);
    }
    
    pub fn get_ability_cooldown(&self, ability_name: &str) -> f32 {
        self.ability_cooldowns.get(ability_name).copied().unwrap_or(0.0)
    }
    
    pub fn is_ability_ready(&self, ability_index: usize) -> bool {
        if ability_index >= self.abilities.len() {
            return false;
        }
        
        let ability_name = self.abilities[ability_index].name();
        self.get_ability_cooldown(ability_name) <= 0.0
    }
}
