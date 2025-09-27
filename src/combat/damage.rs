//! Damage calculation system
//! Author: MiniMax Agent

use crate::core::DamageType;
use crate::characters::CharacterStats;
use crate::combat::*;
use glam::Vec3;
use std::collections::HashMap;
use crate::core::systems::ElementType;

/// Damage event structure
#[derive(Debug, Clone)]
pub struct DamageEvent {
    pub damage: f32,
    pub damage_type: DamageType,
    pub position: Vec3,
    pub source_id: Option<EntityId>,
    pub target_id: Option<EntityId>,
    pub is_critical: bool,
    pub penetration: u32,
    pub knockback_force: Vec3,
    pub status_effects: Vec<StatusEffect>,
}

/// Status effects that can be applied with damage
#[derive(Debug, Clone)]
pub enum StatusEffect {
    Burn { duration: f32, damage_per_second: f32 },
    Freeze { duration: f32, speed_reduction: f32 },
    Shock { duration: f32, chain_count: u32 },
    Poison { duration: f32, damage_per_second: f32 },
    Slow { duration: f32, speed_multiplier: f32 },
    Stun { duration: f32 },
    Blind { duration: f32 },
    Weakness { duration: f32, damage_reduction: f32 },
}

/// Damage calculation context
#[derive(Debug)]
pub struct DamageContext {
    pub base_damage: f32,
    pub damage_type: DamageType,
    pub source_position: Vec3,
    pub target_position: Vec3,
    pub distance: f32,
    pub is_headshot: bool,
    pub is_backstab: bool,
    pub weapon_stats: Option<WeaponStats>,
    pub attacker_stats: Option<CharacterStats>,
    pub target_resistances: HashMap<DamageType, f32>,
    pub environmental_modifiers: Vec<EnvironmentalModifier>,
}

#[derive(Debug, Clone)]
pub enum EnvironmentalModifier {
    HighGround(f32),      // Damage multiplier
    LowGround(f32),       // Damage reduction
    Weather(WeatherType), // Weather effects
    Terrain(TerrainType), // Terrain effects
}

#[derive(Debug, Clone, Copy)]
pub enum WeatherType {
    Rain,    // Reduces fire damage, increases lightning damage
    Storm,   // Increases lightning damage
    Fog,     // Reduces accuracy
    Heat,    // Increases fire damage
    Cold,    // Reduces movement speed
}

#[derive(Debug, Clone, Copy)]
pub enum TerrainType {
    Water,   // Conducts electricity
    Metal,   // Conducts electricity, reflects energy
    Wood,    // Vulnerable to fire
    Stone,   // Resistant to physical
    Organic, // Vulnerable to poison
}

/// Damage calculator for complex damage calculations
#[derive(Debug, Default)]
pub struct DamageCalculator {
    pub critical_hit_multiplier: f32,
    pub headshot_multiplier: f32,
    pub backstab_multiplier: f32,
    pub distance_falloff_enabled: bool,
}

impl DamageCalculator {
    pub fn new() -> Self {
        Self {
            critical_hit_multiplier: 2.0,
            headshot_multiplier: 2.5,
            backstab_multiplier: 3.0,
            distance_falloff_enabled: true,
        }
    }
    
    pub fn calculate_damage(&self, context: &DamageContext) -> DamageResult {
        let mut final_damage = context.base_damage;
        let mut status_effects = Vec::new();
        let mut is_critical = false;
        
        // Apply distance falloff
        if self.distance_falloff_enabled {
            if let Some(weapon_stats) = &context.weapon_stats {
                final_damage *= self.calculate_distance_modifier(context.distance, weapon_stats);
            }
        }
        
        // Apply critical hit modifiers
        if context.is_headshot {
            final_damage *= self.headshot_multiplier;
            is_critical = true;
        } else if context.is_backstab {
            final_damage *= self.backstab_multiplier;
            is_critical = true;
        } else if self.should_critical_hit(context) {
            final_damage *= self.critical_hit_multiplier;
            is_critical = true;
        }
        
        // Apply damage type resistances
        if let Some(resistance) = context.target_resistances.get(&context.damage_type) {
            final_damage *= 1.0 - resistance.clamp(0.0, 0.9); // Max 90% resistance
        }
        
        // Apply environmental modifiers
        for modifier in &context.environmental_modifiers {
            let (damage_mod, effects) = self.apply_environmental_modifier(modifier, &context.damage_type);
            final_damage *= damage_mod;
            status_effects.extend(effects);
        }
        
        // Apply damage type specific effects
        status_effects.extend(self.get_damage_type_effects(&context.damage_type, final_damage));
        
        // Calculate knockback
        let knockback_force = self.calculate_knockback(context, final_damage);
        
        DamageResult {
            final_damage: final_damage.max(0.0),
            is_critical,
            status_effects,
            knockback_force,
            damage_type: context.damage_type.clone(),
        }
    }
    
