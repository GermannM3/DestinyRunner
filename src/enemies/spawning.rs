//! Enemy spawning system
//! Author: MiniMax Agent

use crate::enemies::*;
use crate::core::*;
use glam::Vec3;
use wasm_bindgen::JsValue;
use std::collections::HashMap;

/// Enemy spawner configuration
#[derive(Debug, Clone)]
pub struct EnemySpawner {
    pub spawn_position: Vec3,
    pub spawn_radius: f32,
    pub spawn_table: SpawnTable,
    pub spawn_interval: f32,
    pub last_spawn_time: f32,
    pub max_concurrent_enemies: usize,
    pub current_enemy_count: usize,
    pub is_active: bool,
    pub activation_range: f32,
    pub deactivation_range: f32,
    pub spawn_on_activation: bool,
    pub faction_preference: Option<EnemyFaction>,
    pub difficulty_scaling: bool,
    pub wave_spawning: bool,
    pub wave_config: Option<WaveConfig>,
}

/// Spawn table defining what enemies can spawn
#[derive(Debug, Clone)]
pub struct SpawnTable {
    pub entries: Vec<SpawnEntry>,
    pub total_weight: f32,
}

#[derive(Debug, Clone)]
pub struct SpawnEntry {
    pub enemy_type: EnemyType,
    pub weight: f32,
    pub min_level: u32,
    pub max_level: u32,
    pub group_size_min: u32,
    pub group_size_max: u32,
    pub required_enemies: Vec<EnemyType>, // Must spawn with these
    pub forbidden_enemies: Vec<EnemyType>, // Cannot spawn with these
}

/// Wave spawning configuration
#[derive(Debug, Clone)]
pub struct WaveConfig {
    pub current_wave: u32,
    pub max_waves: u32,
    pub enemies_per_wave: u32,
    pub wave_interval: f32,
    pub last_wave_time: f32,
    pub wave_difficulty_multiplier: f32,
    pub boss_waves: Vec<u32>, // Wave numbers that spawn bosses
    pub is_wave_active: bool,
    pub enemies_spawned_this_wave: u32,
}

/// Spawn point for individual enemy placement
#[derive(Debug, Clone)]
pub struct SpawnPoint {
    pub position: Vec3,
    pub is_occupied: bool,
    pub last_used_time: f32,
    pub cooldown: f32,
    pub preferred_enemy_types: Vec<EnemyType>,
    pub spawn_effects: bool,
}

/// Formation spawning for coordinated enemy groups
#[derive(Debug, Clone)]
pub struct FormationSpawn {
    pub formation_type: FormationType,
    pub center_position: Vec3,
    pub formation_radius: f32,
    pub enemy_types: Vec<EnemyType>,
    pub leader_type: Option<EnemyType>,
    pub spawn_delay_between_enemies: f32,
}

/// Dynamic spawn zone that adjusts based on player behavior
#[derive(Debug)]
pub struct DynamicSpawnZone {
    pub center: Vec3,
    pub current_radius: f32,
    pub min_radius: f32,
    pub max_radius: f32,
    pub expansion_rate: f32,
    pub contraction_rate: f32,
    pub player_distance_threshold: f32,
    pub enemy_density_target: f32,
    pub spawners: Vec<EnemySpawner>,
}

impl EnemySpawner {
    pub fn new(position: Vec3, spawn_table: SpawnTable) -> Self {
        Self {
            spawn_position: position,
            spawn_radius: 5.0,
            spawn_table,
            spawn_interval: 10.0,
            last_spawn_time: 0.0,
            max_concurrent_enemies: 5,
            current_enemy_count: 0,
            is_active: true,
            activation_range: 50.0,
            deactivation_range: 100.0,
            spawn_on_activation: true,
            faction_preference: None,
            difficulty_scaling: true,
            wave_spawning: false,
            wave_config: None,
        }
    }
    
