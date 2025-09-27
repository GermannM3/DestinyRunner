//! User interface system
//! Author: MiniMax Agent

use crate::core::*;
use crate::characters::*;
use wasm_bindgen::JsValue;
// use kengaai_core::Engine;
use crate::core::Color;

/// Placeholder for Engine
#[derive(Debug)]
pub struct Engine {
    // Empty for now
}

impl Engine {
    pub fn new() -> Result<Self, wasm_bindgen::JsValue> {
        Ok(Self {})
    }
    
    pub fn clear_screen(&self) -> Result<(), wasm_bindgen::JsValue> {
        Ok(())
    }
    
    pub fn present(&self) -> Result<(), wasm_bindgen::JsValue> {
        Ok(())
    }
    
    pub fn load_texture_sync(&mut self, _path: &str) -> Result<(), wasm_bindgen::JsValue> {
        // TODO: Implement texture loading
        Ok(())
    }
}

pub mod hud;
pub mod menus;
pub mod widgets;

pub use hud::*;
pub use menus::*;
pub use widgets::*;

/// UI element base structure
#[derive(Debug, Clone)]
pub struct UIElement {
    pub id: String,
    pub position: UIPosition,
    pub size: UISize,
    pub anchor: UIAnchor,
    pub visible: bool,
    pub interactive: bool,
    pub z_order: u32,
    pub style: UIStyle,
}

