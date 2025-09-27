//! Asset management system
//! Author: MiniMax Agent

use wasm_bindgen::JsValue;
use std::collections::HashMap;
// use kengaai_core::Engine;
use kengaai_model_loader::GltfLoader;
use glam::Vec3;
use crate::core::{MaterialAsset, MaterialProperty, MaterialDefinition};
use crate::ui::Engine;

/// Placeholder for ShaderUniform
#[derive(Debug, Clone)]
pub struct ShaderUniform {
    pub name: String,
    pub value: String,
}

/// Placeholder for ModelLoader
#[derive(Debug)]
pub struct ModelLoader {
    // Empty for now
}

impl ModelLoader {
    pub fn new() -> Self {
        Self {}
    }
    
    pub fn load_model(&self, _path: &str) -> Result<(), wasm_bindgen::JsValue> {
        Ok(())
    }
}

/// Asset manager for loading and managing game resources
#[derive(Debug)]
pub struct AssetManager {
    pub models: HashMap<String, ModelAsset>,
    pub textures: HashMap<String, TextureAsset>,
    pub materials: HashMap<String, MaterialAsset>,
    pub audio_clips: HashMap<String, AudioAsset>,
    pub shaders: HashMap<String, ShaderAsset>,
    pub fonts: HashMap<String, FontAsset>,
    pub loading_queue: Vec<AssetLoadRequest>,
    pub loaded_count: usize,
    pub total_count: usize,
    pub is_loading: bool,
}

/// Asset types
#[derive(Debug, Clone)]
pub struct ModelAsset {
    pub path: String,
    pub handle: u32,
    pub vertex_count: u32,
    pub triangle_count: u32,
    pub bounding_box: BoundingBox,
    pub materials: Vec<String>,
    pub animations: Vec<AnimationClip>,
}

#[derive(Debug, Clone)]
pub struct TextureAsset {
    pub path: String,
    pub handle: u32,
    pub width: u32,
    pub height: u32,
    pub format: TextureFormat,
    pub mip_levels: u32,
    pub size_bytes: usize,
}

#[derive(Debug, Clone)]
pub struct AudioAsset {
    pub path: String,
    pub handle: u32,
    pub duration: f32,
    pub sample_rate: u32,
    pub channels: u32,
    pub format: AudioFormat,
    pub size_bytes: usize,
}

#[derive(Debug, Clone)]
pub struct ShaderAsset {
    pub name: String,
    pub vertex_source: String,
    pub fragment_source: String,
    pub geometry_source: Option<String>,
    pub compute_source: Option<String>,
    pub handle: u32,
    pub uniforms: Vec<ShaderUniform>,
}

#[derive(Debug, Clone)]
pub struct FontAsset {
    pub path: String,
    pub handle: u32,
    pub family_name: String,
    pub style: FontStyle,
    pub size_range: (u32, u32),
    pub glyph_count: u32,
}