    pub fn update(&mut self, delta_time: f32, total_enemy_count: usize, max_enemies: usize) -> Result<(), JsValue> {
        if !self.is_active {
            return Ok(());
        }
        
        let current_time = 0.0; // Would get from game time
        
        if self.wave_spawning {
            self.update_wave_spawning(delta_time, current_time)?;
        } else {
            self.update_normal_spawning(delta_time, current_time, total_enemy_count, max_enemies)?;
        }
        
        Ok(())
    }
    
    fn update_normal_spawning(&mut self, delta_time: f32, current_time: f32, total_enemy_count: usize, max_enemies: usize) -> Result<(), JsValue> {
        // Check if we can spawn
        if self.current_enemy_count >= self.max_concurrent_enemies ||
           total_enemy_count >= max_enemies ||
           current_time - self.last_spawn_time < self.spawn_interval {
            return Ok(());
        }
        
        // Attempt to spawn
        if let Some((enemy_type, position)) = self.generate_spawn() {
            self.last_spawn_time = current_time;
            self.current_enemy_count += 1;
        }
        
        Ok(())
    }
    
    fn update_wave_spawning(&mut self, delta_time: f32, current_time: f32) -> Result<(), JsValue> {
        if let Some(ref mut wave_config) = self.wave_config {
            if !wave_config.is_wave_active {
                // Check if it's time for the next wave
                if current_time - wave_config.last_wave_time >= wave_config.wave_interval {
                    self.start_next_wave()?;
                }
            } else {
                // Spawn enemies for current wave
                if wave_config.enemies_spawned_this_wave < wave_config.enemies_per_wave {
                    if current_time - self.last_spawn_time >= self.spawn_interval {
                        // TODO: fix borrowing issue
                        // if let Some((enemy_type, position)) = self.generate_spawn() {
                        //     self.last_spawn_time = current_time;
                        //     wave_config.enemies_spawned_this_wave += 1;
                        // }
                    }
                } else {
                    // Wave complete
                    wave_config.is_wave_active = false;
                    wave_config.last_wave_time = current_time;
                }
            }
        }
        
        Ok(())
    }
    
    fn start_next_wave(&mut self) -> Result<(), JsValue> {
        if let Some(ref mut wave_config) = self.wave_config {
            if wave_config.current_wave < wave_config.max_waves {
                wave_config.current_wave += 1;
                wave_config.is_wave_active = true;
                wave_config.enemies_spawned_this_wave = 0;
                
                // Increase difficulty
                wave_config.enemies_per_wave = (wave_config.enemies_per_wave as f32 * 1.1) as u32;
                
                // Check if this is a boss wave
                if wave_config.boss_waves.contains(&wave_config.current_wave) {
                    // Выносим вызов spawn_boss_wave за пределы мутабельного заимствования
                    drop(wave_config);
                    self.spawn_boss_wave()?;
                    return Ok(());
                }
                
                log::info!("Starting wave {}/{}", wave_config.current_wave, wave_config.max_waves);
            }
        }
        
        Ok(())
    }
    
    fn spawn_boss_wave(&mut self) -> Result<(), JsValue> {
        // Modify spawn table to include boss enemies
        log::info!("Boss wave incoming!");
        Ok(())
    }
    
    pub fn try_spawn(&self) -> Option<(EnemyType, Vec3)> {
        if !self.is_active || self.current_enemy_count >= self.max_concurrent_enemies {
            return None;
        }
        
        self.generate_spawn()
    }
    
    fn generate_spawn(&self) -> Option<(EnemyType, Vec3)> {
        // Select enemy type from spawn table
        let enemy_type = self.select_enemy_type()?;
        
        // Generate spawn position
        let spawn_position = self.generate_spawn_position();
        
        Some((enemy_type, spawn_position))
    }
    
