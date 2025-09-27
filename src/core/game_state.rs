//! Game state management
//! Author: MiniMax Agent

use crate::characters::*;
use crate::world::*;
use crate::input::InputManager;
use crate::physics::PhysicsWorld;
use crate::core::*;
use glam::Vec3;
use wasm_bindgen::JsValue;

#[derive(Debug, Clone)]
pub enum GameStateType {
    MainMenu,
    CharacterSelection,
    InGame,
    Paused,
    GameOver,
    Victory,
}

pub struct GameState {
    pub state_type: GameStateType,
    pub player: Option<PlayerCharacter>,
    pub current_level: Option<Level>,
    pub entity_manager: EntityManager,
    pub resource_manager: ResourceManager,
    pub game_time: GameTime,
    pub score: u32,
    pub lives: i32,
    pub is_paused: bool,
    pub selected_character_class: Option<CharacterClass>,
}

impl GameState {
    pub fn new() -> Self {
        Self {
            state_type: GameStateType::MainMenu,
            player: None,
            current_level: None,
            entity_manager: EntityManager::new(),
            resource_manager: ResourceManager::new(),
            game_time: GameTime::default(),
            score: 0,
            lives: 3,
            is_paused: false,
            selected_character_class: None,
        }
    }
    
    pub fn set_state(&mut self, state: GameStateType) {
        self.state_type = state;
    }
    
    pub fn create_player(&mut self, class: CharacterClass) {
        let player_entity_id = self.entity_manager.create_entity("player");
        let player = PlayerCharacter::new(class, player_entity_id);
        self.player = Some(player);
        self.set_state(GameStateType::InGame);
    }
    
    pub fn set_current_level(&mut self, level: Level) {
        self.current_level = Some(level);
    }
    
    pub fn update(&mut self, delta_time: f32, input: &InputManager, physics: &mut PhysicsWorld) -> Result<(), JsValue> {
        // Update game time
        self.game_time.update(delta_time);
        
        match &self.state_type {
            GameStateType::InGame => {
                if !self.is_paused {
                    self.update_gameplay(delta_time, input, physics)?;
                }
                
                // Check for pause input
                if input.is_key_just_pressed(27) { // ESC key
                    self.toggle_pause();
                }
            },
            GameStateType::CharacterSelection => {
                self.handle_character_selection(input)?;
            },
            GameStateType::Paused => {
                if input.is_key_just_pressed(27) { // ESC key
                    self.toggle_pause();
                }
            },
            _ => {}
        }
        
        Ok(())
    }
    
    fn update_gameplay(&mut self, delta_time: f32, input: &InputManager, physics: &mut PhysicsWorld) -> Result<(), JsValue> {
        // Update player
        if let Some(ref mut player) = self.player {
            player.update(delta_time, input, physics)?;
            
            // Check for player death
            if player.health <= 0.0 {
                self.lives -= 1;
                if self.lives <= 0 {
                    self.set_state(GameStateType::GameOver);
                } else {
                    self.respawn_player();
                }
            }
        }
        
        // Update level
        if let Some(ref mut level) = self.current_level {
            level.update(delta_time, physics)?;
            
            // Check level completion
            if level.is_completed {
                self.set_state(GameStateType::Victory);
            }
        }
        
        Ok(())
    }
    
    fn handle_character_selection(&mut self, input: &InputManager) -> Result<(), JsValue> {
        // Character selection with number keys
        if input.is_key_just_pressed(49) { // Key '1'
            self.selected_character_class = Some(CharacterClass::Titan);
        } else if input.is_key_just_pressed(50) { // Key '2'
            self.selected_character_class = Some(CharacterClass::Warlock);
        } else if input.is_key_just_pressed(51) { // Key '3'
            self.selected_character_class = Some(CharacterClass::Hunter);
        }
        
        // Confirm selection with Enter key
        if input.is_key_just_pressed(13) { // Enter key
            if let Some(selected_class) = self.selected_character_class {
                self.create_player(selected_class);
                self.selected_character_class = None; // Clear selection after creation
            }
        }
        
        Ok(())
    }
    
    fn toggle_pause(&mut self) {
        self.is_paused = !self.is_paused;
        self.state_type = if self.is_paused {
            GameStateType::Paused
        } else {
            GameStateType::InGame
        };
    }
    
    fn respawn_player(&mut self) {
        if let Some(ref mut player) = self.player {
            player.health = player.max_health;
            player.transform.position = Vec3::new(0.0, 5.0, 0.0); // Respawn position
        }
    }
    
    pub fn add_score(&mut self, points: u32) {
        self.score += points;
    }
    
    pub fn get_player_position(&self) -> Option<Vec3> {
        self.player.as_ref().map(|p| p.transform.position)
    }
    
    pub fn get_player_health(&self) -> Option<f32> {
        self.player.as_ref().map(|p| p.health)
    }
    
    pub fn get_player_max_health(&self) -> Option<f32> {
        self.player.as_ref().map(|p| p.max_health)
    }
    
    pub fn restart_level(&mut self) {
        self.score = 0;
        self.lives = 3;
        self.is_paused = false;
        
        if let Some(ref mut level) = self.current_level {
            level.reset();
        }
        
        self.respawn_player();
        self.set_state(GameStateType::InGame);
    }
}
