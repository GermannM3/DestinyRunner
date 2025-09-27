//! Enemy system with AI and behaviors
//! Author: MiniMax Agent

use crate::core::*;
use crate::combat::*;
use crate::physics::PhysicsWorld;
use glam::{Vec3, Quat};
use wasm_bindgen::JsValue;
use std::collections::HashMap;

pub mod ai;
pub mod types;
pub mod spawning;

pub use ai::*;
pub use types::*;
pub use spawning::*;

/// Enemy entity structure
struct Enemy {
    pub id: EntityId,
    pub enemy_type: EnemyType,
    pub transform: Transform,
    pub health: f32,
    pub max_health: f32,
    pub movement: Movement,
    pub ai_state: AIState,
    pub behavior: Box<dyn EnemyBehavior>,
    pub stats: EnemyStats,
    pub weapons: Vec<EnemyWeapon>,
    pub current_weapon: usize,
    pub target_id: Option<EntityId>,
    pub last_seen_target_position: Option<Vec3>,
    pub patrol_points: Vec<Vec3>,
    pub current_patrol_index: usize,
    pub alert_level: AlertLevel,
    pub last_damage_time: f32,
    pub is_alive: bool,
    pub loot_table: LootTable,
    pub experience_reward: u32,
}

/// Enemy statistics
#[derive(Debug, Clone)]
struct EnemyStats {
    pub damage: f32,
    pub defense: f32,
    pub speed: f32,
    pub detection_range: f32,
    pub attack_range: f32,
    pub accuracy: f32,
    pub reaction_time: f32,
    pub aggression: f32,
    pub intelligence: f32,
}

/// AI state enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AIState {
    Idle,
    Patrolling,
    Investigating,
    Pursuing,
    Attacking,
    Retreating,
    Stunned,
    Dead,
}

/// Alert level system
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum AlertLevel {
    Calm,       // Normal patrol behavior
    Suspicious, // Investigating disturbance
    Alert,      // Active search for threats
    Combat,     // Engaging in combat
}

/// Enemy weapon structure
#[derive(Debug, Clone)]
struct EnemyWeapon {
    pub weapon_type: WeaponType,
    pub damage_modifier: f32,
    pub accuracy_modifier: f32,
    pub fire_rate_modifier: f32,
    pub ammo: Option<u32>, // None for infinite ammo
}

/// Loot table for enemy drops
#[derive(Debug, Clone)]
struct LootTable {
    pub items: Vec<LootItem>,
    pub guaranteed_drops: Vec<LootItem>,
}

#[derive(Debug, Clone)]
struct LootItem {
    pub item_type: ItemType,
    pub drop_chance: f32,
    pub quantity_min: u32,
    pub quantity_max: u32,
}

#[derive(Debug, Clone)]
enum ItemType {
    Ammo(WeaponType),
    Health,
    Armor,
    Weapon(WeaponType),
    Material(String),
    Currency,
}

/// Enemy behavior trait
trait EnemyBehavior {
    fn update(&mut self, enemy: &mut Enemy, delta_time: f32, player_position: Option<Vec3>) -> Result<(), JsValue>;
    fn on_damage_taken(&mut self, enemy: &mut Enemy, damage: f32, source_position: Vec3);
    fn on_target_lost(&mut self, enemy: &mut Enemy);
    fn can_see_target(&self, enemy: &Enemy, target_position: Vec3) -> bool;
    fn get_desired_position(&self, enemy: &Enemy) -> Option<Vec3>;
}

/// Enemy manager for handling all enemies
struct EnemyManager {
    pub enemies: HashMap<EntityId, Enemy>,
    pub spawners: Vec<EnemySpawner>,
    pub active_enemy_count: usize,
    pub max_enemies: usize,
    pub difficulty_multiplier: f32,
}

impl EnemyManager {
    pub fn new(max_enemies: usize) -> Self {
        Self {
            enemies: HashMap::new(),
            spawners: Vec::new(),
            active_enemy_count: 0,
            max_enemies,
            difficulty_multiplier: 1.0,
        }
    }
    
