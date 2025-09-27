//! Input management system
//! Author: MiniMax Agent

use wasm_bindgen::JsValue;
use std::collections::{HashMap, HashSet};
use glam::Vec2;

/// Input manager for handling keyboard, mouse, and touch input
#[derive(Debug)]
pub struct InputManager {
    pub keys_pressed: HashSet<u32>,
    pub keys_just_pressed: HashSet<u32>,
    pub keys_just_released: HashSet<u32>,
    pub mouse_position: Vec2,
    pub mouse_delta: Vec2,
    pub mouse_buttons_pressed: HashSet<u32>,
    pub mouse_buttons_just_pressed: HashSet<u32>,
    pub mouse_buttons_just_released: HashSet<u32>,
    pub mouse_wheel_delta: f32,
    pub touch_points: HashMap<u32, TouchPoint>,
    pub input_bindings: InputBindings,
    pub sensitivity: InputSensitivity,
    pub dead_zones: InputDeadZones,
}

/// Touch point for touch input
#[derive(Debug, Clone, Copy)]
pub struct TouchPoint {
    pub id: u32,
    pub position: Vec2,
    pub pressure: f32,
    pub is_active: bool,
}

/// Input bindings configuration
#[derive(Debug, Clone)]
pub struct InputBindings {
    pub movement_forward: Vec<InputKey>,
    pub movement_backward: Vec<InputKey>,
    pub movement_left: Vec<InputKey>,
    pub movement_right: Vec<InputKey>,
    pub jump: Vec<InputKey>,
    pub crouch: Vec<InputKey>,
    pub sprint: Vec<InputKey>,
    pub primary_fire: Vec<InputKey>,
    pub secondary_fire: Vec<InputKey>,
    pub reload: Vec<InputKey>,
    pub weapon_1: Vec<InputKey>,
    pub weapon_2: Vec<InputKey>,
    pub weapon_3: Vec<InputKey>,
    pub ability_1: Vec<InputKey>,
    pub ability_2: Vec<InputKey>,
    pub ability_3: Vec<InputKey>,
    pub use_interact: Vec<InputKey>,
    pub pause: Vec<InputKey>,
    pub inventory: Vec<InputKey>,
    pub map: Vec<InputKey>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputKey {
    Keyboard(u32),
    Mouse(u32),
    Gamepad(GamepadButton),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GamepadButton {
    A,
    B,
    X,
    Y,
    LeftBumper,
    RightBumper,
    LeftTrigger,
    RightTrigger,
    Start,
    Select,
    LeftStick,
    RightStick,
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
}

/// Input sensitivity settings
#[derive(Debug, Clone, Copy)]
pub struct InputSensitivity {
    pub mouse_sensitivity: f32,
    pub touch_sensitivity: f32,
    pub gamepad_sensitivity: f32,
}

/// Dead zone settings for analog inputs
#[derive(Debug, Clone, Copy)]
pub struct InputDeadZones {
    pub gamepad_stick_deadzone: f32,
    pub gamepad_trigger_deadzone: f32,
}

/// Input action enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputAction {
    MoveForward,
    MoveBackward,
    MoveLeft,
    MoveRight,
    Jump,
    Crouch,
    Sprint,
    PrimaryFire,
    SecondaryFire,
    Reload,
    Weapon1,
    Weapon2,
    Weapon3,
    Ability1,
    Ability2,
    Ability3,
    UseInteract,
    Pause,
    Inventory,
    Map,
}

impl InputManager {
    pub fn new() -> Result<Self, JsValue> {
        Ok(Self {
            keys_pressed: HashSet::new(),
            keys_just_pressed: HashSet::new(),
            keys_just_released: HashSet::new(),
            mouse_position: Vec2::ZERO,
            mouse_delta: Vec2::ZERO,
            mouse_buttons_pressed: HashSet::new(),
            mouse_buttons_just_pressed: HashSet::new(),
            mouse_buttons_just_released: HashSet::new(),
            mouse_wheel_delta: 0.0,
            touch_points: HashMap::new(),
            input_bindings: InputBindings::default(),
            sensitivity: InputSensitivity {
                mouse_sensitivity: 1.0,
                touch_sensitivity: 1.0,
                gamepad_sensitivity: 1.0,
            },
            dead_zones: InputDeadZones {
                gamepad_stick_deadzone: 0.15,
                gamepad_trigger_deadzone: 0.1,
            },
        })
    }
    
    pub fn update(&mut self) -> Result<(), JsValue> {
        // Clear frame-specific input states
        self.keys_just_pressed.clear();
        self.keys_just_released.clear();
        self.mouse_buttons_just_pressed.clear();
        self.mouse_buttons_just_released.clear();
        self.mouse_delta = Vec2::ZERO;
        self.mouse_wheel_delta = 0.0;
        
        // Update touch points
        self.touch_points.retain(|_, touch| touch.is_active);
        
        Ok(())
    }
    
