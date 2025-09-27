//! Character abilities system
//! Author: MiniMax Agent

use crate::core::*;
use glam::{Vec3, Quat};
use wasm_bindgen::JsValue;
use std::rc::Rc;
use std::cell::RefCell;
use crate::core::systems::{ParticleSystem, ParticleEmitter};
use crate::characters::CharacterStats;

/// Ability trait for all character abilities
pub trait Ability {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn cooldown(&self) -> f32;
    fn execute(&self, context: &AbilityContext) -> Result<AbilityResult, JsValue>;
}

/// Context provided when executing an ability
pub struct AbilityContext<'a> {
    pub caster_position: Vec3,
    pub caster_rotation: Quat,
    pub target_position: Option<Vec3>,
    pub stats: &'a CharacterStats,
    pub particle_system: Rc<RefCell<ParticleSystem>>,
}

/// Result of ability execution
pub struct AbilityResult {
    pub effects: Vec<AbilityEffect>,
    pub cooldown: f32,
    pub energy_cost: f32,
}

/// Effects that abilities can produce
#[derive(Debug, Clone)]
pub enum AbilityEffect {
    Damage(f32),
    Heal(f32),
    Teleport(Vec3),
    Shield(f32),
    SpeedBoost(f32, f32), // multiplier, duration
    SpawnParticleEffect(String, Vec3),
}

// ============ TITAN ABILITIES ============

/// Shield Bash - Knock back enemies in melee range
#[derive(Debug)]
pub struct ShieldBash {
    damage: f32,
    knockback_force: f32,
    range: f32,
}

impl ShieldBash {
    pub fn new() -> Self {
        Self {
            damage: 75.0,
            knockback_force: 20.0,
            range: 3.0,
        }
    }
}

impl Ability for ShieldBash {
    fn name(&self) -> &str {
        "Shield Bash"
    }
    
    fn description(&self) -> &str {
        "Powerful melee attack that knocks back nearby enemies"
    }
    
    fn cooldown(&self) -> f32 {
        8.0
    }
    
    fn execute(&self, context: &AbilityContext) -> Result<AbilityResult, JsValue> {
        let damage = self.damage * (1.0 + context.stats.strength * 0.1);
        
        Ok(AbilityResult {
            effects: vec![
                AbilityEffect::Damage(damage),
                AbilityEffect::SpawnParticleEffect("shield_bash_particles".to_string(), context.caster_position),
            ],
            cooldown: self.cooldown(),
            energy_cost: 20.0,
        })
    }
}

/// Barrier Shield - Temporary damage absorption
#[derive(Debug)]
pub struct BarrierShield {
    shield_amount: f32,
    duration: f32,
}

impl BarrierShield {
    pub fn new() -> Self {
        Self {
            shield_amount: 100.0,
            duration: 10.0,
        }
    }
}

impl Ability for BarrierShield {
    fn name(&self) -> &str {
        "Barrier Shield"
    }
    
    fn description(&self) -> &str {
        "Creates a protective barrier that absorbs incoming damage"
    }
    
    fn cooldown(&self) -> f32 {
        15.0
    }
    
    fn execute(&self, context: &AbilityContext) -> Result<AbilityResult, JsValue> {
        let shield = self.shield_amount * (1.0 + context.stats.defense * 0.05);
        
        Ok(AbilityResult {
            effects: vec![
                AbilityEffect::Shield(shield),
                AbilityEffect::SpawnParticleEffect("barrier_shield_particles".to_string(), context.caster_position),
            ],
            cooldown: self.cooldown(),
            energy_cost: 30.0,
        })
    }
}

/// Thunder Clap - Area damage shockwave
#[derive(Debug)]
pub struct ThunderClap {
    damage: f32,
    radius: f32,
}

impl ThunderClap {
    pub fn new() -> Self {
        Self {
            damage: 120.0,
            radius: 8.0,
        }
    }
}

impl Ability for ThunderClap {
    fn name(&self) -> &str {
        "Thunder Clap"
    }
    
    fn description(&self) -> &str {
        "Devastating area attack that damages all nearby enemies"
    }
    
    fn cooldown(&self) -> f32 {
        20.0
    }
    
    fn execute(&self, context: &AbilityContext) -> Result<AbilityResult, JsValue> {
        let damage = self.damage * (1.0 + context.stats.strength * 0.15);
        
        Ok(AbilityResult {
            effects: vec![
                AbilityEffect::Damage(damage),
                AbilityEffect::SpawnParticleEffect("thunder_clap_particles".to_string(), context.caster_position),
            ],
            cooldown: self.cooldown(),
            energy_cost: 40.0,
        })
    }
}

// ============ WARLOCK ABILITIES ============

/// Nova Bomb - Explosive energy projectile
#[derive(Debug)]
pub struct NovaBomb {
    damage: f32,
    explosion_radius: f32,
    projectile_speed: f32,
}

impl NovaBomb {
    pub fn new() -> Self {
        Self {
            damage: 200.0,
            explosion_radius: 6.0,
            projectile_speed: 25.0,
        }
    }
}

impl Ability for NovaBomb {
    fn name(&self) -> &str {
        "Nova Bomb"
    }
    
    fn description(&self) -> &str {
        "Launches a devastating energy projectile that explodes on impact"
    }
    
    fn cooldown(&self) -> f32 {
        25.0
    }
    