/// UI positioning
#[derive(Debug, Clone, Copy)]
pub struct UIPosition {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct UISize {
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum UIAnchor {
    TopLeft,
    TopCenter,
    TopRight,
    CenterLeft,
    Center,
    CenterRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

/// UI styling
#[derive(Debug, Clone)]
pub struct UIStyle {
    pub background_color: [f32; 4],
    pub border_color: [f32; 4],
    pub border_width: f32,
    pub corner_radius: f32,
    pub font_family: String,
    pub font_size: f32,
    pub text_color: [f32; 4],
    pub text_alignment: TextAlignment,
    pub opacity: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum TextAlignment {
    Left,
    Center,
    Right,
}

/// Character selection UI
pub fn render_character_selection(engine: &Engine, selected_class: Option<CharacterClass>) -> Result<(), JsValue> {
    // Dark background overlay
    render_rectangle(
        engine,
        UIPosition { x: 0.0, y: 0.0 },
        UISize { width: 1920.0, height: 1080.0 },
        UIAnchor::TopLeft,
        &UIStyle {
            background_color: [0.05, 0.05, 0.08, 0.95],
            ..Default::default()
        },
    )?;
    
    // Title
    render_text(
        engine,
        "ВЫБЕРИ СВОЕГО СТРАЖА",
        UIPosition { x: 960.0, y: 100.0 },
        UIAnchor::TopCenter,
        &UIStyle {
            font_size: 64.0,
            text_color: Color::WHITE.into(),
            text_alignment: TextAlignment::Center,
            font_family: "Orbitron".to_string(), // Футуристический шрифт
            ..Default::default()
        },
    )?;
    
    // Character options
    let classes = [
        (CharacterClass::Titan, "1"),
        (CharacterClass::Warlock, "2"),
        (CharacterClass::Hunter, "3"),
    ];
    
    for (i, (class, key)) in classes.iter().enumerate() {
        let x = 320.0 + (i as f32 * 640.0);
        let y = 500.0; // Центрируем карточки
        
        // Determine border style based on selection
        let (border_color, border_width) = if let Some(s_class) = selected_class {
            if s_class == *class {
                ([class.color_theme()[0], class.color_theme()[1], class.color_theme()[2], 1.0], 8.0) // Выделенная рамка
            } else {
                ([0.2, 0.2, 0.2, 0.7].into(), 3.0) // Обычная рамка
            }
        } else {
            ([0.2, 0.2, 0.2, 0.7].into(), 3.0) // По умолчанию
        };
        
        // Character card background
        render_rectangle(
            engine,
            UIPosition { x, y },
            UISize { width: 400.0, height: 600.0 }, // Увеличиваем размер карточек
            UIAnchor::Center,
            &UIStyle {
                background_color: [0.1, 0.1, 0.15, 0.9],
                border_color,
                border_width,
                corner_radius: 15.0,
                ..Default::default()
            },
        )?;
        
        // Character icon
        let icon_path = match class {
            CharacterClass::Titan => "assets/textures/ui/titan_icon.png",
            CharacterClass::Warlock => "assets/textures/ui/warlock_icon.png",
            CharacterClass::Hunter => "assets/textures/ui/hunter_icon.png",
        };
        render_image(
            engine,
            icon_path,
            UIPosition { x, y: y - 200.0 }, // Располагаем иконку выше
            UISize { width: 180.0, height: 180.0 }, // Увеличиваем размер иконки
            UIAnchor::Center,
            &UIStyle::default(),
        )?;
        
        // Character name
        render_text(
            engine,
            class.display_name(),
            UIPosition { x, y: y - 80.0 },
            UIAnchor::Center,
            &UIStyle {
                font_size: 32.0,
                text_color: [class.color_theme()[0], class.color_theme()[1], class.color_theme()[2], 1.0], // Цвет имени по классу
                text_alignment: TextAlignment::Center,
                font_family: "Orbitron".to_string(),
                ..Default::default()
            },
        )?;
        
        // Character description
        render_text(
            engine,
            class.description(),
            UIPosition { x, y: y - 20.0 },
            UIAnchor::Center,
            &UIStyle {
                font_size: 16.0,
                text_color: [0.7, 0.7, 0.7, 1.0],
                text_alignment: TextAlignment::Center,
                ..Default::default()
            },
        )?;
        
        // Abilities list title
        render_text(
            engine,
            "Способности:",
            UIPosition { x, y: y + 50.0 },
            UIAnchor::Center,
            &UIStyle {
                font_size: 18.0,
                text_color: Color::WHITE.into(),
                text_alignment: TextAlignment::Center,
                font_family: "Orbitron".to_string(),
                ..Default::default()
            },
        )?;
        
        // Abilities list
        let abilities = class.primary_abilities();
        for (j, ability) in abilities.iter().enumerate() {
            render_text(
                engine,
                ability,
                UIPosition { x, y: y + 80.0 + (j as f32 * 25.0) },
                UIAnchor::Center,
                &UIStyle {
                    font_size: 14.0,
                    text_color: [0.7, 0.9, 1.0, 1.0],
                    text_alignment: TextAlignment::Center,
                    ..Default::default()
                },
            )?;
        }
        
        // Key prompt
        render_text(
            engine,
            &format!("Нажмите {} для выбора", key),
            UIPosition { x, y: y + 250.0 },
            UIAnchor::Center,
            &UIStyle {
                font_size: 20.0,
                text_color: [class.color_theme()[0], class.color_theme()[1], class.color_theme()[2], 1.0], // Цвет подсказки по классу
                text_alignment: TextAlignment::Center,
                font_family: "Orbitron".to_string(),
                ..Default::default()
            },
        )?;
    }
    
    // Confirm selection prompt
    if selected_class.is_some() {
        render_text(
            engine,
            "Нажмите Enter для подтверждения",
            UIPosition { x: 960.0, y: 950.0 },
            UIAnchor::BottomCenter,
            &UIStyle {
                font_size: 28.0,
                text_color: Color::YELLOW.into(),
                text_alignment: TextAlignment::Center,
                font_family: "Orbitron".to_string(),
                ..Default::default()
            },
        )?;
    }
    
    Ok(())
}

/// In-game HUD
pub fn render_hud(engine: &Engine, game_state: &GameState) -> Result<(), JsValue> {
    if let Some(player) = &game_state.player {
        // Health bar
        render_health_bar(engine, player)?;
        
        // Ability cooldowns
        render_ability_cooldowns(engine, player)?;
        
        // Weapon info
        render_weapon_info(engine, player)?;
        
        // Objective display
        render_current_objective(engine, game_state)?;
        
        // Mini-map
        render_minimap(engine, game_state)?;
        
        // Score and stats
        render_score_display(engine, game_state)?;
    }
    
    Ok(())
}

fn render_health_bar(engine: &Engine, player: &PlayerCharacter) -> Result<(), JsValue> {
    let health_ratio = player.health / player.max_health;
    let bar_width = 300.0;
    let bar_height = 20.0;
    let x = 50.0;
    let y = 50.0;
    
    // Background
    render_rectangle(
        engine,
        UIPosition { x, y },
        UISize { width: bar_width, height: bar_height },
        UIAnchor::TopLeft,
        &UIStyle {
            background_color: [0.2, 0.2, 0.2, 0.8],
            border_color: [0.5, 0.5, 0.5, 1.0],
            border_width: 2.0,
            ..Default::default()
        },
    )?;
    
    // Health fill
    let health_color = if health_ratio > 0.6 {
        [0.0, 0.8, 0.0, 1.0] // Green
    } else if health_ratio > 0.3 {
        [0.8, 0.8, 0.0, 1.0] // Yellow
    } else {
        [0.8, 0.0, 0.0, 1.0] // Red
    };
    
    render_rectangle(
        engine,
        UIPosition { x: x + 2.0, y: y + 2.0 },
        UISize { width: (bar_width - 4.0) * health_ratio, height: bar_height - 4.0 },
        UIAnchor::TopLeft,
        &UIStyle {
            background_color: health_color,
            ..Default::default()
        },
    )?;
    
    // Health text
    render_text(
        engine,
        &format!("{:.0}/{:.0}", player.health, player.max_health),
        UIPosition { x: x + bar_width / 2.0, y: y + bar_height / 2.0 },
        UIAnchor::Center,
        &UIStyle {
            font_size: 14.0,
            text_color: [1.0, 1.0, 1.0, 1.0],
            text_alignment: TextAlignment::Center,
            ..Default::default()
        },
    )?;
    
    Ok(())
}

fn render_ability_cooldowns(engine: &Engine, player: &PlayerCharacter) -> Result<(), JsValue> {
    let ability_keys = ["Q", "E", "R"];
    let x_start = 50.0;
    let y = 100.0;
    let button_size = 50.0;
    let spacing = 60.0;
    
    for (i, key) in ability_keys.iter().enumerate() {
        let x = x_start + (i as f32 * spacing);
        let is_ready = player.is_ability_ready(i);
        
        // Ability button background
        let bg_color = if is_ready {
            [0.0, 0.3, 0.6, 0.8] // Blue when ready
        } else {
            [0.3, 0.3, 0.3, 0.8] // Gray when on cooldown
        };
        
        render_rectangle(
            engine,
            UIPosition { x, y },
            UISize { width: button_size, height: button_size },
            UIAnchor::TopLeft,
            &UIStyle {
                background_color: bg_color,
                border_color: [0.6, 0.6, 0.6, 1.0],
                border_width: 2.0,
                corner_radius: 5.0,
                ..Default::default()
            },
        )?;
        
        // Key label
        render_text(
            engine,
            key,
            UIPosition { x: x + button_size / 2.0, y: y + button_size / 2.0 },
            UIAnchor::Center,
            &UIStyle {
                font_size: 16.0,
                text_color: [1.0, 1.0, 1.0, 1.0],
                text_alignment: TextAlignment::Center,
                ..Default::default()
            },
        )?;
        
        // Cooldown overlay
        if !is_ready && i < player.abilities.len() {
            let ability_name = player.abilities[i].name();
            let cooldown = player.get_ability_cooldown(ability_name);
            
            if cooldown > 0.0 {
                render_text(
                    engine,
                    &format!("{:.1}", cooldown),
                    UIPosition { x: x + button_size / 2.0, y: y + button_size + 5.0 },
                    UIAnchor::Center,
                    &UIStyle {
                        font_size: 12.0,
                        text_color: [1.0, 0.5, 0.5, 1.0],
                        text_alignment: TextAlignment::Center,
                        ..Default::default()
                    },
                )?;
            }
        }
    }
    
    Ok(())
}

fn render_weapon_info(engine: &Engine, player: &PlayerCharacter) -> Result<(), JsValue> {
    let x = 1870.0;
    let y = 980.0;
    
    if let Some(weapon) = player.weapons.get_equipped_weapon() {
        // Weapon name
        render_text(
            engine,
            weapon.weapon_type.display_name(),
            UIPosition { x, y },
            UIAnchor::TopRight,
            &UIStyle {
                font_size: 18.0,
                text_color: [1.0, 1.0, 1.0, 1.0],
                text_alignment: TextAlignment::Right,
                ..Default::default()
            },
        )?;
        
        // Ammo count
        let ammo_text = format!("{}/{}", weapon.current_ammo, weapon.reserve_ammo);
        render_text(
            engine,
            &ammo_text,
            UIPosition { x, y: y + 25.0 },
            UIAnchor::TopRight,
            &UIStyle {
                font_size: 24.0,
                text_color: if weapon.current_ammo == 0 {
                    [1.0, 0.3, 0.3, 1.0] // Red when empty
                } else {
                    [1.0, 1.0, 1.0, 1.0]
                },
                text_alignment: TextAlignment::Right,
                ..Default::default()
            },
        )?;
        
        // Reload indicator
        if weapon.is_reloading {
            render_text(
                engine,
                "RELOADING...",
                UIPosition { x, y: y + 55.0 },
                UIAnchor::TopRight,
                &UIStyle {
                    font_size: 14.0,
                    text_color: [1.0, 1.0, 0.0, 1.0],
                    text_alignment: TextAlignment::Right,
                    ..Default::default()
                },
            )?;
        }
    }
    
    Ok(())
}

fn render_current_objective(engine: &Engine, game_state: &GameState) -> Result<(), JsValue> {
    if let Some(objective) = game_state.current_level.as_ref().and_then(|level| level.objectives.get(0)) {
        let x = 960.0;
        let y = 100.0;
        
        // Objective background
        render_rectangle(
            engine,
            UIPosition { x, y },
            UISize { width: 400.0, height: 80.0 },
            UIAnchor::TopCenter,
            &UIStyle {
                background_color: [0.0, 0.0, 0.0, 0.7],
                border_color: [0.5, 0.8, 1.0, 1.0],
                border_width: 2.0,
                corner_radius: 5.0,
                ..Default::default()
            },
        )?;
        
        // Objective title
        render_text(
            engine,
            &objective.title,
            UIPosition { x, y: y + 15.0 },
            UIAnchor::TopCenter,
            &UIStyle {
                font_size: 16.0,
                text_color: [1.0, 1.0, 1.0, 1.0],
                text_alignment: TextAlignment::Center,
                ..Default::default()
            },
        )?;
        
        // Objective description
        render_text(
            engine,
            &objective.description,
            UIPosition { x, y: y + 35.0 },
            UIAnchor::TopCenter,
            &UIStyle {
                font_size: 12.0,
                text_color: [0.8, 0.8, 0.8, 1.0],
                text_alignment: TextAlignment::Center,
                ..Default::default()
            },
        )?;
        
        // Progress bar if applicable
        if objective.progress_required > 1 {
            let progress_ratio = objective.progress_current as f32 / objective.progress_required as f32;
            let progress_width = 300.0;
            let progress_height = 8.0;
            let progress_x = x - progress_width / 2.0;
            let progress_y = y + 55.0;
            
            // Progress background
            render_rectangle(
                engine,
                UIPosition { x: progress_x, y: progress_y },
                UISize { width: progress_width, height: progress_height },
                UIAnchor::TopLeft,
                &UIStyle {
                    background_color: [0.2, 0.2, 0.2, 0.8],
                    ..Default::default()
                },
            )?;
            
            // Progress fill
            render_rectangle(
                engine,
                UIPosition { x: progress_x, y: progress_y },
                UISize { width: progress_width * progress_ratio, height: progress_height },
                UIAnchor::TopLeft,
                &UIStyle {
                    background_color: [0.2, 0.8, 0.2, 1.0],
                    ..Default::default()
                },
            )?;
        }
    }
    
    Ok(())
}

fn render_minimap(engine: &Engine, game_state: &GameState) -> Result<(), JsValue> {
    let map_size = 150.0;
    let x = 1770.0;
    let y = 50.0;
    
    // Minimap background
    render_rectangle(
        engine,
        UIPosition { x, y },
        UISize { width: map_size, height: map_size },
        UIAnchor::TopLeft,
        &UIStyle {
            background_color: [0.0, 0.0, 0.0, 0.8],
            border_color: [0.5, 0.5, 0.5, 1.0],
            border_width: 2.0,
            ..Default::default()
        },
    )?;
    
    // Player position (center of map)
    let player_x = x + map_size / 2.0;
    let player_y = y + map_size / 2.0;
    
    render_circle(
        engine,
        UIPosition { x: player_x, y: player_y },
        3.0,
        &UIStyle {
            background_color: [0.0, 1.0, 0.0, 1.0],
            ..Default::default()
        },
    )?;
    
    // TODO: Add enemies, objectives, etc. to minimap
    
    Ok(())
}

fn render_score_display(engine: &Engine, game_state: &GameState) -> Result<(), JsValue> {
    let x = 50.0;
    let y = 200.0;
    
    // Score
    render_text(
        engine,
        &format!("Score: {}", game_state.score),
        UIPosition { x, y },
        UIAnchor::TopLeft,
        &UIStyle {
            font_size: 16.0,
            text_color: [1.0, 1.0, 1.0, 1.0],
            text_alignment: TextAlignment::Left,
            ..Default::default()
        },
    )?;
    
    // Lives
    render_text(
        engine,
        &format!("Lives: {}", game_state.lives),
        UIPosition { x, y: y + 25.0 },
        UIAnchor::TopLeft,
        &UIStyle {
            font_size: 16.0,
            text_color: [1.0, 1.0, 1.0, 1.0],
            text_alignment: TextAlignment::Left,
            ..Default::default()
        },
    )?;
    
    // Level
    if let Some(player) = &game_state.player {
        render_text(
            engine,
            &format!("Level: {}", player.level),
            UIPosition { x, y: y + 50.0 },
            UIAnchor::TopLeft,
            &UIStyle {
                font_size: 16.0,
                text_color: [1.0, 1.0, 1.0, 1.0],
                text_alignment: TextAlignment::Left,
                ..Default::default()
            },
        )?;
    }
    
    Ok(())
}

/// Pause menu
pub fn render_pause_menu(engine: &Engine) -> Result<(), JsValue> {
    // Semi-transparent overlay
    render_rectangle(
        engine,
        UIPosition { x: 0.0, y: 0.0 },
        UISize { width: 1920.0, height: 1080.0 },
        UIAnchor::TopLeft,
        &UIStyle {
            background_color: [0.0, 0.0, 0.0, 0.5],
            ..Default::default()
        },
    )?;
    
    // Menu background
    render_rectangle(
        engine,
        UIPosition { x: 960.0, y: 540.0 },
        UISize { width: 400.0, height: 300.0 },
        UIAnchor::Center,
        &UIStyle {
            background_color: [0.1, 0.1, 0.15, 0.95],
            border_color: [0.5, 0.5, 0.5, 1.0],
            border_width: 3.0,
            corner_radius: 10.0,
            ..Default::default()
        },
    )?;
    
    // Pause title
    render_text(
        engine,
        "GAME PAUSED",
        UIPosition { x: 960.0, y: 420.0 },
        UIAnchor::Center,
        &UIStyle {
            font_size: 32.0,
            text_color: [1.0, 1.0, 1.0, 1.0],
            text_alignment: TextAlignment::Center,
            ..Default::default()
        },
    )?;
    
    // Menu options
    let options = [
        "Press ESC to Resume",
        "Press R to Restart Level",
        "Press Q to Quit",
    ];
    
    for (i, option) in options.iter().enumerate() {
        render_text(
            engine,
            option,
            UIPosition { x: 960.0, y: 480.0 + (i as f32 * 30.0) },
            UIAnchor::Center,
            &UIStyle {
                font_size: 16.0,
                text_color: [0.9, 0.9, 0.9, 1.0],
                text_alignment: TextAlignment::Center,
                ..Default::default()
            },
        )?;
    }
    
    Ok(())
}

/// Game over screen
pub fn render_game_over(engine: &Engine) -> Result<(), JsValue> {
    // Dark overlay
    render_rectangle(
        engine,
        UIPosition { x: 0.0, y: 0.0 },
        UISize { width: 1920.0, height: 1080.0 },
        UIAnchor::TopLeft,
        &UIStyle {
            background_color: [0.0, 0.0, 0.0, 0.8],
            ..Default::default()
        },
    )?;
    
    // Game Over text
    render_text(
        engine,
        "GAME OVER",
        UIPosition { x: 960.0, y: 400.0 },
        UIAnchor::Center,
        &UIStyle {
            font_size: 64.0,
            text_color: [1.0, 0.3, 0.3, 1.0],
            text_alignment: TextAlignment::Center,
            ..Default::default()
        },
    )?;
    
    // Restart prompt
    render_text(
        engine,
        "Press R to Restart or Q to Quit",
        UIPosition { x: 960.0, y: 500.0 },
        UIAnchor::Center,
        &UIStyle {
            font_size: 24.0,
            text_color: [1.0, 1.0, 1.0, 1.0],
            text_alignment: TextAlignment::Center,
            ..Default::default()
        },
    )?;
    
    Ok(())
}

// Helper rendering functions (these would interface with the actual rendering engine)
fn render_rectangle(engine: &Engine, position: UIPosition, size: UISize, anchor: UIAnchor, style: &UIStyle) -> Result<(), JsValue> {
    // Implementation would depend on the actual rendering engine
    Ok(())
}

fn render_text(engine: &Engine, text: &str, position: UIPosition, anchor: UIAnchor, style: &UIStyle) -> Result<(), JsValue> {
    // Implementation would depend on the actual rendering engine
    Ok(())
}

fn render_circle(engine: &Engine, position: UIPosition, radius: f32, style: &UIStyle) -> Result<(), JsValue> {
    // Implementation would depend on the actual rendering engine
    Ok(())
}

fn render_image(engine: &Engine, path: &str, position: UIPosition, size: UISize, anchor: UIAnchor, style: &UIStyle) -> Result<(), JsValue> {
    // Implementation would depend on the actual rendering engine
    Ok(())
}

// Default implementations
impl Default for UIStyle {
    fn default() -> Self {
        Self {
            background_color: [0.0, 0.0, 0.0, 0.0],
            border_color: [1.0, 1.0, 1.0, 1.0],
            border_width: 0.0,
            corner_radius: 0.0,
            font_family: "Arial".to_string(),
            font_size: 16.0,
            text_color: [1.0, 1.0, 1.0, 1.0],
            text_alignment: TextAlignment::Left,
            opacity: 1.0,
        }
    }
}

// Удален некорректный impl From<[f32;3]> for [f32;4] (orphan rule)