    fn select_enemy_type(&self) -> Option<EnemyType> {
        if self.spawn_table.entries.is_empty() {
            return None;
        }
        
        let mut random_value = crate::core::math::random::random_f32() * self.spawn_table.total_weight;
        
        for entry in &self.spawn_table.entries {
            random_value -= entry.weight;
            if random_value <= 0.0 {
                return Some(entry.enemy_type);
            }
        }
        
        // Fallback to first entry
        Some(self.spawn_table.entries[0].enemy_type)
    }
    
    fn generate_spawn_position(&self) -> Vec3 {
        let angle = crate::core::math::random::random_f32() * 2.0 * std::f32::consts::PI;
        let distance = crate::core::math::random::random_f32() * self.spawn_radius;
        
        Vec3::new(
            self.spawn_position.x + angle.cos() * distance,
            self.spawn_position.y,
            self.spawn_position.z + angle.sin() * distance,
        )
    }
    
    pub fn activate(&mut self) {
        self.is_active = true;
        if self.spawn_on_activation {
            self.last_spawn_time = 0.0; // Force immediate spawn
        }
    }
    
    pub fn deactivate(&mut self) {
        self.is_active = false;
    }
    
    pub fn update_player_distance(&mut self, player_position: Vec3) {
        let distance = (player_position - self.spawn_position).length();
        
        if distance <= self.activation_range && !self.is_active {
            self.activate();
        } else if distance >= self.deactivation_range && self.is_active {
            self.deactivate();
        }
    }
    
    pub fn enemy_destroyed(&mut self) {
        self.current_enemy_count = self.current_enemy_count.saturating_sub(1);
    }
    
    pub fn set_wave_spawning(&mut self, waves: u32, enemies_per_wave: u32) {
        self.wave_spawning = true;
        self.wave_config = Some(WaveConfig {
            current_wave: 0,
            max_waves: waves,
            enemies_per_wave,
            wave_interval: 30.0,
            last_wave_time: 0.0,
            wave_difficulty_multiplier: 1.1,
            boss_waves: vec![waves / 2, waves], // Boss at middle and end
            is_wave_active: false,
            enemies_spawned_this_wave: 0,
        });
    }
}

impl SpawnTable {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            total_weight: 0.0,
        }
    }
    
    pub fn add_entry(&mut self, entry: SpawnEntry) {
        self.total_weight += entry.weight;
        self.entries.push(entry);
    }
    
    pub fn create_fallen_table() -> Self {
        let mut table = SpawnTable::new();
        
        table.add_entry(SpawnEntry {
            enemy_type: EnemyType::FallenDreg,
            weight: 50.0,
            min_level: 1,
            max_level: 10,
            group_size_min: 2,
            group_size_max: 4,
            required_enemies: vec![],
            forbidden_enemies: vec![],
        });
        
        table.add_entry(SpawnEntry {
            enemy_type: EnemyType::FallenVandal,
            weight: 30.0,
            min_level: 3,
            max_level: 15,
            group_size_min: 1,
            group_size_max: 2,
            required_enemies: vec![],
            forbidden_enemies: vec![],
        });
        
        table.add_entry(SpawnEntry {
            enemy_type: EnemyType::FallenCaptain,
            weight: 10.0,
            min_level: 5,
            max_level: 20,
            group_size_min: 1,
            group_size_max: 1,
            required_enemies: vec![EnemyType::FallenDreg], // Always spawns with dregs
            forbidden_enemies: vec![],
        });
        
        table
    }
    
    pub fn create_cabal_table() -> Self {
        let mut table = SpawnTable::new();
        
        table.add_entry(SpawnEntry {
            enemy_type: EnemyType::CabalLegionary,
            weight: 60.0,
            min_level: 1,
            max_level: 12,
            group_size_min: 2,
            group_size_max: 3,
            required_enemies: vec![],
            forbidden_enemies: vec![],
        });
        
        table.add_entry(SpawnEntry {
            enemy_type: EnemyType::CabalCenturion,
            weight: 25.0,
            min_level: 4,
            max_level: 18,
            group_size_min: 1,
            group_size_max: 1,
            required_enemies: vec![],
            forbidden_enemies: vec![],
        });
        
        table.add_entry(SpawnEntry {
            enemy_type: EnemyType::CabalColossus,
            weight: 5.0,
            min_level: 8,
            max_level: 25,
            group_size_min: 1,
            group_size_max: 1,
            required_enemies: vec![EnemyType::CabalLegionary],
            forbidden_enemies: vec![],
        });
        
        table
    }
    
    pub fn create_mixed_table() -> Self {
        let mut table = SpawnTable::new();
        
        // Add various enemy types for diverse encounters
        table.add_entry(SpawnEntry {
            enemy_type: EnemyType::FallenDreg,
            weight: 25.0,
            min_level: 1,
            max_level: 8,
            group_size_min: 1,
            group_size_max: 3,
            required_enemies: vec![],
            forbidden_enemies: vec![EnemyType::CabalLegionary], // Factions don't mix
        });
        
        table.add_entry(SpawnEntry {
            enemy_type: EnemyType::CabalLegionary,
            weight: 25.0,
            min_level: 1,
            max_level: 8,
            group_size_min: 1,
            group_size_max: 2,
            required_enemies: vec![],
            forbidden_enemies: vec![EnemyType::FallenDreg],
        });
        
        table.add_entry(SpawnEntry {
            enemy_type: EnemyType::VexGoblin,
            weight: 20.0,
            min_level: 2,
            max_level: 10,
            group_size_min: 2,
            group_size_max: 4,
            required_enemies: vec![],
            forbidden_enemies: vec![],
        });
        
        table
    }
}

