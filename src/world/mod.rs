//! Game world and level management
//! Author: MiniMax Agent

use crate::core::*;
use crate::combat::WeaponType;
use crate::enemies::*;
use crate::physics::PhysicsWorld;
use glam::{Vec3, Quat};
use wasm_bindgen::JsValue;
use std::collections::HashMap;

pub mod levels;
pub mod environment;
pub mod platforms;
pub mod objectives;

pub use levels::*;
pub use environment::*;
pub use platforms::*;
pub use objectives::*;

/// Main level structure
#[derive(Debug)]
pub struct Level {
    pub id: String,
    pub name: String,
    pub description: String,
    pub environment: Environment,
    pub platforms: Vec<Platform>,
    pub spawn_points: Vec<Vec3>,
    pub enemy_spawners: Vec<EnemySpawner>,
    pub objectives: Vec<Objective>,
    pub current_objective_index: usize,
    pub collectibles: Vec<Collectible>,
    pub checkpoints: Vec<Checkpoint>,
    pub world_bounds: WorldBounds,
    pub gravity: f32,
    pub ambient_lighting: AmbientLighting,
    pub weather: Option<Weather>,
    pub time_of_day: TimeOfDay,
    pub background_music: Option<String>,
    pub is_completed: bool,
    pub completion_time: f32,
    pub player_deaths: u32,
    pub secrets_found: u32,
    pub total_secrets: u32,
}

/// Environment configuration
#[derive(Debug, Clone)]
pub struct Environment {
    pub theme: EnvironmentTheme,
    pub skybox: String,
    pub fog_settings: FogSettings,
    pub lighting_settings: LightingSettings,
    pub particle_effects: Vec<ParticleEffect>,
    pub ambient_sounds: Vec<String>,
    pub hazards: Vec<EnvironmentalHazard>,
}

#[derive(Debug, Clone, Copy)]
pub enum EnvironmentTheme {
    Earth,
    Moon,
    Venus,
    Mars,
    EuropanCity,
    DerelictShip,
    VexConstruct,
    HiveTomb,
    CabalFortress,
}

/// Platform for platforming gameplay
#[derive(Debug, Clone)]
pub struct Platform {
    pub id: u32,
    pub position: Vec3,
    pub size: Vec3,
    pub rotation: Quat,
    pub platform_type: PlatformType,
    pub material: PlatformMaterial,
    pub is_active: bool,
    pub movement_path: Option<MovementPath>,
    pub trigger_conditions: Vec<TriggerCondition>,
    pub connected_platforms: Vec<u32>,
}

#[derive(Debug, Clone, Copy)]
pub enum PlatformType {
    Static,
    Moving,
    Rotating,
    Disappearing,
    ActivatedBySwitch,
    PressurePlate,
    JumpPad,
    GravityLift,
}

/// Objective system
#[derive(Debug, Clone)]
pub struct Objective {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub objective_type: ObjectiveType,
    pub target_position: Option<Vec3>,
    pub target_area: Option<TargetArea>,
    pub is_completed: bool,
    pub is_optional: bool,
    pub prerequisites: Vec<u32>, // Other objective IDs
    pub reward: Option<ObjectiveReward>,
    pub time_limit: Option<f32>,
    pub progress_current: u32,
    pub progress_required: u32,
}

#[derive(Debug, Clone)]
pub enum ObjectiveType {
    ReachLocation(Vec3),
    EliminateEnemies(EnemyType, u32),
    EliminateAllEnemies,
    CollectItems(String, u32),
    ActivateSwitch(u32),
    SurviveWaves(u32),
    EscortNPC(u32),
    DefendArea(Vec3, f32), // Position and radius
    Speedrun(f32), // Time limit
    NoDeaths,
    UseSpecificWeapon(WeaponType),
}

