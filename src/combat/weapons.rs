//! Weapon system implementation
//! Author: MiniMax Agent

use crate::combat::*;
use crate::core::math::*;
use glam::Vec3;
use wasm_bindgen::JsValue;

/// Individual weapon instance
#[derive(Debug, Clone)]
pub struct Weapon {
    pub weapon_type: WeaponType,
    pub stats: WeaponStats,
    pub current_ammo: u32,
    pub reserve_ammo: u32,
    pub last_fire_time: f32,
    pub is_reloading: bool,
    pub reload_start_time: f32,
    pub modifications: Vec<WeaponMod>,
    pub condition: f32, // 0.0 to 1.0, affects performance
}

/// Weapon statistics
#[derive(Debug, Clone)]
pub struct WeaponStats {
    pub damage: f32,
    pub fire_rate: f32, // Rounds per second
    pub range: f32,
    pub accuracy: f32,
    pub stability: f32,
    pub reload_time: f32,
    pub magazine_size: u32,
    pub max_reserve_ammo: u32,
    pub critical_multiplier: f32,
    pub projectile_speed: f32,
    pub spread_angle: f32,
    pub damage_falloff_start: f32,
    pub damage_falloff_end: f32,
}

/// Weapon modifications
#[derive(Debug, Clone)]
pub enum WeaponMod {
    Scope(ScopeType),
    Barrel(BarrelMod),
    Magazine(MagazineMod),
    Stock(StockMod),
    Sight(SightType),
}

#[derive(Debug, Clone)]
pub enum ScopeType {
    RedDot,
    Holographic,
    Sniper4x,
    Sniper8x,
}

#[derive(Debug, Clone)]
pub enum BarrelMod {
    Silencer,
    Compensator,
    ExtendedBarrel,
}

#[derive(Debug, Clone)]
pub enum MagazineMod {
    ExtendedMag,
    FastReload,
    HighCapacity,
}

#[derive(Debug, Clone)]
pub enum StockMod {
    Stability,
    Mobility,
    Precision,
}

#[derive(Debug, Clone)]
pub enum SightType {
    IronSights,
    RedDot,
    Reflex,
    ACOG,
}

impl Weapon {
    pub fn new(weapon_type: WeaponType) -> Self {
        let stats = weapon_type.get_base_stats();
        Self {
            weapon_type,
            current_ammo: stats.magazine_size,
            reserve_ammo: stats.max_reserve_ammo,
            last_fire_time: 0.0,
            is_reloading: false,
            reload_start_time: 0.0,
            modifications: Vec::new(),
            condition: 1.0,
            stats,
        }
    }
    
    pub fn can_fire(&self) -> bool {
        !self.is_reloading && self.current_ammo > 0
    }
    
    pub fn fire(&mut self, origin: Vec3, direction: Vec3, spread: f32) -> Result<Vec<Projectile>, JsValue> {
        if !self.can_fire() {
            return Ok(Vec::new());
        }
        
        let current_time = 0.0; // Would get from game time
        let fire_interval = 1.0 / self.stats.fire_rate;
        
        if current_time - self.last_fire_time < fire_interval {
            return Ok(Vec::new());
        }
        
        self.current_ammo -= 1;
        self.last_fire_time = current_time;
        
        // Apply weapon condition effects
        let condition_modifier = self.condition;
        let actual_spread = spread + (self.stats.spread_angle * (1.0 - condition_modifier));
        
        let projectiles = self.create_projectiles(origin, direction, actual_spread)?;
        
        // Degrade weapon condition slightly
        self.condition = (self.condition - 0.0001).max(0.1);
        
        Ok(projectiles)
    }
    
    fn create_projectiles(&self, origin: Vec3, direction: Vec3, spread: f32) -> Result<Vec<Projectile>, JsValue> {
        let mut projectiles = Vec::new();
        
        match self.weapon_type {
            WeaponType::Shotgun => {
                // Multiple pellets for shotguns
                for _ in 0..8 {
                    let spread_dir = self.apply_spread(direction, spread * 2.0);
                    projectiles.push(Projectile::new(
                        origin,
                        spread_dir,
                        self.stats.damage * 0.3, // Each pellet does less damage
                        self.stats.projectile_speed,
                        self.stats.range,
                        ProjectileType::Bullet,
                    ));
                }
            },
            _ => {
                // Single projectile for most weapons
                let spread_dir = self.apply_spread(direction, spread);
                projectiles.push(Projectile::new(
                    origin,
                    spread_dir,
                    self.stats.damage,
                    self.stats.projectile_speed,
                    self.stats.range,
                    self.get_projectile_type(),
                ));
            }
        }
        
        Ok(projectiles)
    }
    