    fn execute(&self, context: &AbilityContext) -> Result<AbilityResult, JsValue> {
        let damage = self.damage * (1.0 + context.stats.intellect * 0.2);
        
        Ok(AbilityResult {
            effects: vec![
                AbilityEffect::Damage(damage),
                AbilityEffect::SpawnParticleEffect("nova_bomb_particles".to_string(), context.caster_position),
            ],
            cooldown: self.cooldown(),
            energy_cost: 50.0,
        })
    }
}

/// Healing Rift - Restores health over time
#[derive(Debug)]
pub struct HealingRift {
    heal_amount: f32,
    duration: f32,
    radius: f32,
}

impl HealingRift {
    pub fn new() -> Self {
        Self {
            heal_amount: 80.0,
            duration: 12.0,
            radius: 4.0,
        }
    }
}

impl Ability for HealingRift {
    fn name(&self) -> &str {
        "Healing Rift"
    }
    
    fn description(&self) -> &str {
        "Creates a healing field that restores health over time"
    }
    
    fn cooldown(&self) -> f32 {
        18.0
    }
    
    fn execute(&self, context: &AbilityContext) -> Result<AbilityResult, JsValue> {
        let heal = self.heal_amount * (1.0 + context.stats.intellect * 0.1);
        
        Ok(AbilityResult {
            effects: vec![
                AbilityEffect::Heal(heal),
                AbilityEffect::SpawnParticleEffect("healing_rift_particles".to_string(), context.caster_position),
            ],
            cooldown: self.cooldown(),
            energy_cost: 35.0,
        })
    }
}

/// Blink - Short-range teleportation
#[derive(Debug)]
pub struct Blink {
    range: f32,
}

impl Blink {
    pub fn new() -> Self {
        Self {
            range: 10.0,
        }
    }
}

impl Ability for Blink {
    fn name(&self) -> &str {
        "Blink"
    }
    
    fn description(&self) -> &str {
        "Instantly teleport forward a short distance"
    }
    
    fn cooldown(&self) -> f32 {
        6.0
    }
    
    fn execute(&self, context: &AbilityContext) -> Result<AbilityResult, JsValue> {
        let forward = context.caster_rotation * Vec3::NEG_Z;
        let target_pos = context.caster_position + forward * self.range;
        
        Ok(AbilityResult {
            effects: vec![
                AbilityEffect::Teleport(target_pos),
                AbilityEffect::SpawnParticleEffect("blink_start_particles".to_string(), context.caster_position),
                AbilityEffect::SpawnParticleEffect("blink_end_particles".to_string(), target_pos),
            ],
            cooldown: self.cooldown(),
            energy_cost: 25.0,
        })
    }
}

// ============ HUNTER ABILITIES ============

/// Triple Jump - Enhanced aerial mobility
#[derive(Debug)]
pub struct TripleJump {
    jump_force: f32,
    max_jumps: u32,
}

impl TripleJump {
    pub fn new() -> Self {
        Self {
            jump_force: 18.0,
            max_jumps: 3,
        }
    }
}

impl Ability for TripleJump {
    fn name(&self) -> &str {
        "Triple Jump"
    }
    
    fn description(&self) -> &str {
        "Allows up to three consecutive jumps for enhanced mobility"
    }
    
    fn cooldown(&self) -> f32 {
        0.0 // Passive ability
    }
    
    fn execute(&self, context: &AbilityContext) -> Result<AbilityResult, JsValue> {
        // This is more of a passive ability that modifies movement
        Ok(AbilityResult {
            effects: vec![],
            cooldown: 0.0,
            energy_cost: 0.0,
        })
    }
}

/// Stealth Cloak - Temporary invisibility
#[derive(Debug)]
pub struct StealthCloak {
    duration: f32,
    speed_boost: f32,
}

impl StealthCloak {
    pub fn new() -> Self {
        Self {
            duration: 8.0,
            speed_boost: 1.5,
        }
    }
}

impl Ability for StealthCloak {
    fn name(&self) -> &str {
        "Stealth Cloak"
    }
    
    fn description(&self) -> &str {
        "Become invisible and gain increased movement speed"
    }
    
    fn cooldown(&self) -> f32 {
        15.0
    }
    
    fn execute(&self, context: &AbilityContext) -> Result<AbilityResult, JsValue> {
        Ok(AbilityResult {
            effects: vec![
                AbilityEffect::SpeedBoost(self.speed_boost, self.duration),
                AbilityEffect::SpawnParticleEffect("stealth_cloak_particles".to_string(), context.caster_position),
            ],
            cooldown: self.cooldown(),
            energy_cost: 30.0,
        })
    }
}

/// Precision Strike - Enhanced damage critical hits
#[derive(Debug)]
pub struct PrecisionStrike {
    damage_multiplier: f32,
    duration: f32,
}

impl PrecisionStrike {
    pub fn new() -> Self {
        Self {
            damage_multiplier: 2.5,
            duration: 10.0,
        }
    }
}

impl Ability for PrecisionStrike {
    fn name(&self) -> &str {
        "Precision Strike"
    }
    
    fn description(&self) -> &str {
        "Next few shots deal significantly increased critical damage"
    }
    
    fn cooldown(&self) -> f32 {
        12.0
    }
    
    fn execute(&self, context: &AbilityContext) -> Result<AbilityResult, JsValue> {
        // This would apply a temporary buff that increases critical hit damage
        Ok(AbilityResult {
            effects: vec![
                AbilityEffect::SpawnParticleEffect("precision_strike_particles".to_string(), context.caster_position),
            ],
            cooldown: self.cooldown(),
            energy_cost: 25.0,
        })
    }
}