/// Collectible items in the level
#[derive(Debug, Clone)]
pub struct Collectible {
    pub id: u32,
    pub position: Vec3,
    pub collectible_type: CollectibleType,
    pub value: u32,
    pub is_collected: bool,
    pub respawn_time: Option<f32>,
    pub last_collected_time: f32,
    pub collection_effect: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub enum CollectibleType {
    HealthPack,
    AmmoPack(WeaponType),
    ArmorShard,
    Currency,
    SecretItem,
    KeyCard,
    PowerUp(PowerUpType),
}

#[derive(Debug, Clone, Copy)]
pub enum PowerUpType {
    DamageBoost,
    SpeedBoost,
    JumpBoost,
    Invulnerability,
    InfiniteAmmo,
    DoubleJump,
}

/// Checkpoint system for respawning
#[derive(Debug, Clone)]
pub struct Checkpoint {
    pub id: u32,
    pub position: Vec3,
    pub rotation: Quat,
    pub is_activated: bool,
    pub activation_radius: f32,
    pub heal_on_activation: bool,
    pub restore_ammo: bool,
    pub save_progress: bool,
}

/// World boundaries
#[derive(Debug, Clone)]
pub struct WorldBounds {
    pub min: Vec3,
    pub max: Vec3,
    pub kill_y: f32, // Y coordinate that kills player
}

/// Ambient lighting configuration
#[derive(Debug, Clone)]
pub struct AmbientLighting {
    pub color: [f32; 3],
    pub intensity: f32,
    pub directional_light: DirectionalLight,
    pub point_lights: Vec<PointLight>,
    pub spot_lights: Vec<SpotLight>,
}

#[derive(Debug, Clone)]
pub struct DirectionalLight {
    pub direction: Vec3,
    pub color: [f32; 3],
    pub intensity: f32,
    pub cast_shadows: bool,
}

#[derive(Debug, Clone)]
pub struct PointLight {
    pub position: Vec3,
    pub color: [f32; 3],
    pub intensity: f32,
    pub range: f32,
    pub attenuation: f32,
}

#[derive(Debug, Clone)]
pub struct SpotLight {
    pub position: Vec3,
    pub direction: Vec3,
    pub color: [f32; 3],
    pub intensity: f32,
    pub range: f32,
    pub inner_cone_angle: f32,
    pub outer_cone_angle: f32,
}

/// Weather system
#[derive(Debug, Clone)]
pub struct Weather {
    pub weather_type: WeatherType,
    pub intensity: f32,
    pub wind_direction: Vec3,
    pub wind_strength: f32,
    pub visibility: f32,
    pub particle_density: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum WeatherType {
    Clear,
    Rain,
    Snow,
    Storm,
    Fog,
    Sandstorm,
    AcidRain,
}

/// Time of day system
#[derive(Debug, Clone)]
pub struct TimeOfDay {
    pub hour: f32, // 0.0 to 24.0
    pub day_cycle_speed: f32,
    pub is_dynamic: bool,
    pub sun_position: Vec3,
    pub moon_position: Vec3,
    pub ambient_color_day: [f32; 3],
    pub ambient_color_night: [f32; 3],
}

impl Level {
    pub fn new(id: String, name: String) -> Self {
        Self {
            id,
            name,
            description: String::new(),
            environment: Environment::default(),
            platforms: Vec::new(),
            spawn_points: Vec::new(),
            enemy_spawners: Vec::new(),
            objectives: Vec::new(),
            current_objective_index: 0,
            collectibles: Vec::new(),
            checkpoints: Vec::new(),
            world_bounds: WorldBounds {
                min: Vec3::new(-100.0, -10.0, -100.0),
                max: Vec3::new(100.0, 50.0, 100.0),
                kill_y: -20.0,
            },
            gravity: -25.0,
            ambient_lighting: AmbientLighting::default(),
            weather: None,
            time_of_day: TimeOfDay::default(),
            background_music: None,
            is_completed: false,
            completion_time: 0.0,
            player_deaths: 0,
            secrets_found: 0,
            total_secrets: 0,
        }
    }
    
