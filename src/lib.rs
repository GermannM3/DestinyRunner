//! Destiny Runner - A Destiny-inspired platformer game
//! Built with KengaAI Engine SDK
//! Author: MiniMax Agent

use wasm_bindgen::prelude::*;
use web_sys::console;

// Import all game modules
mod core;
mod characters;
mod combat;
mod enemies;
mod world;
mod ui;
mod assets;
mod input;
mod audio;
mod physics;

// Re-export main game components
pub use core::*;
pub use characters::*;
pub use combat::*;
pub use enemies::*;
pub use world::*;

// External imports
// use kengaai_core::Engine;
use kengaai_fps::FpsController;
use kengaai_scene_fps::load_scene;
use kengaai_model_loader::GltfLoader;
use crate::ui::Engine;
use crate::assets::ModelLoader;

/// Placeholder for SceneManager
#[derive(Debug)]
pub struct SceneManager {
    // Empty for now
}

impl SceneManager {
    pub fn new() -> Self {
        Self {}
    }
    
    pub fn render(&self, _game_state: &crate::core::game_state::GameState) -> Result<(), wasm_bindgen::JsValue> {
        Ok(())
    }
}

#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
}

#[wasm_bindgen]
pub struct DestinyRunner {
    engine: Engine,
    fps_controller: FpsController,
    scene_manager: SceneManager,
    model_loader: ModelLoader,
    game_state: GameState,
    input_manager: input::InputManager,
    audio_manager: audio::AudioManager,
    physics_world: physics::PhysicsWorld,
}

#[wasm_bindgen]
impl DestinyRunner {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<DestinyRunner, JsValue> {
        // Initialize panic hook for better error reporting
        console_error_panic_hook::set_once();
        
        // Initialize logger
        wasm_logger::init(wasm_logger::Config::default());
        
        log::info!("Initializing Destiny Runner Game Engine...");
        
        // Initialize KengaAI Engine
        let engine = Engine::new()?;
        // Create a dummy rigid body handle for now
        let player_body_handle = rapier3d::prelude::RigidBodyHandle::from_raw_parts(0, 0);
        let fps_controller = FpsController::new(player_body_handle, 60.0, 120.0);
        let scene_manager = SceneManager::new();
        let model_loader = ModelLoader::new();
        
        // Initialize game systems
        let game_state = GameState::new();
        let input_manager = input::InputManager::new()?;
        let audio_manager = audio::AudioManager::new()?;
        let physics_world = physics::PhysicsWorld::new()?;
        
        console::log_1(&"Destiny Runner initialized successfully!".into());
        
        Ok(DestinyRunner {
            engine,
            fps_controller,
            scene_manager,
            model_loader,
            game_state,
            input_manager,
            audio_manager,
            physics_world,
        })
    }
    
    #[wasm_bindgen]
    pub fn start(&mut self) -> Result<(), JsValue> {
        log::info!("Starting Destiny Runner...");
        
        // Load initial assets
        self.load_assets()?;
        
        // Initialize game world
        self.initialize_world()?;
        
        // Start game loop
        self.game_loop()?;
        
        Ok(())
    }
    
    #[wasm_bindgen]
    pub fn update(&mut self, delta_time: f32) -> Result<(), JsValue> {
        // Update input
        self.input_manager.update()?;
        
        // Update physics
        self.physics_world.step(delta_time);
        
        // Update game state
        self.game_state.update(delta_time, &self.input_manager, &mut self.physics_world)?;
        
        // Update audio
        self.audio_manager.update()?;
        
        // Update FPS controller
        // TODO: Implement FpsController::update method
        // self.fps_controller.update(delta_time)?;
        
        Ok(())
    }
    
    #[wasm_bindgen]
    pub fn render(&mut self) -> Result<(), JsValue> {
        // Clear screen
        self.engine.clear_screen()?;
        
        // Render game world
        self.scene_manager.render(&self.game_state)?;
        
        // Render UI
        self.render_ui()?;
        
        // Present frame
        self.engine.present()?;
        
        Ok(())
    }
    
    #[wasm_bindgen]
    pub fn on_key_down(&mut self, key_code: u32) {
        self.input_manager.on_key_down(key_code);
    }
    
    #[wasm_bindgen]
    pub fn on_key_up(&mut self, key_code: u32) {
        self.input_manager.on_key_up(key_code);
    }
    
    #[wasm_bindgen]
    pub fn on_mouse_move(&mut self, x: f32, y: f32) {
        self.input_manager.on_mouse_move(x, y);
    }
    
    #[wasm_bindgen]
    pub fn on_mouse_click(&mut self, button: u32, x: f32, y: f32) {
        self.input_manager.on_mouse_click(button, x, y);
    }
}

impl DestinyRunner {
    fn load_assets(&mut self) -> Result<(), JsValue> {
        log::info!("Loading game assets...");
        
        // Load character models
        self.model_loader.load_model("assets/models/3d/player.obj")?;
        
        // Load enemy models
        self.model_loader.load_model("assets/models/3d/enemy_basic.obj")?;
        self.model_loader.load_model("assets/models/3d/enemy_flying.obj")?;
        self.model_loader.load_model("assets/models/3d/boss.obj")?;
        
        // Load textures
        assets::load_textures(&mut self.engine)?;
        
        // Load materials
        // Note: These calls are commented out until we have proper async support in WASM
        // self.game_state.resource_manager.load_material("assets/materials/titan_armor.json").await?;
        // self.game_state.resource_manager.load_material("assets/materials/warlock_robes.json").await?;
        // self.game_state.resource_manager.load_material("assets/materials/hunter_cloak.json").await?;
        // self.game_state.resource_manager.load_material("assets/materials/auto_rifle.json").await?;
        // self.game_state.resource_manager.load_material("assets/materials/sniper_rifle.json").await?;
        // self.game_state.resource_manager.load_material("assets/materials/rocket_launcher.json").await?;
        
        // Load audio
        self.audio_manager.load_sounds()?;
        
        Ok(())
    }
    
    fn initialize_world(&mut self) -> Result<(), JsValue> {
        log::info!("Initializing game world...");
        
        // Create initial level
        let level = world::Level::create_first_level();
        self.game_state.set_current_level(level);
        
        // Show character selection UI
        self.game_state.set_state(GameStateType::CharacterSelection);
        
        Ok(())
    }
    
    fn game_loop(&mut self) -> Result<(), JsValue> {
        // Game loop is handled by JavaScript RAF callback
        Ok(())
    }
    
    fn render_ui(&mut self) -> Result<(), JsValue> {
        match &self.game_state.state_type {
            GameStateType::CharacterSelection => {
                ui::render_character_selection(&self.engine, self.game_state.selected_character_class)?;
            },
            GameStateType::InGame => {
                ui::render_hud(&self.engine, &self.game_state)?;
            },
            GameStateType::Paused => {
                ui::render_pause_menu(&self.engine)?;
            },
            GameStateType::GameOver => {
                ui::render_game_over(&self.engine)?;
            },
            GameStateType::MainMenu | GameStateType::Victory => {
                // TODO: Implement these UI states
            }
        }
        Ok(())
    }
}

// Initialize the game when the module is loaded
#[wasm_bindgen(start)]
pub fn main() {
    console::log_1(&"Destiny Runner WebAssembly module loaded!".into());
}