    pub fn spawn_enemy(&mut self, enemy_type: EnemyType, position: Vec3) -> Result<EntityId, JsValue> {
        if self.active_enemy_count >= self.max_enemies {
            return Err(JsValue::from_str("Maximum enemy count reached"));
        }
        
        let enemy_id = self.generate_enemy_id();
        let enemy = Enemy::new(enemy_id, enemy_type, position, self.difficulty_multiplier);
        
        self.enemies.insert(enemy_id, enemy);
        self.active_enemy_count += 1;
        
        Ok(enemy_id)
    }
    
    pub fn update(&mut self, delta_time: f32, player_position: Option<Vec3>, physics: &mut PhysicsWorld) -> Result<(), JsValue> {
        // Update all enemies
        let mut enemies_to_remove = Vec::new();
        
        for (enemy_id, enemy) in self.enemies.iter_mut() {
            if !enemy.is_alive {
                enemies_to_remove.push(*enemy_id);
                continue;
            }
            
            enemy.update(delta_time, player_position, physics)?;
        }
        
        // Remove dead enemies
        for enemy_id in enemies_to_remove {
            self.remove_enemy(enemy_id);
        }
        
        // Update spawners
        let mut spawns: Vec<(EnemyType, Vec3)> = Vec::new();
        for spawner in &mut self.spawners {
            spawner.update(delta_time, self.active_enemy_count, self.max_enemies)?;
            
            if let Some((enemy_type, position)) = spawner.try_spawn() {
                spawns.push((enemy_type, position));
            }
        }
        for (enemy_type, position) in spawns {
            self.spawn_enemy(enemy_type, position)?;
        }
        
        Ok(())
    }
    
    pub fn remove_enemy(&mut self, enemy_id: EntityId) {
        if self.enemies.remove(&enemy_id).is_some() {
            self.active_enemy_count = self.active_enemy_count.saturating_sub(1);
        }
    }
    
    pub fn damage_enemy(&mut self, enemy_id: EntityId, damage: f32, source_position: Vec3) -> Option<bool> {
        if let Some(enemy) = self.enemies.get_mut(&enemy_id) {
            enemy.take_damage(damage, source_position);
            Some(!enemy.is_alive)
        } else {
            None
        }
    }
    
    pub fn get_enemies_in_range(&self, position: Vec3, range: f32) -> Vec<EntityId> {
        self.enemies
            .iter()
            .filter(|(_, enemy)| {
                enemy.is_alive && (enemy.transform.position - position).length() <= range
            })
            .map(|(&id, _)| id)
            .collect()
    }
    
    pub fn add_spawner(&mut self, spawner: EnemySpawner) {
        self.spawners.push(spawner);
    }
    
    pub fn set_difficulty(&mut self, multiplier: f32) {
        self.difficulty_multiplier = multiplier.max(0.1);
    }
    
    pub fn clear_all_enemies(&mut self) {
        self.enemies.clear();
        self.active_enemy_count = 0;
    }
    
    fn generate_enemy_id(&self) -> EntityId {
        // Simple ID generation - in real implementation would be more sophisticated
        static mut COUNTER: u64 = 1000;
        unsafe {
            COUNTER += 1;
            COUNTER
        }
    }
    
    pub fn get_enemy(&self, enemy_id: EntityId) -> Option<&Enemy> {
        self.enemies.get(&enemy_id)
    }
    
    pub fn get_enemy_mut(&mut self, enemy_id: EntityId) -> Option<&mut Enemy> {
        self.enemies.get_mut(&enemy_id)
    }
    
    pub fn get_alive_enemy_count(&self) -> usize {
        self.enemies.values().filter(|e| e.is_alive).count()
    }
}