impl DynamicSpawnZone {
    pub fn new(center: Vec3, initial_radius: f32) -> Self {
        Self {
            center,
            current_radius: initial_radius,
            min_radius: initial_radius * 0.5,
            max_radius: initial_radius * 2.0,
            expansion_rate: 1.0,
            contraction_rate: 2.0,
            player_distance_threshold: 30.0,
            enemy_density_target: 0.5, // Enemies per unit area
            spawners: Vec::new(),
        }
    }
    
    pub fn update(&mut self, delta_time: f32, player_position: Vec3, current_enemy_count: usize) {
        let player_distance = (player_position - self.center).length();
        let current_area = std::f32::consts::PI * self.current_radius * self.current_radius;
        let current_density = current_enemy_count as f32 / current_area;
        
        // Adjust radius based on player distance and enemy density
        if player_distance < self.player_distance_threshold || current_density < self.enemy_density_target {
            // Expand spawn zone
            self.current_radius = (self.current_radius + self.expansion_rate * delta_time).min(self.max_radius);
        } else {
            // Contract spawn zone
            self.current_radius = (self.current_radius - self.contraction_rate * delta_time).max(self.min_radius);
        }
        
        // Update spawner positions
        self.update_spawner_positions();
    }
    
    fn update_spawner_positions(&mut self) {
        // Redistribute spawners around the new radius
        let spawner_count = self.spawners.len();
        if spawner_count == 0 {
            return;
        }
        
        for (i, spawner) in self.spawners.iter_mut().enumerate() {
            let angle = (i as f32 / spawner_count as f32) * 2.0 * std::f32::consts::PI;
            let distance = self.current_radius * 0.8; // Slightly inside the radius
            
            spawner.spawn_position = Vec3::new(
                self.center.x + angle.cos() * distance,
                self.center.y,
                self.center.z + angle.sin() * distance,
            );
        }
    }
    
    pub fn add_spawner(&mut self, mut spawner: EnemySpawner) {
        // Position the spawner within the zone
        let angle = crate::core::math::random::random_f32() * 2.0 * std::f32::consts::PI;
        let distance = self.current_radius * 0.8;
        
        spawner.spawn_position = Vec3::new(
            self.center.x + angle.cos() * distance,
            self.center.y,
            self.center.z + angle.sin() * distance,
        );
        
        self.spawners.push(spawner);
    }
}