    fn calculate_distance_modifier(&self, distance: f32, weapon_stats: &WeaponStats) -> f32 {
        if distance <= weapon_stats.damage_falloff_start {
            1.0
        } else if distance >= weapon_stats.damage_falloff_end {
            0.3 // Minimum 30% damage at max range
        } else {
            let falloff_progress = (distance - weapon_stats.damage_falloff_start) / 
                                 (weapon_stats.damage_falloff_end - weapon_stats.damage_falloff_start);
            crate::core::math::lerp(1.0, 0.3, falloff_progress)
        }
    }
    
    fn should_critical_hit(&self, context: &DamageContext) -> bool {
        // Random critical hit chance based on weapon and character stats
        let base_crit_chance = 0.05; // 5% base
        let mut crit_chance = base_crit_chance;
        
        if let Some(attacker_stats) = &context.attacker_stats {
            crit_chance += attacker_stats.agility * 0.01; // Agility increases crit chance
        }
        
        if let Some(weapon_stats) = &context.weapon_stats {
            crit_chance += weapon_stats.accuracy * 0.05; // Accurate weapons crit more
        }
        
        crate::core::math::random::random_f32() < crit_chance
    }
    
    fn apply_environmental_modifier(&self, modifier: &EnvironmentalModifier, damage_type: &DamageType) -> (f32, Vec<StatusEffect>) {
        match modifier {
            EnvironmentalModifier::HighGround(multiplier) => (*multiplier, Vec::new()),
            EnvironmentalModifier::LowGround(reduction) => (1.0 - reduction, Vec::new()),
            EnvironmentalModifier::Weather(weather) => self.apply_weather_effects(weather, damage_type),
            EnvironmentalModifier::Terrain(terrain) => self.apply_terrain_effects(terrain, damage_type),
        }
    }
    
    fn apply_weather_effects(&self, weather: &WeatherType, damage_type: &DamageType) -> (f32, Vec<StatusEffect>) {
        match (weather, damage_type) {
            (WeatherType::Rain, DamageType::Elemental(ElementType::Fire)) => (0.5, Vec::new()),
            (WeatherType::Rain, DamageType::Elemental(ElementType::Lightning)) => (1.5, Vec::new()),
            (WeatherType::Storm, DamageType::Elemental(ElementType::Lightning)) => {
                (2.0, vec![StatusEffect::Shock { duration: 3.0, chain_count: 2 }])
            },
            (WeatherType::Heat, DamageType::Elemental(ElementType::Fire)) => {
                (1.3, vec![StatusEffect::Burn { duration: 4.0, damage_per_second: 5.0 }])
            },
            (WeatherType::Cold, _) => {
                (1.0, vec![StatusEffect::Slow { duration: 2.0, speed_multiplier: 0.7 }])
            },
            _ => (1.0, Vec::new()),
        }
    }
    
    fn apply_terrain_effects(&self, terrain: &TerrainType, damage_type: &DamageType) -> (f32, Vec<StatusEffect>) {
        match (terrain, damage_type) {
            (TerrainType::Water, DamageType::Elemental(ElementType::Lightning)) => {
                (1.8, vec![StatusEffect::Shock { duration: 5.0, chain_count: 3 }])
            },
            (TerrainType::Metal, DamageType::Energy) => (0.7, Vec::new()), // Reflects energy
            (TerrainType::Wood, DamageType::Elemental(ElementType::Fire)) => {
                (1.5, vec![StatusEffect::Burn { duration: 8.0, damage_per_second: 3.0 }])
            },
            (TerrainType::Stone, DamageType::Physical) => (0.8, Vec::new()),
            (TerrainType::Organic, DamageType::Elemental(ElementType::Poison)) => {
                (1.4, vec![StatusEffect::Poison { duration: 10.0, damage_per_second: 2.0 }])
            },
            _ => (1.0, Vec::new()),
        }
    }
    
