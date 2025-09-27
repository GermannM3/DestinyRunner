//! Enemy AI behaviors and states
//! Author: MiniMax Agent

use crate::enemies::*;
use crate::core::*;
use glam::Vec3;
use wasm_bindgen::JsValue;

/// Basic grunt AI behavior
#[derive(Debug)]
pub struct GruntBehavior {
    pub state_timer: f32,
    pub reaction_time: f32,
    pub last_shot_time: f32,
    pub movement_timer: f32,
    pub search_timer: f32,
}

impl GruntBehavior {
    pub fn new() -> Self {
        Self {
            state_timer: 0.0,
            reaction_time: 1.0,
            last_shot_time: 0.0,
            movement_timer: 0.0,
            search_timer: 0.0,
        }
    }
}

impl EnemyBehavior for GruntBehavior {
    fn update(&mut self, enemy: &mut Enemy, delta_time: f32, player_position: Option<Vec3>) -> Result<(), JsValue> {
        self.state_timer += delta_time;
        self.movement_timer += delta_time;
        
        match enemy.ai_state {
            AIState::Idle => {
                if let Some(player_pos) = player_position {
                    if enemy.can_see_target(player_pos) {
                        enemy.target_id = Some(1); // Player ID
                        enemy.last_seen_target_position = Some(player_pos);
                        enemy.ai_state = AIState::Pursuing;
                        enemy.alert_level = AlertLevel::Alert;
                        self.state_timer = 0.0;
                    } else if !enemy.patrol_points.is_empty() {
                        enemy.ai_state = AIState::Patrolling;
                        self.state_timer = 0.0;
                    }
                }
            },
            
            AIState::Patrolling => {
                if let Some(target) = enemy.get_current_patrol_target() {
                    let distance = (target - enemy.transform.position).length();
                    
                    if distance < 2.0 {
                        enemy.advance_patrol();
                        self.state_timer = 0.0;
                    } else {
                        self.move_towards(enemy, target, delta_time);
                    }
                }
                
                // Check for player while patrolling
                if let Some(player_pos) = player_position {
                    if enemy.can_see_target(player_pos) {
                        enemy.target_id = Some(1);
                        enemy.last_seen_target_position = Some(player_pos);
                        enemy.ai_state = AIState::Pursuing;
                        enemy.alert_level = AlertLevel::Alert;
                        self.state_timer = 0.0;
                    }
                }
            },
            
            AIState::Pursuing => {
                if let Some(player_pos) = player_position {
                    if enemy.can_see_target(player_pos) {
                        enemy.last_seen_target_position = Some(player_pos);
                        
                        if enemy.is_in_attack_range(player_pos) {
                            enemy.ai_state = AIState::Attacking;
                            self.state_timer = 0.0;
                        } else {
                            self.move_towards(enemy, player_pos, delta_time);
                        }
                    } else if let Some(last_pos) = enemy.last_seen_target_position {
                        // Move to last known position
                        let distance = (last_pos - enemy.transform.position).length();
                        if distance < 3.0 {
                            enemy.ai_state = AIState::Investigating;
                            self.search_timer = 0.0;
                        } else {
                            self.move_towards(enemy, last_pos, delta_time);
                        }
                    }
                }
            },
            
            AIState::Attacking => {
                if let Some(player_pos) = player_position {
                    if enemy.can_see_target(player_pos) && enemy.is_in_attack_range(player_pos) {
                        self.attack_target(enemy, player_pos, delta_time)?;
                        
                        // Strafe occasionally
                        if self.movement_timer > 2.0 {
                            self.strafe_movement(enemy, player_pos, delta_time);
                            self.movement_timer = 0.0;
                        }
                    } else {
                        enemy.ai_state = AIState::Pursuing;
                        self.state_timer = 0.0;
                    }
                }
            },
            
            AIState::Investigating => {
                self.search_timer += delta_time;
                
                // Look around for the target
                if self.search_timer > 5.0 {
                    enemy.ai_state = AIState::Patrolling;
                    enemy.alert_level = AlertLevel::Suspicious;
                    self.state_timer = 0.0;
                }
                
                // Still check for player
                if let Some(player_pos) = player_position {
                    if enemy.can_see_target(player_pos) {
                        enemy.target_id = Some(1);
                        enemy.last_seen_target_position = Some(player_pos);
                        enemy.ai_state = AIState::Pursuing;
                        self.state_timer = 0.0;
                    }
                }
            },
            
            AIState::Retreating => {
                if enemy.health < enemy.max_health * 0.5 {
                    if let Some(player_pos) = player_position {
                        let retreat_direction = (enemy.transform.position - player_pos).normalize();
                        let retreat_target = enemy.transform.position + retreat_direction * 10.0;
                        self.move_towards(enemy, retreat_target, delta_time);
                    }
                } else {
                    enemy.ai_state = AIState::Pursuing;
                }
            },
            
            AIState::Stunned => {
                if self.state_timer > 2.0 {
                    enemy.ai_state = AIState::Pursuing;
                    self.state_timer = 0.0;
                }
            },
            
            AIState::Dead => {
                // Dead enemies don't do anything
            }
        }
        
        Ok(())
    }
    