    // Keyboard input methods
    pub fn on_key_down(&mut self, key_code: u32) {
        if !self.keys_pressed.contains(&key_code) {
            self.keys_just_pressed.insert(key_code);
        }
        self.keys_pressed.insert(key_code);
    }
    
    pub fn on_key_up(&mut self, key_code: u32) {
        if self.keys_pressed.contains(&key_code) {
            self.keys_just_released.insert(key_code);
        }
        self.keys_pressed.remove(&key_code);
    }
    
    pub fn is_key_pressed(&self, key_code: u32) -> bool {
        self.keys_pressed.contains(&key_code)
    }
    
    pub fn is_key_just_pressed(&self, key_code: u32) -> bool {
        self.keys_just_pressed.contains(&key_code)
    }
    
    pub fn is_key_just_released(&self, key_code: u32) -> bool {
        self.keys_just_released.contains(&key_code)
    }
    
    // Mouse input methods
    pub fn on_mouse_move(&mut self, x: f32, y: f32) {
        let new_position = Vec2::new(x, y);
        self.mouse_delta = new_position - self.mouse_position;
        self.mouse_position = new_position;
    }
    
    pub fn on_mouse_click(&mut self, button: u32, x: f32, y: f32) {
        self.mouse_position = Vec2::new(x, y);
        if !self.mouse_buttons_pressed.contains(&button) {
            self.mouse_buttons_just_pressed.insert(button);
        }
        self.mouse_buttons_pressed.insert(button);
    }
    
    pub fn on_mouse_release(&mut self, button: u32, x: f32, y: f32) {
        self.mouse_position = Vec2::new(x, y);
        if self.mouse_buttons_pressed.contains(&button) {
            self.mouse_buttons_just_released.insert(button);
        }
        self.mouse_buttons_pressed.remove(&button);
    }
    
    pub fn on_mouse_wheel(&mut self, delta: f32) {
        self.mouse_wheel_delta += delta;
    }
    
    pub fn is_mouse_button_pressed(&self, button: u32) -> bool {
        self.mouse_buttons_pressed.contains(&button)
    }
    
    pub fn is_mouse_button_just_pressed(&self, button: u32) -> bool {
        self.mouse_buttons_just_pressed.contains(&button)
    }
    
    pub fn get_mouse_delta(&self) -> Vec2 {
        self.mouse_delta * self.sensitivity.mouse_sensitivity
    }
    
    // Touch input methods
    pub fn on_touch_start(&mut self, id: u32, x: f32, y: f32, pressure: f32) {
        let touch_point = TouchPoint {
            id,
            position: Vec2::new(x, y),
            pressure,
            is_active: true,
        };
        self.touch_points.insert(id, touch_point);
    }
    
    pub fn on_touch_move(&mut self, id: u32, x: f32, y: f32, pressure: f32) {
        if let Some(touch) = self.touch_points.get_mut(&id) {
            touch.position = Vec2::new(x, y);
            touch.pressure = pressure;
        }
    }
    
    pub fn on_touch_end(&mut self, id: u32) {
        if let Some(touch) = self.touch_points.get_mut(&id) {
            touch.is_active = false;
        }
    }
    
    pub fn get_touch_point(&self, id: u32) -> Option<&TouchPoint> {
        self.touch_points.get(&id)
    }
    
    pub fn get_primary_touch(&self) -> Option<&TouchPoint> {
        self.touch_points.values().find(|touch| touch.is_active)
    }
    
    // Action-based input methods
    pub fn is_action_pressed(&self, action: InputAction) -> bool {
        let keys = self.input_bindings.get_keys_for_action(action);
        keys.iter().any(|key| self.is_input_key_pressed(*key))
    }
    
    pub fn is_action_just_pressed(&self, action: InputAction) -> bool {
        let keys = self.input_bindings.get_keys_for_action(action);
        keys.iter().any(|key| self.is_input_key_just_pressed(*key))
    }
    
    pub fn is_action_just_released(&self, action: InputAction) -> bool {
        let keys = self.input_bindings.get_keys_for_action(action);
        keys.iter().any(|key| self.is_input_key_just_released(*key))
    }
    
    fn is_input_key_pressed(&self, key: InputKey) -> bool {
        match key {
            InputKey::Keyboard(code) => self.is_key_pressed(code),
            InputKey::Mouse(button) => self.is_mouse_button_pressed(button),
            InputKey::Gamepad(_) => false, // TODO: Implement gamepad support
        }
    }
    
    fn is_input_key_just_pressed(&self, key: InputKey) -> bool {
        match key {
            InputKey::Keyboard(code) => self.is_key_just_pressed(code),
            InputKey::Mouse(button) => self.is_mouse_button_just_pressed(button),
            InputKey::Gamepad(_) => false, // TODO: Implement gamepad support
        }
    }
    