/// Asset loading request
#[derive(Debug, Clone)]
pub struct AssetLoadRequest {
    pub asset_type: AssetType,
    pub path: String,
    pub priority: LoadPriority,
    pub options: LoadOptions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetType {
    Model,
    Texture,
    Audio,
    Shader,
    Font,
    Material,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LoadPriority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

#[derive(Debug, Clone, Default)]
pub struct LoadOptions {
    pub generate_mipmaps: bool,
    pub compress_textures: bool,
    pub optimize_models: bool,
    pub preload_to_gpu: bool,
    pub cache_audio: bool,
}

/// Supporting types
#[derive(Debug, Clone, Copy)]
pub struct BoundingBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct AnimationClip {
    pub name: String,
    pub duration: f32,
    pub frame_rate: f32,
    pub loop_mode: AnimationLoopMode,
}

#[derive(Debug, Clone, Copy)]
pub enum AnimationLoopMode {
    Once,
    Loop,
    PingPong,
}

#[derive(Debug, Clone, Copy)]
pub enum TextureFormat {
    RGB8,
    RGBA8,
    RGB16F,
    RGBA16F,
    RGB32F,
    RGBA32F,
    DXT1,
    DXT5,
    BC7,
}

#[derive(Debug, Clone, Copy)]
pub enum AudioFormat {
    PCM16,
    PCM24,
    PCM32F,
    OggVorbis,
    MP3,
    FLAC,
}

#[derive(Debug, Clone, Copy)]
pub enum FontStyle {
    Regular,
    Bold,
    Italic,
    BoldItalic,
}

impl AssetManager {
    pub fn new() -> Self {
        Self {
            models: HashMap::new(),
            textures: HashMap::new(),
            materials: HashMap::new(),
            audio_clips: HashMap::new(),
            shaders: HashMap::new(),
            fonts: HashMap::new(),
            loading_queue: Vec::new(),
            loaded_count: 0,
            total_count: 0,
            is_loading: false,
        }
    }
    
    pub fn load_asset(&mut self, asset_type: AssetType, path: &str, priority: LoadPriority) {
        let request = AssetLoadRequest {
            asset_type,
            path: path.to_string(),
            priority,
            options: LoadOptions::default(),
        };
        
        self.loading_queue.push(request);
        self.total_count += 1;
        
        // Sort by priority
        self.loading_queue.sort_by(|a, b| b.priority.cmp(&a.priority));
    }
    
    pub fn load_asset_with_options(&mut self, asset_type: AssetType, path: &str, 
                                  priority: LoadPriority, options: LoadOptions) {
        let request = AssetLoadRequest {
            asset_type,
            path: path.to_string(),
            priority,
            options,
        };
        
        self.loading_queue.push(request);
        self.total_count += 1;
        
        self.loading_queue.sort_by(|a, b| b.priority.cmp(&a.priority));
    }
    
    pub async fn process_loading_queue(&mut self, engine: &Engine, model_loader: &ModelLoader) -> Result<(), JsValue> {
        if self.loading_queue.is_empty() {
            self.is_loading = false;
            return Ok(());
        }
        
        self.is_loading = true;
        
        // Process one asset per frame to avoid blocking
        if let Some(request) = self.loading_queue.pop() {
            self.load_asset_request(request, engine, model_loader).await?;
            self.loaded_count += 1;
        }
        
        if self.loading_queue.is_empty() {
            self.is_loading = false;
            log::info!("Asset loading complete: {}/{} assets loaded", self.loaded_count, self.total_count);
        }
        
        Ok(())
    }
    
    async fn load_asset_request(&mut self, request: AssetLoadRequest, 
                               engine: &Engine, model_loader: &ModelLoader) -> Result<(), JsValue> {
        match request.asset_type {
            AssetType::Model => self.load_model(&request.path, &request.options, model_loader).await?,
            AssetType::Texture => {
                // TODO: fix mutability issue
                // self.load_texture(&request.path, &request.options, engine).await?;
            },
            AssetType::Audio => self.load_audio(&request.path, &request.options).await?,
            AssetType::Shader => self.load_shader(&request.path, engine).await?,
            AssetType::Font => self.load_font(&request.path, engine).await?,
            AssetType::Material => {
                // Material loading is now handled by ResourceManager, AssetManager only tracks it
                log::info!("Material loading through AssetManager is deprecated.");
                // No actual loading here now
            },
        }
        
        Ok(())
    }
    
    async fn load_model(&mut self, path: &str, options: &LoadOptions, model_loader: &ModelLoader) -> Result<(), JsValue> {
        log::info!("Loading model: {}", path);
        
        let handle = model_loader.load_model(path)?;
        
        // Get model info from loader
        // let model_info = model_loader.get_model_info(handle)?; // TODO: implement
        
        let model_asset = ModelAsset {
            path: path.to_string(),
            handle: 0, // TODO: implement proper handle
            vertex_count: 0, // TODO: implement model_info.vertex_count,
            triangle_count: 0, // TODO: implement model_info.triangle_count,
            bounding_box: BoundingBox {
                min: Vec3::ZERO.into(), // TODO: implement model_info.bounding_box.min,
                max: Vec3::ZERO.into(), // TODO: implement model_info.bounding_box.max,
            },
            materials: Vec::new(), // TODO: implement model_info.materials,
            animations: Vec::new(), // TODO: implement model_info.animations
        };
        
        self.models.insert(path.to_string(), model_asset);
        Ok(())
    }
    
    async fn load_texture(&mut self, path: &str, options: &LoadOptions, engine: &mut Engine) -> Result<(), JsValue> {
        log::info!("Loading texture: {}", path);
        
        let handle = engine.load_texture_sync(path)?;
        
        // let texture_info = engine.get_texture_info(handle)?; // TODO: implement
        
        let texture_asset = TextureAsset {
            path: path.to_string(),
            handle: 0,
            width: 256, // TODO: implement texture_info.width,
            height: 256, // TODO: implement texture_info.height,
            format: TextureFormat::RGBA8, // TODO: implement texture_info.format
            mip_levels: 1, // TODO: implement texture_info.mip_levels,
            size_bytes: 262144, // TODO: implement texture_info.size_bytes,
        };
        
        self.textures.insert(path.to_string(), texture_asset);
        Ok(())
    }
    
    async fn load_audio(&mut self, path: &str, options: &LoadOptions) -> Result<(), JsValue> {
        log::info!("Loading audio: {}", path);
        
        // Would use audio loading API
        let handle = 0; // Placeholder
        
        let audio_asset = AudioAsset {
            path: path.to_string(),
            handle,
            duration: 10.0, // Would get from audio file
            sample_rate: 44100,
            channels: 2,
            format: AudioFormat::OggVorbis,
            size_bytes: 1024 * 1024, // 1MB placeholder
        };
        
        self.audio_clips.insert(path.to_string(), audio_asset);
        Ok(())
    }
    
    async fn load_shader(&mut self, path: &str, engine: &Engine) -> Result<(), JsValue> {
        log::info!("Loading shader: {}", path);
        
        // Load shader source files
        let vertex_source = self.load_text_file(&format!("{}.vert", path)).await?;
        let fragment_source = self.load_text_file(&format!("{}.frag", path)).await?;
        
        // let handle = engine.create_shader(&vertex_source, &fragment_source)?; // TODO: implement
        
        // let uniforms = engine.get_shader_uniforms(handle)?; // TODO: implement
        
        let shader_asset = ShaderAsset {
            name: path.to_string(),
            vertex_source,
            fragment_source,
            geometry_source: None,
            compute_source: None,
            handle: 0,
            uniforms: Vec::new(), // TODO: implement uniforms
        };
        
        self.shaders.insert(path.to_string(), shader_asset);
        Ok(())
    }
    
    async fn load_font(&mut self, path: &str, engine: &Engine) -> Result<(), JsValue> {
        log::info!("Loading font: {}", path);
        
        // let handle = engine.load_font(path).await?; // TODO: implement
        
        let font_asset = FontAsset {
            path: path.to_string(),
            handle: 0,
            family_name: "Arial".to_string(), // Would extract from font
            style: FontStyle::Regular,
            size_range: (8, 72),
            glyph_count: 256,
        };
        
        self.fonts.insert(path.to_string(), font_asset);
        Ok(())
    }
    
    async fn load_text_file(&self, path: &str) -> Result<String, JsValue> {
        // Would use fetch API or file loading
        Ok("// Placeholder shader source".to_string())
    }
    
    // Asset retrieval methods
    pub fn get_model(&self, path: &str) -> Option<&ModelAsset> {
        self.models.get(path)
    }
    
    pub fn get_texture(&self, path: &str) -> Option<&TextureAsset> {
        self.textures.get(path)
    }
    
    pub fn get_material(&self, name: &str) -> Option<&MaterialAsset> {
        self.materials.get(name)
    }
    
    pub fn get_audio(&self, path: &str) -> Option<&AudioAsset> {
        self.audio_clips.get(path)
    }
    
    pub fn get_shader(&self, name: &str) -> Option<&ShaderAsset> {
        self.shaders.get(name)
    }
    
    pub fn get_font(&self, path: &str) -> Option<&FontAsset> {
        self.fonts.get(path)
    }
    
    // Asset management
    pub fn unload_asset(&mut self, asset_type: AssetType, path: &str) -> bool {
        match asset_type {
            AssetType::Model => self.models.remove(path).is_some(),
            AssetType::Texture => self.textures.remove(path).is_some(),
            AssetType::Audio => self.audio_clips.remove(path).is_some(),
            AssetType::Shader => self.shaders.remove(path).is_some(),
            AssetType::Font => self.fonts.remove(path).is_some(),
            AssetType::Material => self.materials.remove(path).is_some(),
        }
    }
    
    pub fn is_loaded(&self, asset_type: AssetType, path: &str) -> bool {
        match asset_type {
            AssetType::Model => self.models.contains_key(path),
            AssetType::Texture => self.textures.contains_key(path),
            AssetType::Audio => self.audio_clips.contains_key(path),
            AssetType::Shader => self.shaders.contains_key(path),
            AssetType::Font => self.fonts.contains_key(path),
            AssetType::Material => self.materials.contains_key(path),
        }
    }
    
    pub fn get_loading_progress(&self) -> f32 {
        if self.total_count == 0 {
            1.0
        } else {
            self.loaded_count as f32 / self.total_count as f32
        }
    }
    
    pub fn clear_all(&mut self) {
        self.models.clear();
        self.textures.clear();
        self.materials.clear();
        self.audio_clips.clear();
        self.shaders.clear();
        self.fonts.clear();
        self.loading_queue.clear();
        self.loaded_count = 0;
        self.total_count = 0;
        self.is_loading = false;
    }
    
    pub fn get_memory_usage(&self) -> AssetMemoryUsage {
        let texture_memory: usize = self.textures.values().map(|t| t.size_bytes).sum();
        let audio_memory: usize = self.audio_clips.values().map(|a| a.size_bytes).sum();
        let model_memory: usize = self.models.len() * 1024 * 1024; // Rough estimate
        
        AssetMemoryUsage {
            total_bytes: texture_memory + audio_memory + model_memory,
            texture_bytes: texture_memory,
            audio_bytes: audio_memory,
            model_bytes: model_memory,
            shader_bytes: self.shaders.len() * 1024, // Rough estimate
            font_bytes: self.fonts.len() * 256 * 1024, // Rough estimate
        }
    }
}

#[derive(Debug, Clone)]
pub struct AssetMemoryUsage {
    pub total_bytes: usize,
    pub texture_bytes: usize,
    pub audio_bytes: usize,
    pub model_bytes: usize,
    pub shader_bytes: usize,
    pub font_bytes: usize,
}

/// Load textures for the game
pub fn load_textures(engine: &mut Engine) -> Result<(), JsValue> {
    // Character textures
    engine.load_texture_sync("assets/textures/characters/titan_armor_albedo.png")?;
    engine.load_texture_sync("assets/textures/characters/titan_armor_normal.png")?;
    engine.load_texture_sync("assets/textures/characters/titan_armor_metallic.png")?;
    engine.load_texture_sync("assets/textures/characters/titan_armor_roughness.png")?;
    engine.load_texture_sync("assets/textures/characters/titan_armor_emissive.png")?;
    
    engine.load_texture_sync("assets/textures/characters/warlock_robes_albedo.png")?;
    engine.load_texture_sync("assets/textures/characters/warlock_robes_normal.png")?;
    engine.load_texture_sync("assets/textures/characters/warlock_robes_metallic.png")?;
    engine.load_texture_sync("assets/textures/characters/warlock_robes_roughness.png")?;
    engine.load_texture_sync("assets/textures/characters/warlock_robes_emissive.png")?;
    
    engine.load_texture_sync("assets/textures/characters/hunter_cloak_albedo.png")?;
    engine.load_texture_sync("assets/textures/characters/hunter_cloak_normal.png")?;
    engine.load_texture_sync("assets/textures/characters/hunter_cloak_metallic.png")?;
    engine.load_texture_sync("assets/textures/characters/hunter_cloak_roughness.png")?;
    engine.load_texture_sync("assets/textures/characters/hunter_cloak_emissive.png")?;
    
    // Weapon textures
    engine.load_texture_sync("assets/textures/weapons/auto_rifle_albedo.png")?;
    engine.load_texture_sync("assets/textures/weapons/auto_rifle_normal.png")?;
    engine.load_texture_sync("assets/textures/weapons/sniper_rifle_albedo.png")?;
    engine.load_texture_sync("assets/textures/weapons/sniper_rifle_normal.png")?;
    engine.load_texture_sync("assets/textures/weapons/rocket_launcher_albedo.png")?;
    engine.load_texture_sync("assets/textures/weapons/rocket_launcher_normal.png")?;
    
    // Environment textures
    engine.load_texture_sync("assets/textures/environment/metal_floor_diffuse.png")?;
    engine.load_texture_sync("assets/textures/environment/metal_floor_normal.png")?;
    engine.load_texture_sync("assets/textures/environment/concrete_wall_diffuse.png")?;
    engine.load_texture_sync("assets/textures/environment/concrete_wall_normal.png")?;
    
    // UI textures
    engine.load_texture_sync("assets/textures/ui/health_bar.png")?;
    engine.load_texture_sync("assets/textures/ui/ability_icons.png")?;
    engine.load_texture_sync("assets/textures/ui/crosshair.png")?;
    engine.load_texture_sync("assets/textures/ui/titan_icon.png")?;
    engine.load_texture_sync("assets/textures/ui/warlock_icon.png")?;
    engine.load_texture_sync("assets/textures/ui/hunter_icon.png")?;
    
    // Particle textures
    engine.load_texture_sync("assets/textures/particles/spark.png")?;
    engine.load_texture_sync("assets/textures/particles/smoke.png")?;
    engine.load_texture_sync("assets/textures/particles/explosion.png")?;
    
    log::info!("Textures loaded successfully");
    Ok(())
}