    fn on_damage_taken(&mut self, enemy: &mut Enemy, damage: f32, source_position: Vec3) {
        // Become alert and aggressive
        enemy.alert_level = AlertLevel::Combat;
        enemy.last_seen_target_position = Some(source_position);
        
        // If health is low, consider retreating
        if enemy.health < enemy.max_health * 0.3 && enemy.stats.aggression < 0.7 {
            enemy.ai_state = AIState::Retreating;
            self.state_timer = 0.0;
        } else {
            enemy.ai_state = AIState::Pursuing;
            self.state_timer = 0.0;
        }
    }
    
    fn on_target_lost(&mut self, enemy: &mut Enemy) {
        enemy.target_id = None;
        enemy.ai_state = AIState::Investigating;
        self.search_timer = 0.0;
    }
    
    fn can_see_target(&self, enemy: &Enemy, target_position: Vec3) -> bool {
        let distance = (target_position - enemy.transform.position).length();
        if distance > enemy.stats.detection_range {
            return false;
        }
        
        // Simple line of sight check
        let direction = (target_position - enemy.transform.position).normalize();
        let forward = enemy.transform.forward();
        let dot = direction.dot(forward);
        
        // 120 degree field of view
        dot > -0.5
    }
    
    fn get_desired_position(&self, enemy: &Enemy) -> Option<Vec3> {
        match enemy.ai_state {
            AIState::Patrolling => enemy.get_current_patrol_target(),
            AIState::Pursuing | AIState::Attacking => enemy.last_seen_target_position,
            _ => None,
        }
    }
}

impl GruntBehavior {
    fn move_towards(&self, enemy: &mut Enemy, target: Vec3, delta_time: f32) {
        let direction = (target - enemy.transform.position).normalize();
        let force = direction * enemy.stats.speed * 50.0;
        enemy.movement.apply_force(force);
        
        // Face the movement direction
        let look_rotation = Quat::from_rotation_y(direction.z.atan2(direction.x));
        enemy.transform.rotation = enemy.transform.rotation.slerp(look_rotation, delta_time * 2.0);
    }
    
    fn attack_target(&mut self, enemy: &mut Enemy, target_position: Vec3, delta_time: f32) -> Result<(), JsValue> {
        let current_time = 0.0; // Would get from game time
        
        if let Some(weapon) = enemy.get_current_weapon() {
            let fire_rate = 1.0; // Base fire rate
            let fire_interval = 1.0 / fire_rate;
            
            if current_time - self.last_shot_time >= fire_interval {
                // Calculate firing direction with some inaccuracy
                let direction = (target_position - enemy.transform.position).normalize();
                let inaccuracy = 1.0 - enemy.stats.accuracy;
                let spread = inaccuracy * 0.1; // Max 10 degree spread
                
                // Here you would create a projectile or hitscan attack
                log::info!("Enemy {} fires at target", enemy.id);
                
                self.last_shot_time = current_time;
                
                // Face the target
                let look_rotation = Quat::from_rotation_y(direction.z.atan2(direction.x));
                enemy.transform.rotation = look_rotation;
            }
        }
        
        Ok(())
    }
    
    fn strafe_movement(&self, enemy: &mut Enemy, target_position: Vec3, delta_time: f32) {
        let to_target = (target_position - enemy.transform.position).normalize();
        let right = to_target.cross(Vec3::Y).normalize();
        
        // Random strafe direction
        let strafe_direction = if crate::core::math::random::random_f32() > 0.5 { right } else { -right };
        let strafe_force = strafe_direction * enemy.stats.speed * 30.0;
        
        enemy.movement.apply_force(strafe_force);
    }
}

/// Elite enemy behavior - more advanced AI
#[derive(Debug)]
pub struct EliteBehavior {
    pub base_behavior: GruntBehavior,
    pub ability_cooldown: f32,
    pub last_ability_time: f32,
    pub tactical_timer: f32,
    pub cover_position: Option<Vec3>,
}

impl EliteBehavior {
    pub fn new() -> Self {
        Self {
            base_behavior: GruntBehavior::new(),
            ability_cooldown: 8.0,
            last_ability_time: 0.0,
            tactical_timer: 0.0,
            cover_position: None,
        }
    }
}

