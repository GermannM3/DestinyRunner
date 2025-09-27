//! Combat system with weapons and projectiles
//! Author: MiniMax Agent

use crate::core::EntityId;
use glam::{Vec3, Quat};
use wasm_bindgen::JsValue;
use std::collections::HashMap;

pub mod weapons;
pub mod projectiles;
pub mod damage;

pub use weapons::*;
pub use projectiles::*;
pub use damage::*;

/// Weapon types available in the game
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeaponType {
    // Primary Weapons
    AutoRifle,
    PulseRifle,
    ScoutRifle,
    HandCannon,
    
    // Special Weapons
    SniperRifle,
    Shotgun,
    FusionRifle,
    
    // Heavy Weapons
    RocketLauncher,
    GrenadeLauncher,
    MachineGun,
    Sword,
    Bow,
}

/// Weapon inventory management
#[derive(Debug)]
pub struct WeaponInventory {
    pub primary: Option<Weapon>,
    pub secondary: Option<Weapon>,
    pub heavy: Option<Weapon>,
    pub equipped_slot: WeaponSlot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponSlot {
    Primary,
    Secondary,
    Heavy,
}

impl WeaponInventory {
    pub fn new() -> Self {
        Self {
            primary: Some(Weapon::new(WeaponType::AutoRifle)),
            secondary: Some(Weapon::new(WeaponType::Shotgun)),
            heavy: Some(Weapon::new(WeaponType::RocketLauncher)),
            equipped_slot: WeaponSlot::Primary,
        }
    }
    
    pub fn get_equipped_weapon(&self) -> Option<&Weapon> {
        match self.equipped_slot {
            WeaponSlot::Primary => self.primary.as_ref(),
            WeaponSlot::Secondary => self.secondary.as_ref(),
            WeaponSlot::Heavy => self.heavy.as_ref(),
        }
    }
    
    pub fn get_equipped_weapon_mut(&mut self) -> Option<&mut Weapon> {
        match self.equipped_slot {
            WeaponSlot::Primary => self.primary.as_mut(),
            WeaponSlot::Secondary => self.secondary.as_mut(),
            WeaponSlot::Heavy => self.heavy.as_mut(),
        }
    }
    
    pub fn switch_weapon(&mut self, slot: WeaponSlot) {
        self.equipped_slot = slot;
    }
    
    pub fn equip_weapon(&mut self, weapon: Weapon) {
        let slot = weapon.get_slot();
        match slot {
            WeaponSlot::Primary => self.primary = Some(weapon),
            WeaponSlot::Secondary => self.secondary = Some(weapon),
            WeaponSlot::Heavy => self.heavy = Some(weapon),
        }
    }
    
    pub fn reload_weapon(&mut self, weapon_type: WeaponType) {
        match weapon_type.get_slot() {
            WeaponSlot::Primary => {
                if let Some(ref mut weapon) = self.primary {
                    weapon.reload();
                }
            },
            WeaponSlot::Secondary => {
                if let Some(ref mut weapon) = self.secondary {
                    weapon.reload();
                }
            },
            WeaponSlot::Heavy => {
                if let Some(ref mut weapon) = self.heavy {
                    weapon.reload();
                }
            }
        }
    }
    
    pub fn update(&mut self, delta_time: f32) {
        if let Some(ref mut weapon) = self.primary {
            weapon.update(delta_time);
        }
        if let Some(ref mut weapon) = self.secondary {
            weapon.update(delta_time);
        }
        if let Some(ref mut weapon) = self.heavy {
            weapon.update(delta_time);
        }
    }
}

/// Combat context for damage calculations
#[derive(Debug)]
pub struct CombatContext {
    pub attacker_position: Vec3,
    pub target_position: Vec3,
    pub weapon_stats: WeaponStats,
    pub is_critical_hit: bool,
    pub range_modifier: f32,
    pub elemental_modifier: f32,
}

/// Combat system for managing all combat-related operations
#[derive(Debug)]
pub struct CombatSystem {
    pub active_projectiles: Vec<Projectile>,
    pub damage_events: Vec<DamageEvent>,
    pub combat_stats: CombatStats,
}

#[derive(Debug, Default)]
pub struct CombatStats {
    pub total_damage_dealt: f32,
    pub total_damage_taken: f32,
    pub shots_fired: u32,
    pub shots_hit: u32,
    pub critical_hits: u32,
    pub enemies_defeated: u32,
}

impl CombatSystem {
    pub fn new() -> Self {
        Self {
            active_projectiles: Vec::new(),
            damage_events: Vec::new(),
            combat_stats: CombatStats::default(),
        }
    }
    