    fn apply_spread(&self, direction: Vec3, spread: f32) -> Vec3 {
        if spread <= 0.0 {
            return direction;
        }
        
        let spread_x = random::random_range(-spread, spread);
        let spread_y = random::random_range(-spread, spread);
        
        let right = direction.cross(Vec3::Y).normalize();
        let up = right.cross(direction).normalize();
        
        (direction + right * spread_x + up * spread_y).normalize()
    }
    
    fn get_projectile_type(&self) -> ProjectileType {
        match self.weapon_type {
            WeaponType::RocketLauncher => ProjectileType::Rocket,
            WeaponType::GrenadeLauncher => ProjectileType::Grenade,
            WeaponType::FusionRifle => ProjectileType::Energy,
            WeaponType::Bow => ProjectileType::Arrow,
            _ => ProjectileType::Bullet,
        }
    }
    
    pub fn reload(&mut self) {
        if self.is_reloading || self.current_ammo == self.stats.magazine_size || self.reserve_ammo == 0 {
            return;
        }
        
        self.is_reloading = true;
        self.reload_start_time = 0.0; // Would get from game time
    }
    
    pub fn update(&mut self, delta_time: f32) {
        if self.is_reloading {
            let reload_time = self.get_modified_reload_time();
            if self.reload_start_time + reload_time <= 0.0 { // Would check against current time
                self.complete_reload();
            }
        }
    }
    
    fn complete_reload(&mut self) {
        let ammo_needed = self.stats.magazine_size - self.current_ammo;
        let ammo_to_reload = ammo_needed.min(self.reserve_ammo);
        
        self.current_ammo += ammo_to_reload;
        self.reserve_ammo -= ammo_to_reload;
        self.is_reloading = false;
    }
    
    fn get_modified_reload_time(&self) -> f32 {
        let mut reload_time = self.stats.reload_time;
        
        // Apply modification effects
        for modification in &self.modifications {
            match modification {
                WeaponMod::Magazine(MagazineMod::FastReload) => {
                    reload_time *= 0.7;
                },
                _ => {}
            }
        }
        
        reload_time
    }
    
    pub fn get_slot(&self) -> WeaponSlot {
        self.weapon_type.get_slot()
    }
    
    pub fn add_modification(&mut self, modification: WeaponMod) {
        // Remove existing modification of the same type
        self.modifications.retain(|m| std::mem::discriminant(m) != std::mem::discriminant(&modification));
        
        self.modifications.push(modification);
        self.recalculate_stats();
    }
    
    fn recalculate_stats(&mut self) {
        // Reset to base stats
        self.stats = self.weapon_type.get_base_stats();
        
        // Apply modification effects
        for modification in &self.modifications {
            match modification {
                WeaponMod::Scope(_) => {
                    self.stats.accuracy *= 1.2;
                },
                WeaponMod::Barrel(BarrelMod::Silencer) => {
                    self.stats.damage *= 0.9;
                    self.stats.spread_angle *= 0.8;
                },
                WeaponMod::Barrel(BarrelMod::Compensator) => {
                    self.stats.stability *= 1.3;
                },
                WeaponMod::Barrel(BarrelMod::ExtendedBarrel) => {
                    self.stats.range *= 1.2;
                    self.stats.damage *= 1.1;
                },
                WeaponMod::Magazine(MagazineMod::ExtendedMag) => {
                    self.stats.magazine_size = (self.stats.magazine_size as f32 * 1.5) as u32;
                },
                WeaponMod::Magazine(MagazineMod::HighCapacity) => {
                    self.stats.magazine_size = (self.stats.magazine_size as f32 * 2.0) as u32;
                    self.stats.reload_time *= 1.3;
                },
                WeaponMod::Stock(StockMod::Stability) => {
                    self.stats.stability *= 1.4;
                },
                WeaponMod::Stock(StockMod::Mobility) => {
                    self.stats.fire_rate *= 1.1;
                },
                WeaponMod::Stock(StockMod::Precision) => {
                    self.stats.accuracy *= 1.3;
                    self.stats.spread_angle *= 0.7;
                },
                _ => {}
            }
        }
    }
    
    pub fn get_effective_range(&self) -> f32 {
        self.stats.range * self.condition
    }
    
    pub fn get_damage_at_range(&self, range: f32) -> f32 {
        if range <= self.stats.damage_falloff_start {
            return self.stats.damage;
        }
        
        if range >= self.stats.damage_falloff_end {
            return self.stats.damage * 0.3; // Minimum damage
        }
        
        let falloff_progress = (range - self.stats.damage_falloff_start) / 
                              (self.stats.damage_falloff_end - self.stats.damage_falloff_start);
        
        lerp(self.stats.damage, self.stats.damage * 0.3, falloff_progress)
    }
}