    pub fn create_first_level() -> Self {
        let mut level = Level::new(
            "level_01".to_string(),
            "The Cosmodrome".to_string(),
        );
        
        level.description = "An ancient spaceport on Earth, now overrun by Fallen enemies. Your first mission begins here.".to_string();
        level.environment.theme = EnvironmentTheme::Earth;
        
        // Add spawn points
        level.spawn_points = vec![
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(-10.0, 2.0, 5.0),
            Vec3::new(10.0, 2.0, -5.0),
        ];
        
        // Create platforms
        level.add_platform(Platform {
            id: 1,
            position: Vec3::new(0.0, 0.0, 0.0),
            size: Vec3::new(20.0, 1.0, 20.0),
            rotation: Quat::IDENTITY,
            platform_type: PlatformType::Static,
            material: PlatformMaterial::Metal,
            is_active: true,
            movement_path: None,
            trigger_conditions: Vec::new(),
            connected_platforms: Vec::new(),
        });
        
        // Add moving platform
        level.add_platform(Platform {
            id: 2,
            position: Vec3::new(15.0, 5.0, 0.0),
            size: Vec3::new(8.0, 1.0, 8.0),
            rotation: Quat::IDENTITY,
            platform_type: PlatformType::Moving,
            material: PlatformMaterial::Energy,
            is_active: true,
            movement_path: Some(MovementPath {
                points: vec![
                    Vec3::new(15.0, 5.0, 0.0),
                    Vec3::new(25.0, 10.0, 0.0),
                    Vec3::new(15.0, 5.0, 0.0),
                ],
                current_point: 0,
                speed: 5.0,
                loop_mode: LoopMode::PingPong,
                wait_time: 2.0,
                current_wait: 0.0,
            }),
            trigger_conditions: Vec::new(),
            connected_platforms: Vec::new(),
        });
        
        // Add enemy spawners
        let fallen_spawner = EnemySpawner {
            spawn_position: Vec3::new(-15.0, 2.0, 10.0),
            spawn_radius: 5.0,
            spawn_table: SpawnTable::create_fallen_table(),
            spawn_interval: 15.0,
            last_spawn_time: 0.0,
            max_concurrent_enemies: 3,
            current_enemy_count: 0,
            is_active: true,
            activation_range: 30.0,
            deactivation_range: 60.0,
            spawn_on_activation: true,
            faction_preference: Some(EnemyFaction::Fallen),
            difficulty_scaling: true,
            wave_spawning: false,
            wave_config: None,
        };
        
        level.enemy_spawners.push(fallen_spawner);
        
        // Add objectives
        level.add_objective(Objective {
            id: 1,
            title: "Eliminate Fallen Forces".to_string(),
            description: "Clear the area of all Fallen enemies".to_string(),
            objective_type: ObjectiveType::EliminateAllEnemies,
            target_position: None,
            target_area: None,
            is_completed: false,
            is_optional: false,
            prerequisites: Vec::new(),
            reward: Some(ObjectiveReward::Experience(100)),
            time_limit: None,
            progress_current: 0,
            progress_required: 1,
        });
        
        level.add_objective(Objective {
            id: 2,
            title: "Reach the Exit".to_string(),
            description: "Navigate to the extraction point".to_string(),
            objective_type: ObjectiveType::ReachLocation(Vec3::new(30.0, 15.0, 0.0)),
            target_position: Some(Vec3::new(30.0, 15.0, 0.0)),
            target_area: Some(TargetArea {
                center: Vec3::new(30.0, 15.0, 0.0),
                radius: 3.0,
                height: 5.0,
            }),
            is_completed: false,
            is_optional: false,
            prerequisites: vec![1],
            reward: Some(ObjectiveReward::LevelComplete),
            time_limit: None,
            progress_current: 0,
            progress_required: 1,
        });
        
        // Add collectibles
        level.add_collectible(Collectible {
            id: 1,
            position: Vec3::new(5.0, 3.0, 5.0),
            collectible_type: CollectibleType::HealthPack,
            value: 50,
            is_collected: false,
            respawn_time: None,
            last_collected_time: 0.0,
            collection_effect: Some("health_pickup".to_string()),
        });
        
        level.add_collectible(Collectible {
            id: 2,
            position: Vec3::new(-5.0, 3.0, -5.0),
            collectible_type: CollectibleType::AmmoPack(WeaponType::AutoRifle),
            value: 60,
            is_collected: false,
            respawn_time: Some(30.0),
            last_collected_time: 0.0,
            collection_effect: Some("ammo_pickup".to_string()),
        });
        
        // Add checkpoint
        level.add_checkpoint(Checkpoint {
            id: 1,
            position: Vec3::new(0.0, 2.0, 0.0),
            rotation: Quat::IDENTITY,
            is_activated: true, // Starting checkpoint
            activation_radius: 2.0,
            heal_on_activation: true,
            restore_ammo: false,
            save_progress: true,
        });
        
        // Set environment
        level.environment = Environment {
            theme: EnvironmentTheme::Earth,
            skybox: "earth_cloudy".to_string(),
            fog_settings: FogSettings {
                enabled: true,
                color: [0.7, 0.8, 0.9],
                density: 0.01,
                start_distance: 20.0,
                end_distance: 100.0,
            },
            lighting_settings: LightingSettings {
                global_illumination: true,
                shadow_quality: ShadowQuality::High,
                ambient_occlusion: true,
                bloom: true,
                exposure: 1.0,
            },
            particle_effects: vec![
                ParticleEffect {
                    effect_type: ParticleEffectType::Dust,
                    position: Vec3::new(0.0, 10.0, 0.0),
                    intensity: 0.3,
                    radius: 50.0,
                    is_active: true,
                }
            ],
            ambient_sounds: vec![
                "wind_distant".to_string(),
                "metal_creaking".to_string(),
            ],
            hazards: Vec::new(),
        };
        
        level.total_secrets = 2; // Hidden collectibles
        level
    }
    