    fn is_input_key_just_released(&self, key: InputKey) -> bool {
        match key {
            InputKey::Keyboard(code) => self.is_key_just_released(code),
            InputKey::Mouse(button) => self.mouse_buttons_just_released.contains(&button),
            InputKey::Gamepad(_) => false, // TODO: Implement gamepad support
        }
    }
    
    // Movement input helpers
    pub fn get_movement_input(&self) -> Vec2 {
        let mut movement = Vec2::ZERO;
        
        if self.is_action_pressed(InputAction::MoveForward) {
            movement.y += 1.0;
        }
        if self.is_action_pressed(InputAction::MoveBackward) {
            movement.y -= 1.0;
        }
        if self.is_action_pressed(InputAction::MoveLeft) {
            movement.x -= 1.0;
        }
        if self.is_action_pressed(InputAction::MoveRight) {
            movement.x += 1.0;
        }
        
        // Normalize diagonal movement
        if movement.length() > 1.0 {
            movement = movement.normalize();
        }
        
        movement
    }
    
    pub fn is_jump_pressed(&self) -> bool {
        self.is_action_just_pressed(InputAction::Jump)
    }
    
    pub fn is_sprint_held(&self) -> bool {
        self.is_action_pressed(InputAction::Sprint)
    }
    
    pub fn is_crouch_held(&self) -> bool {
        self.is_action_pressed(InputAction::Crouch)
    }
    
    // Combat input helpers
    pub fn is_primary_fire_pressed(&self) -> bool {
        self.is_action_pressed(InputAction::PrimaryFire)
    }
    
    pub fn is_secondary_fire_pressed(&self) -> bool {
        self.is_action_pressed(InputAction::SecondaryFire)
    }
    
    pub fn is_reload_pressed(&self) -> bool {
        self.is_action_just_pressed(InputAction::Reload)
    }
    
    // Ability input helpers
    pub fn get_ability_input(&self) -> Option<u32> {
        if self.is_action_just_pressed(InputAction::Ability1) {
            Some(0)
        } else if self.is_action_just_pressed(InputAction::Ability2) {
            Some(1)
        } else if self.is_action_just_pressed(InputAction::Ability3) {
            Some(2)
        } else {
            None
        }
    }
    
    // Weapon switching
    pub fn get_weapon_switch_input(&self) -> Option<u32> {
        if self.is_action_just_pressed(InputAction::Weapon1) {
            Some(0)
        } else if self.is_action_just_pressed(InputAction::Weapon2) {
            Some(1)
        } else if self.is_action_just_pressed(InputAction::Weapon3) {
            Some(2)
        } else {
            None
        }
    }
    
    // UI input helpers
    pub fn is_pause_pressed(&self) -> bool {
        self.is_action_just_pressed(InputAction::Pause)
    }
    
    pub fn is_inventory_pressed(&self) -> bool {
        self.is_action_just_pressed(InputAction::Inventory)
    }
    
    pub fn is_map_pressed(&self) -> bool {
        self.is_action_just_pressed(InputAction::Map)
    }
    
    // Configuration methods
    pub fn bind_key_to_action(&mut self, action: InputAction, key: InputKey) {
        let keys = self.input_bindings.get_keys_for_action_mut(action);
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    
    pub fn unbind_key_from_action(&mut self, action: InputAction, key: InputKey) {
        let keys = self.input_bindings.get_keys_for_action_mut(action);
        keys.retain(|&k| k != key);
    }
    
    pub fn clear_bindings_for_action(&mut self, action: InputAction) {
        self.input_bindings.get_keys_for_action_mut(action).clear();
    }
    
    pub fn set_mouse_sensitivity(&mut self, sensitivity: f32) {
        self.sensitivity.mouse_sensitivity = sensitivity.max(0.1).min(10.0);
    }
    
    pub fn reset_to_defaults(&mut self) {
        self.input_bindings = InputBindings::default();
        self.sensitivity = InputSensitivity {
            mouse_sensitivity: 1.0,
            touch_sensitivity: 1.0,
            gamepad_sensitivity: 1.0,
        };
    }
}

impl InputBindings {
    pub fn get_keys_for_action(&self, action: InputAction) -> &Vec<InputKey> {
        match action {
            InputAction::MoveForward => &self.movement_forward,
            InputAction::MoveBackward => &self.movement_backward,
            InputAction::MoveLeft => &self.movement_left,
            InputAction::MoveRight => &self.movement_right,
            InputAction::Jump => &self.jump,
            InputAction::Crouch => &self.crouch,
            InputAction::Sprint => &self.sprint,
            InputAction::PrimaryFire => &self.primary_fire,
            InputAction::SecondaryFire => &self.secondary_fire,
            InputAction::Reload => &self.reload,
            InputAction::Weapon1 => &self.weapon_1,
            InputAction::Weapon2 => &self.weapon_2,
            InputAction::Weapon3 => &self.weapon_3,
            InputAction::Ability1 => &self.ability_1,
            InputAction::Ability2 => &self.ability_2,
            InputAction::Ability3 => &self.ability_3,
            InputAction::UseInteract => &self.use_interact,
            InputAction::Pause => &self.pause,
            InputAction::Inventory => &self.inventory,
            InputAction::Map => &self.map,
        }
    }
    