impl EnemyBehavior for EliteBehavior {
    fn update(&mut self, enemy: &mut Enemy, delta_time: f32, player_position: Option<Vec3>) -> Result<(), JsValue> {
        self.tactical_timer += delta_time;
        
        // Use special abilities
        let current_time = 0.0; // Would get from game time
        if current_time - self.last_ability_time >= self.ability_cooldown {
            if let Some(player_pos) = player_position {
                if enemy.is_in_attack_range(player_pos) {
                    self.use_special_ability(enemy, player_pos)?;
                    self.last_ability_time = current_time;
                }
            }
        }
        
        // Enhanced tactical behavior
        if matches!(enemy.ai_state, AIState::Attacking) && self.tactical_timer > 3.0 {
            self.tactical_reposition(enemy, player_position);
            self.tactical_timer = 0.0;
        }
        
        // Delegate to base behavior for most actions
        self.base_behavior.update(enemy, delta_time, player_position)
    }
    
    fn on_damage_taken(&mut self, enemy: &mut Enemy, damage: f32, source_position: Vec3) {
        // Elites are more aggressive and don't retreat as easily
        enemy.alert_level = AlertLevel::Combat;
        enemy.last_seen_target_position = Some(source_position);
        enemy.ai_state = AIState::Pursuing;
        self.base_behavior.state_timer = 0.0;
        
        // Seek cover when heavily damaged
        if enemy.health < enemy.max_health * 0.4 {
            self.find_cover(enemy, source_position);
        }
    }
    
    fn on_target_lost(&mut self, enemy: &mut Enemy) {
        self.base_behavior.on_target_lost(enemy);
    }
    
    fn can_see_target(&self, enemy: &Enemy, target_position: Vec3) -> bool {
        self.base_behavior.can_see_target(enemy, target_position)
    }
    
    fn get_desired_position(&self, enemy: &Enemy) -> Option<Vec3> {
        self.cover_position.or_else(|| self.base_behavior.get_desired_position(enemy))
    }
}

impl EliteBehavior {
    fn use_special_ability(&mut self, enemy: &mut Enemy, target_position: Vec3) -> Result<(), JsValue> {
        match enemy.enemy_type {
            EnemyType::FallenCaptain => {
                // Teleport ability
                let teleport_distance = 8.0;
                let direction = (enemy.transform.position - target_position).normalize();
                let teleport_target = target_position + direction * teleport_distance;
                enemy.transform.position = teleport_target;
                log::info!("Fallen Captain teleports!");
            },
            EnemyType::CabalCenturion => {
                // Shield boost
                enemy.health = (enemy.health + 50.0).min(enemy.max_health);
                log::info!("Cabal Centurion activates shield boost!");
            },
            _ => {}
        }
        
        Ok(())
    }
    
    fn tactical_reposition(&mut self, enemy: &mut Enemy, player_position: Option<Vec3>) {
        if let Some(player_pos) = player_position {
            // Find a flanking position
            let to_player = (player_pos - enemy.transform.position).normalize();
            let flank_direction = Vec3::new(-to_player.z, 0.0, to_player.x); // Perpendicular
            
            let flank_position = enemy.transform.position + flank_direction * 8.0;
            
            // Move towards flank position
            let direction = (flank_position - enemy.transform.position).normalize();
            let force = direction * enemy.stats.speed * 30.0;
            enemy.movement.apply_force(force);
        }
    }
    
    fn find_cover(&mut self, enemy: &mut Enemy, threat_position: Vec3) {
        // Simple cover finding - move away from threat
        let away_direction = (enemy.transform.position - threat_position).normalize();
        self.cover_position = Some(enemy.transform.position + away_direction * 10.0);
    }
}

/// Boss behavior - highly advanced AI with multiple phases
#[derive(Debug)]
pub struct BossBehavior {
    pub current_phase: u32,
    pub phase_health_thresholds: Vec<f32>,
    pub ability_timers: Vec<f32>,
    pub ability_cooldowns: Vec<f32>,
    pub minion_spawn_timer: f32,
    pub enrage_timer: f32,
    pub is_enraged: bool,
}

impl BossBehavior {
    pub fn new() -> Self {
        Self {
            current_phase: 1,
            phase_health_thresholds: vec![0.75, 0.5, 0.25],
            ability_timers: vec![0.0, 0.0, 0.0],
            ability_cooldowns: vec![5.0, 8.0, 12.0],
            minion_spawn_timer: 0.0,
            enrage_timer: 0.0,
            is_enraged: false,
        }
    }
}