impl WeaponType {
    pub fn get_base_stats(&self) -> WeaponStats {
        match self {
            WeaponType::AutoRifle => WeaponStats {
                damage: 25.0,
                fire_rate: 8.0,
                range: 50.0,
                accuracy: 0.8,
                stability: 0.7,
                reload_time: 2.5,
                magazine_size: 30,
                max_reserve_ammo: 300,
                critical_multiplier: 1.5,
                projectile_speed: 800.0,
                spread_angle: 0.02,
                damage_falloff_start: 30.0,
                damage_falloff_end: 60.0,
            },
            WeaponType::PulseRifle => WeaponStats {
                damage: 30.0,
                fire_rate: 4.0,
                range: 60.0,
                accuracy: 0.9,
                stability: 0.8,
                reload_time: 2.8,
                magazine_size: 24,
                max_reserve_ammo: 240,
                critical_multiplier: 1.6,
                projectile_speed: 900.0,
                spread_angle: 0.015,
                damage_falloff_start: 40.0,
                damage_falloff_end: 80.0,
            },
            WeaponType::SniperRifle => WeaponStats {
                damage: 150.0,
                fire_rate: 1.0,
                range: 150.0,
                accuracy: 0.95,
                stability: 0.6,
                reload_time: 4.0,
                magazine_size: 5,
                max_reserve_ammo: 50,
                critical_multiplier: 3.0,
                projectile_speed: 1200.0,
                spread_angle: 0.005,
                damage_falloff_start: 80.0,
                damage_falloff_end: 200.0,
            },
            WeaponType::Shotgun => WeaponStats {
                damage: 80.0,
                fire_rate: 1.5,
                range: 15.0,
                accuracy: 0.6,
                stability: 0.5,
                reload_time: 3.5,
                magazine_size: 8,
                max_reserve_ammo: 80,
                critical_multiplier: 1.2,
                projectile_speed: 400.0,
                spread_angle: 0.1,
                damage_falloff_start: 8.0,
                damage_falloff_end: 20.0,
            },
            WeaponType::HandCannon => WeaponStats {
                damage: 60.0,
                fire_rate: 2.0,
                range: 40.0,
                accuracy: 0.85,
                stability: 0.6,
                reload_time: 3.0,
                magazine_size: 12,
                max_reserve_ammo: 120,
                critical_multiplier: 2.0,
                projectile_speed: 700.0,
                spread_angle: 0.025,
                damage_falloff_start: 25.0,
                damage_falloff_end: 50.0,
            },
            WeaponType::RocketLauncher => WeaponStats {
                damage: 300.0,
                fire_rate: 0.5,
                range: 100.0,
                accuracy: 0.9,
                stability: 0.4,
                reload_time: 5.0,
                magazine_size: 1,
                max_reserve_ammo: 10,
                critical_multiplier: 1.0,
                projectile_speed: 150.0,
                spread_angle: 0.01,
                damage_falloff_start: 80.0,
                damage_falloff_end: 120.0,
            },
            _ => WeaponStats {
                damage: 20.0,
                fire_rate: 5.0,
                range: 30.0,
                accuracy: 0.7,
                stability: 0.7,
                reload_time: 2.0,
                magazine_size: 20,
                max_reserve_ammo: 200,
                critical_multiplier: 1.5,
                projectile_speed: 600.0,
                spread_angle: 0.03,
                damage_falloff_start: 20.0,
                damage_falloff_end: 40.0,
            },
        }
    }
    
    pub fn get_slot(&self) -> WeaponSlot {
        match self {
            WeaponType::AutoRifle | WeaponType::PulseRifle | 
            WeaponType::ScoutRifle | WeaponType::HandCannon => WeaponSlot::Primary,
            
            WeaponType::SniperRifle | WeaponType::Shotgun | 
            WeaponType::FusionRifle => WeaponSlot::Secondary,
            
            WeaponType::RocketLauncher | WeaponType::GrenadeLauncher | 
            WeaponType::MachineGun | WeaponType::Sword | WeaponType::Bow => WeaponSlot::Heavy,
        }
    }
    
    pub fn display_name(&self) -> &'static str {
        match self {
            WeaponType::AutoRifle => "Auto Rifle",
            WeaponType::PulseRifle => "Pulse Rifle",
            WeaponType::ScoutRifle => "Scout Rifle",
            WeaponType::HandCannon => "Hand Cannon",
            WeaponType::SniperRifle => "Sniper Rifle",
            WeaponType::Shotgun => "Shotgun",
            WeaponType::FusionRifle => "Fusion Rifle",
            WeaponType::RocketLauncher => "Rocket Launcher",
            WeaponType::GrenadeLauncher => "Grenade Launcher",
            WeaponType::MachineGun => "Machine Gun",
            WeaponType::Sword => "Sword",
            WeaponType::Bow => "Bow",
        }
    }
}