    pub fn update(&mut self, delta_time: f32, physics: &mut PhysicsWorld) -> Result<(), JsValue> {
        // Update time of day
        if self.time_of_day.is_dynamic {
            self.time_of_day.hour += self.time_of_day.day_cycle_speed * delta_time;
            if self.time_of_day.hour >= 24.0 {
                self.time_of_day.hour = 0.0;
            }
        }
        
        // Update platforms
        for platform in &mut self.platforms {
            platform.update(delta_time);
        }
        
        // Update collectibles
        for collectible in &mut self.collectibles {
            // collectible.update(delta_time); // TODO: implement update method
        }
        
        // Update objectives
        self.update_objectives();
        
        // Check level completion
        if !self.is_completed {
            self.check_completion();
        }
        
        Ok(())
    }
    
    fn update_objectives(&mut self) {
        if self.current_objective_index >= self.objectives.len() {
            return;
        }
        
        let current_objective_index = self.current_objective_index;
        let current_objective = &mut self.objectives[current_objective_index];
        
        // Check if current objective is completed
        if current_objective.is_completed {
            // Move to next objective
            self.current_objective_index += 1;
            
            // Apply reward
            if let Some(reward) = current_objective.reward.clone() {
                self.apply_objective_reward(&reward);
            }
        }
    }
    
    fn apply_objective_reward(&mut self, reward: &ObjectiveReward) {
        match reward {
            ObjectiveReward::Experience(exp) => {
                log::info!("Gained {} experience", exp);
            },
            ObjectiveReward::Currency(amount) => {
                log::info!("Gained {} currency", amount);
            },
            ObjectiveReward::Weapon(weapon_type) => {
                log::info!("Unlocked weapon: {:?}", weapon_type);
            },
            ObjectiveReward::LevelComplete => {
                log::info!("Level completed!");
            },
        }
    }
    
    fn check_completion(&mut self) {
        // Check if all non-optional objectives are completed
        let all_completed = self.objectives
            .iter()
            .filter(|obj| !obj.is_optional)
            .all(|obj| obj.is_completed);
        
        if all_completed {
            self.is_completed = true;
            log::info!("Level '{}' completed!", self.name);
        }
    }
    
    pub fn add_platform(&mut self, platform: Platform) {
        self.platforms.push(platform);
    }
    
    pub fn add_objective(&mut self, objective: Objective) {
        self.objectives.push(objective);
    }
    
    pub fn add_collectible(&mut self, collectible: Collectible) {
        self.collectibles.push(collectible);
    }
    
    pub fn add_checkpoint(&mut self, checkpoint: Checkpoint) {
        self.checkpoints.push(checkpoint);
    }
    
    pub fn get_current_objective(&self) -> Option<&Objective> {
        self.objectives.get(self.current_objective_index)
    }
    
    pub fn collect_item(&mut self, collectible_id: u32) -> bool {
        if let Some(collectible) = self.collectibles.iter_mut().find(|c| c.id == collectible_id) {
            if !collectible.is_collected {
                collectible.is_collected = true;
                collectible.last_collected_time = 0.0; // Would use game time
                
                if matches!(collectible.collectible_type, CollectibleType::SecretItem) {
                    self.secrets_found += 1;
                }
                
                return true;
            }
        }
        false
    }
    
    pub fn activate_checkpoint(&mut self, checkpoint_id: u32) -> bool {
        if let Some(checkpoint) = self.checkpoints.iter_mut().find(|c| c.id == checkpoint_id) {
            if !checkpoint.is_activated {
                checkpoint.is_activated = true;
                log::info!("Checkpoint {} activated", checkpoint_id);
                return true;
            }
        }
        false
    }
    
    pub fn is_position_in_bounds(&self, position: Vec3) -> bool {
        position.x >= self.world_bounds.min.x && position.x <= self.world_bounds.max.x &&
        position.y >= self.world_bounds.min.y && position.y <= self.world_bounds.max.y &&
        position.z >= self.world_bounds.min.z && position.z <= self.world_bounds.max.z
    }
    