    fn get_damage_type_effects(&self, damage_type: &DamageType, damage: f32) -> Vec<StatusEffect> {
        match damage_type {
            DamageType::Elemental(ElementType::Fire) => {
                if damage > 50.0 {
                    vec![StatusEffect::Burn { duration: 3.0, damage_per_second: damage * 0.1 }]
                } else {
                    Vec::new()
                }
            },
            DamageType::Elemental(ElementType::Ice) => {
                vec![StatusEffect::Freeze { duration: 2.0, speed_reduction: 0.5 }]
            },
            DamageType::Elemental(ElementType::Lightning) => {
                vec![StatusEffect::Shock { duration: 1.5, chain_count: 1 }]
            },
            DamageType::Elemental(ElementType::Poison) => {
                vec![StatusEffect::Poison { duration: 6.0, damage_per_second: damage * 0.15 }]
            },
            DamageType::Explosive => {
                if damage > 100.0 {
                    vec![StatusEffect::Stun { duration: 1.0 }]
                } else {
                    Vec::new()
                }
            },
            _ => Vec::new(),
        }
    }
    
    fn calculate_knockback(&self, context: &DamageContext, damage: f32) -> Vec3 {
        let direction = (context.target_position - context.source_position).normalize();
        let knockback_strength = match context.damage_type {
            DamageType::Explosive => damage * 0.5,
            DamageType::Physical => damage * 0.2,
            _ => damage * 0.1,
        };
        
        direction * knockback_strength
    }
}

/// Result of damage calculation
#[derive(Debug)]
pub struct DamageResult {
    pub final_damage: f32,
    pub is_critical: bool,
    pub status_effects: Vec<StatusEffect>,
    pub knockback_force: Vec3,
    pub damage_type: DamageType,
}

/// Status effect manager for handling ongoing effects
#[derive(Debug, Default)]
pub struct StatusEffectManager {
    pub active_effects: HashMap<EntityId, Vec<ActiveStatusEffect>>,
}

#[derive(Debug, Clone)]
pub struct ActiveStatusEffect {
    pub effect: StatusEffect,
    pub remaining_time: f32,
    pub tick_timer: f32,
    pub source_id: Option<EntityId>,
}

impl StatusEffectManager {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn apply_effect(&mut self, target_id: EntityId, effect: StatusEffect, source_id: Option<EntityId>) {
        let active_effect = ActiveStatusEffect {
            effect: effect.clone(),
            remaining_time: effect.get_duration(),
            tick_timer: 0.0,
            source_id,
        };
        
        self.active_effects.entry(target_id).or_insert_with(Vec::new).push(active_effect);
    }
    
    pub fn update(&mut self, delta_time: f32) -> Vec<(EntityId, f32)> { // Returns (target_id, damage)
        let mut damage_events = Vec::new();
        
        for (target_id, effects) in self.active_effects.iter_mut() {
            effects.retain_mut(|effect| {
                effect.remaining_time -= delta_time;
                effect.tick_timer += delta_time;
                
                // Process tick-based effects
                match &effect.effect {
                    StatusEffect::Burn { damage_per_second, .. } | 
                    StatusEffect::Poison { damage_per_second, .. } => {
                        if effect.tick_timer >= 1.0 {
                            damage_events.push((*target_id, *damage_per_second));
                            effect.tick_timer = 0.0;
                        }
                    },
                    _ => {}
                }
                
                effect.remaining_time > 0.0
            });
        }
        
        // Remove entities with no active effects
        self.active_effects.retain(|_, effects| !effects.is_empty());
        
        damage_events
    }
    
    pub fn get_effects(&self, target_id: EntityId) -> Option<&Vec<ActiveStatusEffect>> {
        self.active_effects.get(&target_id)
    }
    
    pub fn clear_effects(&mut self, target_id: EntityId) {
        self.active_effects.remove(&target_id);
    }
}

impl StatusEffect {
    pub fn get_duration(&self) -> f32 {
        match self {
            StatusEffect::Burn { duration, .. } |
            StatusEffect::Freeze { duration, .. } |
            StatusEffect::Shock { duration, .. } |
            StatusEffect::Poison { duration, .. } |
            StatusEffect::Slow { duration, .. } |
            StatusEffect::Stun { duration } |
            StatusEffect::Blind { duration } |
            StatusEffect::Weakness { duration, .. } => *duration,
        }
    }
    
    pub fn display_name(&self) -> &'static str {
        match self {
            StatusEffect::Burn { .. } => "Burning",
            StatusEffect::Freeze { .. } => "Frozen",
            StatusEffect::Shock { .. } => "Shocked",
            StatusEffect::Poison { .. } => "Poisoned",
            StatusEffect::Slow { .. } => "Slowed",
            StatusEffect::Stun { .. } => "Stunned",
            StatusEffect::Blind { .. } => "Blinded",
            StatusEffect::Weakness { .. } => "Weakened",
        }
    }
}