    pub fn get_keys_for_action_mut(&mut self, action: InputAction) -> &mut Vec<InputKey> {
        match action {
            InputAction::MoveForward => &mut self.movement_forward,
            InputAction::MoveBackward => &mut self.movement_backward,
            InputAction::MoveLeft => &mut self.movement_left,
            InputAction::MoveRight => &mut self.movement_right,
            InputAction::Jump => &mut self.jump,
            InputAction::Crouch => &mut self.crouch,
            InputAction::Sprint => &mut self.sprint,
            InputAction::PrimaryFire => &mut self.primary_fire,
            InputAction::SecondaryFire => &mut self.secondary_fire,
            InputAction::Reload => &mut self.reload,
            InputAction::Weapon1 => &mut self.weapon_1,
            InputAction::Weapon2 => &mut self.weapon_2,
            InputAction::Weapon3 => &mut self.weapon_3,
            InputAction::Ability1 => &mut self.ability_1,
            InputAction::Ability2 => &mut self.ability_2,
            InputAction::Ability3 => &mut self.ability_3,
            InputAction::UseInteract => &mut self.use_interact,
            InputAction::Pause => &mut self.pause,
            InputAction::Inventory => &mut self.inventory,
            InputAction::Map => &mut self.map,
        }
    }
}

impl Default for InputBindings {
    fn default() -> Self {
        Self {
            movement_forward: vec![InputKey::Keyboard(87)], // W
            movement_backward: vec![InputKey::Keyboard(83)], // S
            movement_left: vec![InputKey::Keyboard(65)], // A
            movement_right: vec![InputKey::Keyboard(68)], // D
            jump: vec![InputKey::Keyboard(32)], // Space
            crouch: vec![InputKey::Keyboard(16)], // Shift
            sprint: vec![InputKey::Keyboard(16)], // Shift (hold)
            primary_fire: vec![InputKey::Mouse(0)], // Left mouse button
            secondary_fire: vec![InputKey::Mouse(2)], // Right mouse button
            reload: vec![InputKey::Keyboard(82)], // R
            weapon_1: vec![InputKey::Keyboard(49)], // 1
            weapon_2: vec![InputKey::Keyboard(50)], // 2
            weapon_3: vec![InputKey::Keyboard(51)], // 3
            ability_1: vec![InputKey::Keyboard(81)], // Q
            ability_2: vec![InputKey::Keyboard(69)], // E
            ability_3: vec![InputKey::Keyboard(70)], // F
            use_interact: vec![InputKey::Keyboard(70)], // F
            pause: vec![InputKey::Keyboard(27)], // ESC
            inventory: vec![InputKey::Keyboard(73)], // I
            map: vec![InputKey::Keyboard(77)], // M
        }
    }
}

// Key code constants for common keys
pub mod key_codes {
    pub const ESCAPE: u32 = 27;
    pub const SPACE: u32 = 32;
    pub const LEFT_SHIFT: u32 = 16;
    pub const LEFT_CTRL: u32 = 17;
    pub const LEFT_ALT: u32 = 18;
    pub const ENTER: u32 = 13;
    pub const TAB: u32 = 9;
    pub const BACKSPACE: u32 = 8;
    
    // Letter keys
    pub const A: u32 = 65;
    pub const W: u32 = 87;
    pub const S: u32 = 83;
    pub const D: u32 = 68;
    pub const Q: u32 = 81;
    pub const E: u32 = 69;
    pub const R: u32 = 82;
    pub const F: u32 = 70;
    pub const I: u32 = 73;
    pub const M: u32 = 77;
    
    // Number keys
    pub const NUM_1: u32 = 49;
    pub const NUM_2: u32 = 50;
    pub const NUM_3: u32 = 51;
    pub const NUM_4: u32 = 52;
    pub const NUM_5: u32 = 53;
    
    // Arrow keys
    pub const ARROW_UP: u32 = 38;
    pub const ARROW_DOWN: u32 = 40;
    pub const ARROW_LEFT: u32 = 37;
    pub const ARROW_RIGHT: u32 = 39;
}

// Mouse button constants
pub mod mouse_buttons {
    pub const LEFT: u32 = 0;
    pub const MIDDLE: u32 = 1;
    pub const RIGHT: u32 = 2;
}