    pub fn is_position_deadly(&self, position: Vec3) -> bool {
        position.y <= self.world_bounds.kill_y || !self.is_position_in_bounds(position)
    }
    
    pub fn get_nearest_checkpoint(&self, position: Vec3) -> Option<&Checkpoint> {
        self.checkpoints
            .iter()
            .filter(|c| c.is_activated)
            .min_by(|a, b| {
                let dist_a = (a.position - position).length();
                let dist_b = (b.position - position).length();
                dist_a.partial_cmp(&dist_b).unwrap()
            })
    }
    
    pub fn reset(&mut self) {
        self.is_completed = false;
        self.completion_time = 0.0;
        self.player_deaths = 0;
        self.secrets_found = 0;
        self.current_objective_index = 0;
        
        // Reset objectives
        for objective in &mut self.objectives {
            objective.is_completed = false;
            objective.progress_current = 0;
        }
        
        // Reset collectibles
        for collectible in &mut self.collectibles {
            collectible.is_collected = false;
            collectible.last_collected_time = 0.0;
        }
        
        // Reset checkpoints (except starting ones)
        for checkpoint in &mut self.checkpoints {
            if checkpoint.id != 1 { // Don't reset starting checkpoint
                checkpoint.is_activated = false;
            }
        }
        
        // Reset platforms
        for platform in &mut self.platforms {
            platform.is_active = true;
            if let Some(ref mut path) = platform.movement_path {
                path.current_point = 0;
                path.current_wait = 0.0;
            }
        }
    }
}

// Additional helper structures
#[derive(Debug, Clone)]
pub struct TargetArea {
    pub center: Vec3,
    pub radius: f32,
    pub height: f32,
}

#[derive(Debug, Clone)]
pub enum ObjectiveReward {
    Experience(u32),
    Currency(u32),
    Weapon(WeaponType),
    LevelComplete,
}

#[derive(Debug, Clone)]
pub struct FogSettings {
    pub enabled: bool,
    pub color: [f32; 3],
    pub density: f32,
    pub start_distance: f32,
    pub end_distance: f32,
}

#[derive(Debug, Clone)]
pub struct LightingSettings {
    pub global_illumination: bool,
    pub shadow_quality: ShadowQuality,
    pub ambient_occlusion: bool,
    pub bloom: bool,
    pub exposure: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum ShadowQuality {
    Off,
    Low,
    Medium,
    High,
    Ultra,
}

#[derive(Debug, Clone)]
pub struct ParticleEffect {
    pub effect_type: ParticleEffectType,
    pub position: Vec3,
    pub intensity: f32,
    pub radius: f32,
    pub is_active: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum ParticleEffectType {
    Dust,
    Rain,
    Snow,
    Sparks,
    Smoke,
    Energy,
}

// Default implementations
impl Default for Environment {
    fn default() -> Self {
        Self {
            theme: EnvironmentTheme::Earth,
            skybox: "default".to_string(),
            fog_settings: FogSettings {
                enabled: false,
                color: [0.5, 0.5, 0.5],
                density: 0.01,
                start_distance: 10.0,
                end_distance: 100.0,
            },
            lighting_settings: LightingSettings {
                global_illumination: true,
                shadow_quality: ShadowQuality::Medium,
                ambient_occlusion: false,
                bloom: false,
                exposure: 1.0,
            },
            particle_effects: Vec::new(),
            ambient_sounds: Vec::new(),
            hazards: Vec::new(),
        }
    }
}

impl Default for AmbientLighting {
    fn default() -> Self {
        Self {
            color: [1.0, 1.0, 1.0],
            intensity: 0.3,
            directional_light: DirectionalLight {
                direction: Vec3::new(-0.3, -0.7, -0.6).normalize(),
                color: [1.0, 0.95, 0.8],
                intensity: 1.0,
                cast_shadows: true,
            },
            point_lights: Vec::new(),
            spot_lights: Vec::new(),
        }
    }
}

impl Default for TimeOfDay {
    fn default() -> Self {
        Self {
            hour: 12.0, // Noon
            day_cycle_speed: 0.0, // Static by default
            is_dynamic: false,
            sun_position: Vec3::new(0.0, 1.0, 0.3).normalize(),
            moon_position: Vec3::new(0.0, -1.0, -0.3).normalize(),
            ambient_color_day: [0.8, 0.9, 1.0],
            ambient_color_night: [0.2, 0.3, 0.5],
        }
    }
}