impl EnemyBehavior for BossBehavior {
    fn update(&mut self, enemy: &mut Enemy, delta_time: f32, player_position: Option<Vec3>) -> Result<(), JsValue> {
        // Update timers
        for timer in &mut self.ability_timers {
            *timer += delta_time;
        }
        self.minion_spawn_timer += delta_time;
        
        // Check for phase transitions
        let health_ratio = enemy.health / enemy.max_health;
        while self.current_phase <= self.phase_health_thresholds.len() as u32 {
            let phase_index = (self.current_phase - 1) as usize;
            if health_ratio <= self.phase_health_thresholds[phase_index] {
                self.transition_to_phase(enemy, self.current_phase + 1)?;
                break;
            } else {
                break;
            }
        }
        
        // Enrage at low health
        if health_ratio < 0.1 && !self.is_enraged {
            self.enrage(enemy);
        }
        
        // Use phase-specific abilities
        self.use_phase_abilities(enemy, player_position)?;
        
        // Spawn minions periodically
        if self.minion_spawn_timer > 15.0 {
            self.spawn_minions(enemy)?;
            self.minion_spawn_timer = 0.0;
        }
        
        Ok(())
    }
    
    fn on_damage_taken(&mut self, enemy: &mut Enemy, damage: f32, source_position: Vec3) {
        enemy.alert_level = AlertLevel::Combat;
        enemy.last_seen_target_position = Some(source_position);
        
        // Bosses never retreat
        if !matches!(enemy.ai_state, AIState::Attacking) {
            enemy.ai_state = AIState::Attacking;
        }
    }
    
    fn on_target_lost(&mut self, enemy: &mut Enemy) {
        // Bosses are persistent
        enemy.ai_state = AIState::Investigating;
    }
    
    fn can_see_target(&self, enemy: &Enemy, target_position: Vec3) -> bool {
        // Bosses have enhanced detection
        let distance = (target_position - enemy.transform.position).length();
        distance <= enemy.stats.detection_range * 1.5
    }
    
    fn get_desired_position(&self, enemy: &Enemy) -> Option<Vec3> {
        enemy.last_seen_target_position
    }
}

impl BossBehavior {
    fn transition_to_phase(&mut self, enemy: &mut Enemy, new_phase: u32) -> Result<(), JsValue> {
        self.current_phase = new_phase;
        
        match new_phase {
            2 => {
                // Phase 2: Increased damage and speed
                enemy.stats.damage *= 1.3;
                enemy.stats.speed *= 1.2;
                log::info!("Boss enters Phase 2!");
            },
            3 => {
                // Phase 3: Even more aggressive
                enemy.stats.damage *= 1.5;
                enemy.stats.attack_range *= 1.4;
                log::info!("Boss enters Phase 3!");
            },
            4 => {
                // Final phase: Desperate attacks
                enemy.stats.fire_rate = 2.0;
                log::info!("Boss enters Final Phase!");
            },
            _ => {}
        }
        
        Ok(())
    }
    
    fn enrage(&mut self, enemy: &mut Enemy) {
        self.is_enraged = true;
        enemy.stats.damage *= 2.0;
        enemy.stats.speed *= 1.5;
        
        // Reduce all cooldowns
        for cooldown in &mut self.ability_cooldowns {
            *cooldown *= 0.5;
        }
        
        log::info!("Boss becomes ENRAGED!");
    }
    
    fn use_phase_abilities(&mut self, enemy: &mut Enemy, player_position: Option<Vec3>) -> Result<(), JsValue> {
        if let Some(player_pos) = player_position {
            // Ability 1: Always available
            if self.ability_timers[0] >= self.ability_cooldowns[0] {
                self.ground_slam(enemy, player_pos)?;
                self.ability_timers[0] = 0.0;
            }
            
            // Ability 2: Phase 2+
            if self.current_phase >= 2 && self.ability_timers[1] >= self.ability_cooldowns[1] {
                self.energy_beam(enemy, player_pos)?;
                self.ability_timers[1] = 0.0;
            }
            
            // Ability 3: Phase 3+
            if self.current_phase >= 3 && self.ability_timers[2] >= self.ability_cooldowns[2] {
                self.area_bombardment(enemy, player_pos)?;
                self.ability_timers[2] = 0.0;
            }
        }
        
        Ok(())
    }
    
    fn ground_slam(&self, enemy: &mut Enemy, target_position: Vec3) -> Result<(), JsValue> {
        log::info!("Boss performs ground slam!");
        // Would create shockwave effect and area damage
        Ok(())
    }
    
    fn energy_beam(&self, enemy: &mut Enemy, target_position: Vec3) -> Result<(), JsValue> {
        log::info!("Boss fires energy beam!");
        // Would create beam projectile
        Ok(())
    }
    
    fn area_bombardment(&self, enemy: &mut Enemy, target_position: Vec3) -> Result<(), JsValue> {
        log::info!("Boss calls down bombardment!");
        // Would create multiple explosion areas
        Ok(())
    }
    
    fn spawn_minions(&self, enemy: &mut Enemy) -> Result<(), JsValue> {
        log::info!("Boss spawns minions!");
        // Would spawn additional enemies
        Ok(())
    }
}