impl Enemy {
    pub fn new(id: EntityId, enemy_type: EnemyType, position: Vec3, difficulty_multiplier: f32) -> Self {
        let base_stats = enemy_type.get_base_stats();
        let stats = EnemyStats {
            damage: base_stats.damage * difficulty_multiplier,
            defense: base_stats.defense,
            speed: base_stats.speed,
            detection_range: base_stats.detection_range,
            attack_range: base_stats.attack_range,
            accuracy: base_stats.accuracy,
            reaction_time: base_stats.reaction_time,
            aggression: base_stats.aggression,
            intelligence: base_stats.intelligence,
        };
        
        let max_health = enemy_type.get_base_health() * difficulty_multiplier;
        let behavior = enemy_type.create_behavior();
        let weapons = enemy_type.get_weapons();
        let loot_table = enemy_type.get_loot_table();
        
        let mut movement = Movement::default();
        movement.max_speed = stats.speed;
        
        Self {
            id,
            enemy_type,
            transform: Transform::translation(position),
            health: max_health,
            max_health,
            movement,
            ai_state: AIState::Idle,
            behavior,
            stats,
            weapons,
            current_weapon: 0,
            target_id: None,
            last_seen_target_position: None,
            patrol_points: Vec::new(),
            current_patrol_index: 0,
            alert_level: AlertLevel::Calm,
            last_damage_time: 0.0,
            is_alive: true,
            loot_table,
            experience_reward: enemy_type.get_experience_reward(),
        }
    }
    
    pub fn update(&mut self, delta_time: f32, player_position: Option<Vec3>, physics: &mut PhysicsWorld) -> Result<(), JsValue> {
        if !self.is_alive {
            return Ok(());
        }
        
        // Update AI behavior
        // Create a temporary reference to avoid multiple mutable borrows
        // let behavior = std::mem::take(&mut self.behavior);
        // behavior.update(self, delta_time, player_position)?;
        // self.behavior = behavior;
        // TODO: fix behavior borrowing
        
        // Update movement
        self.movement.update(delta_time);
        
        // Apply movement to transform
        self.transform.position += self.movement.velocity * delta_time;
        
        // Update alert level over time
        self.update_alert_level(delta_time);
        
        // Check for ground collision
        self.check_ground_collision(physics);
        
        Ok(())
    }
    
    pub fn take_damage(&mut self, damage: f32, source_position: Vec3) {
        let actual_damage = damage * (1.0 - self.stats.defense * 0.01);
        self.health = (self.health - actual_damage).max(0.0);
        
        if self.health <= 0.0 {
            self.is_alive = false;
            self.ai_state = AIState::Dead;
            return;
        }
        
        // Update alert state
        self.alert_level = AlertLevel::Combat;
        self.last_damage_time = 0.0; // Would be current game time
        
        // Notify behavior
        // Create a temporary reference to avoid multiple mutable borrows
        // let behavior = std::mem::take(&mut self.behavior);
        // behavior.on_damage_taken(self, actual_damage, source_position);
        // self.behavior = behavior;
        // TODO: fix behavior borrowing
    }
    
    pub fn can_see_target(&self, target_position: Vec3) -> bool {
        let distance = (target_position - self.transform.position).length();
        if distance > self.stats.detection_range {
            return false;
        }
        
        // Check if target is in line of sight
        self.behavior.can_see_target(self, target_position)
    }
    
    pub fn set_patrol_points(&mut self, points: Vec<Vec3>) {
        self.patrol_points = points;
        self.current_patrol_index = 0;
    }
    
    pub fn get_current_patrol_target(&self) -> Option<Vec3> {
        if self.patrol_points.is_empty() {
            None
        } else {
            Some(self.patrol_points[self.current_patrol_index])
        }
    }
    
    pub fn advance_patrol(&mut self) {
        if !self.patrol_points.is_empty() {
            self.current_patrol_index = (self.current_patrol_index + 1) % self.patrol_points.len();
        }
    }
    
    pub fn get_current_weapon(&self) -> Option<&EnemyWeapon> {
        self.weapons.get(self.current_weapon)
    }
    
    pub fn switch_weapon(&mut self, weapon_index: usize) {
        if weapon_index < self.weapons.len() {
            self.current_weapon = weapon_index;
        }
    }
    
    pub fn is_in_attack_range(&self, target_position: Vec3) -> bool {
        let distance = (target_position - self.transform.position).length();
        distance <= self.stats.attack_range
    }
    