    pub fn fire_weapon(
        &mut self,
        weapon: &mut Weapon,
        origin: Vec3,
        direction: Vec3,
        spread: f32
    ) -> Result<Vec<Projectile>, JsValue> {
        if !weapon.can_fire() {
            return Ok(Vec::new());
        }
        
        let projectiles = weapon.fire(origin, direction, spread)?;
        self.active_projectiles.extend(projectiles.clone());
        
        self.combat_stats.shots_fired += projectiles.len() as u32;
        
        Ok(projectiles)
    }
    
    pub fn update(&mut self, delta_time: f32) {
        // Update projectiles
        self.active_projectiles.retain_mut(|projectile| {
            projectile.update(delta_time);
            projectile.is_active()
        });
        
        // Process collision detection for projectiles
        self.check_projectile_collisions();
        
        // Clear processed damage events
        self.damage_events.clear();
    }
    
    fn check_projectile_collisions(&mut self) {
        // This would integrate with the physics system to check collisions
        // For now, simplified collision detection
        for projectile in &mut self.active_projectiles {
            if projectile.check_collision() {
                // Create damage event
                let damage_event = DamageEvent {
                    damage: projectile.damage,
                    damage_type: match projectile.damage_type {
                        crate::combat::projectiles::DamageType::Physical => crate::core::systems::DamageType::Physical,
                        crate::combat::projectiles::DamageType::Energy => crate::core::systems::DamageType::Energy,
                        crate::combat::projectiles::DamageType::Explosive => crate::core::systems::DamageType::Explosive,
                        crate::combat::projectiles::DamageType::Elemental(element) => crate::core::systems::DamageType::Elemental(match element {
                            crate::combat::projectiles::ElementType::Fire => crate::core::systems::ElementType::Fire,
                            crate::combat::projectiles::ElementType::Ice => crate::core::systems::ElementType::Ice,
                            crate::combat::projectiles::ElementType::Lightning => crate::core::systems::ElementType::Lightning,
                            crate::combat::projectiles::ElementType::Poison => crate::core::systems::ElementType::Poison,
                            crate::combat::projectiles::ElementType::Dark => crate::core::systems::ElementType::Fire, // Fallback
                            crate::combat::projectiles::ElementType::Light => crate::core::systems::ElementType::Fire, // Fallback
                        }),
                    },
                    position: projectile.position,
                    source_id: projectile.source_id,
                    target_id: None, // Would be determined by collision
                    is_critical: false,
                    knockback_force: Vec3::ZERO,
                    penetration: 0,
                    status_effects: Vec::new(),
                };
                
                self.damage_events.push(damage_event);
                projectile.deactivate();
                
                self.combat_stats.shots_hit += 1;
                self.combat_stats.total_damage_dealt += projectile.damage;
            }
        }
    }
    
    pub fn calculate_damage(
        &self,
        base_damage: f32,
        context: &CombatContext
    ) -> f32 {
        let mut final_damage = base_damage;
        
        // Apply critical hit multiplier
        if context.is_critical_hit {
            final_damage *= 2.0;
        }
        
        // Apply range falloff
        final_damage *= context.range_modifier;
        
        // Apply elemental modifier
        final_damage *= context.elemental_modifier;
        
        final_damage
    }
    
    pub fn get_accuracy(&self) -> f32 {
        if self.combat_stats.shots_fired == 0 {
            return 0.0;
        }
        self.combat_stats.shots_hit as f32 / self.combat_stats.shots_fired as f32
    }
    
    pub fn get_critical_hit_rate(&self) -> f32 {
        if self.combat_stats.shots_hit == 0 {
            return 0.0;
        }
        self.combat_stats.critical_hits as f32 / self.combat_stats.shots_hit as f32
    }
}
