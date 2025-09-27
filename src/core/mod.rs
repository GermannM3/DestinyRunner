//! Core game systems and state management
//! Author: MiniMax Agent

use serde::{Deserialize, Serialize};
use glam::{Vec3, Quat};
use std::collections::HashMap;
// use kengaai_core::Engine;
use wasm_bindgen::JsValue;

pub mod game_state;
pub mod components;
pub mod systems;
pub mod math;

pub use game_state::*;
pub use components::*;
pub use systems::*;
pub use math::*;

/// Core game configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameConfig {
    pub window_width: u32,
    pub window_height: u32,
    pub target_fps: f32,
    pub max_enemies: usize,
    pub physics_timestep: f32,
    pub audio_master_volume: f32,
    pub graphics_quality: GraphicsQuality,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            window_width: 1920,
            window_height: 1080,
            target_fps: 60.0,
            max_enemies: 50,
            physics_timestep: 1.0 / 60.0,
            audio_master_volume: 0.8,
            graphics_quality: GraphicsQuality::High,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GraphicsQuality {
    Low,
    Medium,
    High,
    Ultra,
}

/// Transform component for entity positioning
#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
}

impl Transform {
    pub fn new(position: Vec3, rotation: Quat, scale: Vec3) -> Self {
        Self { position, rotation, scale }
    }
    
    pub fn translation(position: Vec3) -> Self {
        Self {
            position,
            ..Default::default()
        }
    }
    
    pub fn forward(&self) -> Vec3 {
        self.rotation * Vec3::NEG_Z
    }
    
    pub fn right(&self) -> Vec3 {
        self.rotation * Vec3::X
    }
    
    pub fn up(&self) -> Vec3 {
        self.rotation * Vec3::Y
    }
}

/// Entity ID type
pub type EntityId = u64;

/// Entity component system
#[derive(Debug, Default)]
pub struct EntityManager {
    next_id: EntityId,
    entities: HashMap<EntityId, Entity>,
}

#[derive(Debug)]
pub struct Entity {
    pub id: EntityId,
    pub name: String,
    pub active: bool,
    pub transform: Transform,
    pub components: HashMap<String, Box<dyn std::any::Any>>,
}

impl EntityManager {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            entities: HashMap::new(),
        }
    }
    
    pub fn create_entity(&mut self, name: &str) -> EntityId {
        let id = self.next_id;
        self.next_id += 1;
        
        let entity = Entity {
            id,
            name: name.to_string(),
            active: true,
            transform: Transform::default(),
            components: HashMap::new(),
        };
        
        self.entities.insert(id, entity);
        id
    }
    
    pub fn get_entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id)
    }
    
    pub fn get_entity_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.get_mut(&id)
    }
    
    pub fn destroy_entity(&mut self, id: EntityId) {
        self.entities.remove(&id);
    }
    
    pub fn get_all_entities(&self) -> &HashMap<EntityId, Entity> {
        &self.entities
    }
}

/// Game time management
#[derive(Debug, Clone, Copy)]
pub struct GameTime {
    pub total_time: f32,
    pub delta_time: f32,
    pub frame_count: u64,
    pub fps: f32,
}

impl Default for GameTime {
    fn default() -> Self {
        Self {
            total_time: 0.0,
            delta_time: 0.0,
            frame_count: 0,
            fps: 0.0,
        }
    }
}

impl GameTime {
    pub fn update(&mut self, delta_time: f32) {
        self.delta_time = delta_time;
        self.total_time += delta_time;
        self.frame_count += 1;
        
        if delta_time > 0.0 {
            self.fps = 1.0 / delta_time;
        }
    }
}

/// Simple color representation
#[derive(Debug, Clone, Copy)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const WHITE: Color = Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
    pub const BLACK: Color = Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    pub const RED: Color = Color { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
    pub const GREEN: Color = Color { r: 0.0, g: 1.0, b: 0.0, a: 1.0 };
    pub const BLUE: Color = Color { r: 0.0, g: 0.0, b: 1.0, a: 1.0 };
    pub const YELLOW: Color = Color { r: 1.0, g: 1.0, b: 0.0, a: 1.0 };
    pub const CYAN: Color = Color { r: 0.0, g: 1.0, b: 1.0, a: 1.0 };
    pub const MAGENTA: Color = Color { r: 1.0, g: 0.0, b: 1.0, a: 1.0 };
}

impl Into<[f32; 4]> for Color {
    fn into(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

/// Resource management
#[derive(Debug, Default)]
pub struct ResourceManager {
    pub models: HashMap<String, u32>, // Model handle
    pub textures: HashMap<String, u32>, // Texture handle
    pub audio: HashMap<String, u32>, // Audio handle
    pub shaders: HashMap<String, u32>, // Shader handle
    pub materials: HashMap<String, MaterialAsset>,
}

impl ResourceManager {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn add_model(&mut self, name: &str, handle: u32) {
        self.models.insert(name.to_string(), handle);
    }
    
    pub fn get_model(&self, name: &str) -> Option<u32> {
        self.models.get(name).copied()
    }
    
    pub fn add_texture(&mut self, name: &str, handle: u32) {
        self.textures.insert(name.to_string(), handle);
    }
    
    pub fn get_texture(&self, name: &str) -> Option<u32> {
        self.textures.get(name).copied()
    }
    
    pub async fn load_material(&mut self, path: &str) -> Result<(), JsValue> {
        log::info!("Loading material: {}", path);
        
        let material_data = ResourceManager::load_text_file(path).await?;
        let material_def: MaterialDefinition = serde_json::from_str(&material_data)
            .map_err(|e| JsValue::from_str(&format!("Failed to parse material: {}", e)))?;
        
        let mut properties = HashMap::new();
        for (key, value) in material_def.properties {
            properties.insert(key, value);
        }
        
        let material_asset = MaterialAsset {
            name: material_def.name.clone(),
            shader: material_def.shader,
            properties,
            textures: material_def.textures,
        };
        
        // Register material with engine (assuming engine has such a method)
        // let material_handle = engine.create_material(...)?; // TODO: Implement engine.create_material
        
        self.materials.insert(material_def.name.clone(), material_asset);
        Ok(())
    }
    
    async fn load_text_file(path: &str) -> Result<String, JsValue> {
        // TODO: Implement proper file loading when wasm_bindgen_futures is available
        Ok(format!("Placeholder for {}", path))
    }
}

#[derive(Debug, Clone)]
pub struct MaterialAsset {
    pub name: String,
    pub shader: String,
    pub properties: HashMap<String, MaterialProperty>,
    pub textures: HashMap<String, String>, // slot -> texture name
}

#[derive(serde::Deserialize, Debug, Clone)]
pub enum MaterialProperty {
    Float(f32),
    Vector2([f32; 2]),
    Vector3([f32; 3]),
    Vector4([f32; 4]),
    Color([f32; 4]),
    Integer(i32),
    Boolean(bool),
}

#[derive(serde::Deserialize, Debug)]
pub struct MaterialDefinition {
    pub name: String,
    pub shader: String,
    pub properties: HashMap<String, MaterialProperty>,
    pub textures: HashMap<String, String>,
}