    fn update_alert_level(&mut self, delta_time: f32) {
        // Gradually reduce alert level over time if not in combat
        let calm_down_time = 10.0; // Seconds
        
        if self.alert_level > AlertLevel::Calm {
            let time_since_damage = 0.0 - self.last_damage_time; // Would use actual game time
            
            if time_since_damage > calm_down_time {
                self.alert_level = match self.alert_level {
                    AlertLevel::Combat => AlertLevel::Alert,
                    AlertLevel::Alert => AlertLevel::Suspicious,
                    AlertLevel::Suspicious => AlertLevel::Calm,
                    AlertLevel::Calm => AlertLevel::Calm,
                };
                self.last_damage_time = 0.0;
            }
        }
    }
    
    fn check_ground_collision(&mut self, physics: &PhysicsWorld) {
        // Simplified ground collision - would integrate with physics system
        if self.transform.position.y <= 0.0 {
            self.transform.position.y = 0.0;
            self.movement.land();
        }
    }
    
    pub fn get_loot(&self) -> Vec<LootItem> {
        let mut loot = self.loot_table.guaranteed_drops.clone();
        
        for item in &self.loot_table.items {
            if crate::core::math::random::random_f32() < item.drop_chance {
                loot.push(item.clone());
            }
        }
        
        loot
    }
    
    pub fn get_experience_reward(&self) -> u32 {
        self.experience_reward
    }
}

/// Enemy formation system for coordinated attacks
#[derive(Debug)]
struct EnemyFormation {
    pub formation_type: FormationType,
    pub leader_id: Option<EntityId>,
    pub members: Vec<EntityId>,
    pub target_position: Option<Vec3>,
    pub formation_radius: f32,
}

#[derive(Debug, Clone, Copy)]
enum FormationType {
    Circle,
    Line,
    Wedge,
    Surround,
}

impl EnemyFormation {
    pub fn new(formation_type: FormationType, leader_id: EntityId) -> Self {
        Self {
            formation_type,
            leader_id: Some(leader_id),
            members: vec![leader_id],
            target_position: None,
            formation_radius: 5.0,
        }
    }
    
    pub fn add_member(&mut self, enemy_id: EntityId) {
        if !self.members.contains(&enemy_id) {
            self.members.push(enemy_id);
        }
    }
    
    pub fn remove_member(&mut self, enemy_id: EntityId) {
        self.members.retain(|&id| id != enemy_id);
        
        // If leader is removed, promote another member
        if Some(enemy_id) == self.leader_id {
            self.leader_id = self.members.first().copied();
        }
    }
    
    pub fn get_formation_position(&self, member_id: EntityId, center_position: Vec3) -> Option<Vec3> {
        let member_index = self.members.iter().position(|&id| id == member_id)?;
        let member_count = self.members.len();
        
        match self.formation_type {
            FormationType::Circle => {
                let angle = (member_index as f32 / member_count as f32) * 2.0 * std::f32::consts::PI;
                let offset = Vec3::new(
                    angle.cos() * self.formation_radius,
                    0.0,
                    angle.sin() * self.formation_radius,
                );
                Some(center_position + offset)
            },
            FormationType::Line => {
                let spacing = 2.0;
                let total_width = (member_count - 1) as f32 * spacing;
                let start_offset = -total_width * 0.5;
                let offset = Vec3::new(start_offset + member_index as f32 * spacing, 0.0, 0.0);
                Some(center_position + offset)
            },
            FormationType::Wedge => {
                let row = (member_index as f32).sqrt() as usize;
                let position_in_row = member_index - row * row;
                let offset = Vec3::new(
                    (position_in_row as f32 - row as f32 * 0.5) * 2.0,
                    0.0,
                    -(row as f32 * 3.0),
                );
                Some(center_position + offset)
            },
            FormationType::Surround => {
                // Similar to circle but with varying distances
                let angle = (member_index as f32 / member_count as f32) * 2.0 * std::f32::consts::PI;
                let distance = self.formation_radius + (member_index % 2) as f32 * 2.0;
                let offset = Vec3::new(
                    angle.cos() * distance,
                    0.0,
                    angle.sin() * distance,
                );
                Some(center_position + offset)
            }
        }
    }
}
