//! Audio system for sound effects and music
//! Author: MiniMax Agent

use wasm_bindgen::JsValue;
use std::collections::HashMap;
use glam::Vec3;
// use kengaai_audio::AudioEngine;

/// Placeholder for AudioEngine
#[derive(Debug)]
pub struct AudioEngine {
    // Empty for now
}

impl AudioEngine {
    pub fn new() -> Result<Self, JsValue> {
        Ok(Self {})
    }
    
    pub fn play_music(&self, _track: &str, _volume: f32) -> Result<(), JsValue> {
        Ok(())
    }
    
    pub fn play_sound(&self, _sound: &str, _volume: f32, _loop_mode: bool, _fade_time: f32) -> Result<(), JsValue> {
        Ok(())
    }
    
    pub fn stop_sound(&self, _source_id: u32) -> Result<(), JsValue> {
        Ok(())
    }
    
    pub fn set_listener_position(&self, _position: Vec3) -> Result<(), JsValue> {
        Ok(())
    }
    
    pub fn stop_music(&self, _fade_time: f32) -> Result<(), JsValue> {
        Ok(())
    }
    
    pub fn set_master_volume(&self, _volume: f32) {
        // TODO: Implement
    }
    
    pub fn set_music_volume(&self, _volume: f32) {
        // TODO: Implement
    }
    
    pub fn set_reverb(&self, _room_size: f32, _damping: f32, _wet_level: f32, _dry_level: f32, _width: f32, _freeze_mode: bool) {
        // TODO: Implement
    }
}

/// Audio manager for handling all audio operations
#[derive(Debug)]
pub struct AudioManager {
    pub audio_engine: AudioEngine,
    pub sound_effects: HashMap<String, SoundEffect>,
    pub music_tracks: HashMap<String, MusicTrack>,
    pub current_music: Option<String>,
    pub master_volume: f32,
    pub sfx_volume: f32,
    pub music_volume: f32,
    pub listener_position: Vec3,
    pub listener_velocity: Vec3,
    pub listener_forward: Vec3,
    pub listener_up: Vec3,
    pub reverb_settings: ReverbSettings,
    pub audio_sources: HashMap<u32, AudioSource>,
    pub next_source_id: u32,
}

/// Sound effect configuration
#[derive(Debug, Clone)]
pub struct SoundEffect {
    pub name: String,
    pub file_path: String,
    pub volume: f32,
    pub pitch: f32,
    pub loop_mode: AudioLoopMode,
    pub is_3d: bool,
    pub min_distance: f32,
    pub max_distance: f32,
    pub rolloff_factor: f32,
    pub category: SoundCategory,
}

/// Music track configuration
#[derive(Debug, Clone)]
pub struct MusicTrack {
    pub name: String,
    pub file_path: String,
    pub volume: f32,
    pub loop_mode: AudioLoopMode,
    pub fade_in_time: f32,
    pub fade_out_time: f32,
    pub bpm: f32,
    pub genre: MusicGenre,
}

/// Audio source for 3D positioned audio
#[derive(Debug, Clone)]
pub struct AudioSource {
    pub id: u32,
    pub sound_name: String,
    pub position: Vec3,
    pub velocity: Vec3,
    pub volume: f32,
    pub pitch: f32,
    pub is_playing: bool,
    pub is_looping: bool,
    pub start_time: f32,
    pub duration: f32,
    pub source_type: AudioSourceType,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AudioLoopMode {
    None,
    Loop,
    PingPong,
}

#[derive(Debug, Clone, Copy)]
pub enum SoundCategory {
    Weapon,
    Footstep,
    Ambient,
    UI,
    Voice,
    Explosion,
    Impact,
    Magic,
    Environment,
}

#[derive(Debug, Clone, Copy)]
pub enum MusicGenre {
    Ambient,
    Action,
    Exploration,
    Combat,
    Menu,
    Cinematic,
}

#[derive(Debug, Clone, Copy)]
pub enum AudioSourceType {
    OneShot,
    Looping,
    Streaming,
}

/// Reverb settings for environmental audio
#[derive(Debug, Clone, Copy)]
pub struct ReverbSettings {
    pub room_size: f32,
    pub damping: f32,
    pub wet_level: f32,
    pub dry_level: f32,
    pub width: f32,
    pub freeze_mode: bool,
}

/// Audio event for triggering sounds
#[derive(Debug, Clone)]
pub struct AudioEvent {
    pub sound_name: String,
    pub position: Option<Vec3>,
    pub volume: f32,
    pub pitch: f32,
    pub delay: f32,
}

impl AudioManager {
    pub fn new() -> Result<Self, JsValue> {
        let audio_engine = AudioEngine::new()?;
        
        Ok(Self {
            audio_engine,
            sound_effects: HashMap::new(),
            music_tracks: HashMap::new(),
            current_music: None,
            master_volume: 1.0,
            sfx_volume: 1.0,
            music_volume: 0.7,
            listener_position: Vec3::ZERO,
            listener_velocity: Vec3::ZERO,
            listener_forward: Vec3::NEG_Z,
            listener_up: Vec3::Y,
            reverb_settings: ReverbSettings::default(),
            audio_sources: HashMap::new(),
            next_source_id: 1,
        })
    }
    
    pub fn load_sounds(&mut self) -> Result<(), JsValue> {
        // Load weapon sounds
        self.add_sound_effect(SoundEffect {
            name: "rifle_shot".to_string(),
            file_path: "assets/audio/weapons/rifle_shot.ogg".to_string(),
            volume: 0.8,
            pitch: 1.0,
            loop_mode: AudioLoopMode::None,
            is_3d: true,
            min_distance: 1.0,
            max_distance: 100.0,
            rolloff_factor: 1.0,
            category: SoundCategory::Weapon,
        });
        
        self.add_sound_effect(SoundEffect {
            name: "shotgun_shot".to_string(),
            file_path: "assets/audio/weapons/shotgun_shot.ogg".to_string(),
            volume: 1.0,
            pitch: 1.0,
            loop_mode: AudioLoopMode::None,
            is_3d: true,
            min_distance: 1.0,
            max_distance: 120.0,
            rolloff_factor: 1.2,
            category: SoundCategory::Weapon,
        });
        
        self.add_sound_effect(SoundEffect {
            name: "rocket_launch".to_string(),
            file_path: "assets/audio/weapons/rocket_launch.ogg".to_string(),
            volume: 1.2,
            pitch: 1.0,
            loop_mode: AudioLoopMode::None,
            is_3d: true,
            min_distance: 2.0,
            max_distance: 200.0,
            rolloff_factor: 0.8,
            category: SoundCategory::Weapon,
        });
        
        // Load explosion sounds
        self.add_sound_effect(SoundEffect {
            name: "explosion_large".to_string(),
            file_path: "assets/audio/explosions/explosion_large.ogg".to_string(),
            volume: 1.5,
            pitch: 1.0,
            loop_mode: AudioLoopMode::None,
            is_3d: true,
            min_distance: 5.0,
            max_distance: 300.0,
            rolloff_factor: 0.6,
            category: SoundCategory::Explosion,
        });
        
        // Load footstep sounds
        self.add_sound_effect(SoundEffect {
            name: "footstep_metal".to_string(),
            file_path: "assets/audio/footsteps/metal_step.ogg".to_string(),
            volume: 0.3,
            pitch: 1.0,
            loop_mode: AudioLoopMode::None,
            is_3d: true,
            min_distance: 0.5,
            max_distance: 15.0,
            rolloff_factor: 2.0,
            category: SoundCategory::Footstep,
        });
        
        // Load UI sounds
        self.add_sound_effect(SoundEffect {
            name: "ui_select".to_string(),
            file_path: "assets/audio/ui/select.ogg".to_string(),
            volume: 0.5,
            pitch: 1.0,
            loop_mode: AudioLoopMode::None,
            is_3d: false,
            min_distance: 0.0,
            max_distance: 0.0,
            rolloff_factor: 0.0,
            category: SoundCategory::UI,
        });
        
        // Load ambient sounds
        self.add_sound_effect(SoundEffect {
            name: "wind_ambient".to_string(),
            file_path: "assets/audio/ambient/wind.ogg".to_string(),
            volume: 0.2,
            pitch: 1.0,
            loop_mode: AudioLoopMode::Loop,
            is_3d: false,
            min_distance: 0.0,
            max_distance: 0.0,
            rolloff_factor: 0.0,
            category: SoundCategory::Ambient,
        });
        
        // Load music tracks
        self.add_music_track(MusicTrack {
            name: "main_theme".to_string(),
            file_path: "assets/audio/music/main_theme.ogg".to_string(),
            volume: 0.6,
            loop_mode: AudioLoopMode::Loop,
            fade_in_time: 2.0,
            fade_out_time: 2.0,
            bpm: 120.0,
            genre: MusicGenre::Menu,
        });
        
        self.add_music_track(MusicTrack {
            name: "combat_intense".to_string(),
            file_path: "assets/audio/music/combat_intense.ogg".to_string(),
            volume: 0.7,
            loop_mode: AudioLoopMode::Loop,
            fade_in_time: 1.0,
            fade_out_time: 1.5,
            bpm: 140.0,
            genre: MusicGenre::Combat,
        });
        
        self.add_music_track(MusicTrack {
            name: "exploration_calm".to_string(),
            file_path: "assets/audio/music/exploration_calm.ogg".to_string(),
            volume: 0.4,
            loop_mode: AudioLoopMode::Loop,
            fade_in_time: 3.0,
            fade_out_time: 3.0,
            bpm: 80.0,
            genre: MusicGenre::Exploration,
        });
        
        Ok(())
    }
    
    pub fn update(&mut self) -> Result<(), JsValue> {
        // Update listener position in audio engine
        self.audio_engine.set_listener_position(self.listener_position)?;
        
        // Update active audio sources
        let current_time = 0.0; // Would get from game time
        self.audio_sources.retain(|_, source| {
            if !source.is_looping && current_time - source.start_time > source.duration {
                false // Remove finished one-shot sounds
            } else {
                true
            }
        });
        
        Ok(())
    }
    
    pub fn play_sound(&mut self, sound_name: &str, position: Option<Vec3>) -> Result<u32, JsValue> {
        if let Some(sound) = self.sound_effects.get(sound_name) {
            let source_id = self.next_source_id;
            self.next_source_id += 1;
            
            let final_volume = sound.volume * self.sfx_volume * self.master_volume;
            
            // Play sound through engine
            self.audio_engine.play_sound(
                &sound.file_path,
                final_volume,
                sound.loop_mode == AudioLoopMode::Loop,
                sound.pitch,
            )?;
            
            // Store audio source info
            let audio_source = AudioSource {
                id: source_id,
                sound_name: sound_name.to_string(),
                position: position.unwrap_or(Vec3::ZERO),
                velocity: Vec3::ZERO,
                volume: final_volume,
                pitch: sound.pitch,
                is_playing: true,
                is_looping: sound.loop_mode == AudioLoopMode::Loop,
                start_time: 0.0, // Would use game time
                duration: 1.0, // Would get from audio file
                source_type: if sound.loop_mode == AudioLoopMode::Loop {
                    AudioSourceType::Looping
                } else {
                    AudioSourceType::OneShot
                },
            };
            
            self.audio_sources.insert(source_id, audio_source);
            
            Ok(source_id)
        } else {
            Err(JsValue::from_str(&format!("Sound '{}' not found", sound_name)))
        }
    }
    
    pub fn play_sound_with_pitch(&mut self, sound_name: &str, position: Option<Vec3>, pitch: f32) -> Result<u32, JsValue> {
        if let Some(mut sound) = self.sound_effects.get(sound_name).cloned() {
            sound.pitch = pitch;
            
            let source_id = self.next_source_id;
            self.next_source_id += 1;
            
            let final_volume = sound.volume * self.sfx_volume * self.master_volume;
            
            self.audio_engine.play_sound(
                &sound.file_path,
                final_volume,
                sound.loop_mode == AudioLoopMode::Loop,
                sound.pitch,
            )?;
            
            let audio_source = AudioSource {
                id: source_id,
                sound_name: sound_name.to_string(),
                position: position.unwrap_or(Vec3::ZERO),
                velocity: Vec3::ZERO,
                volume: final_volume,
                pitch: sound.pitch,
                is_playing: true,
                is_looping: sound.loop_mode == AudioLoopMode::Loop,
                start_time: 0.0,
                duration: 1.0,
                source_type: AudioSourceType::OneShot,
            };
            
            self.audio_sources.insert(source_id, audio_source);
            
            Ok(source_id)
        } else {
            Err(JsValue::from_str(&format!("Sound '{}' not found", sound_name)))
        }
    }
    
    pub fn stop_sound(&mut self, source_id: u32) -> Result<(), JsValue> {
        if let Some(source) = self.audio_sources.get_mut(&source_id) {
            source.is_playing = false;
            self.audio_engine.stop_sound(source_id)?;
            self.audio_sources.remove(&source_id);
        }
        Ok(())
    }
    
    pub fn play_music(&mut self, track_name: &str) -> Result<(), JsValue> {
        // Stop current music if playing
        if let Some(current) = &self.current_music {
            if current != track_name {
                self.stop_music()?;
            } else {
                return Ok(()); // Already playing this track
            }
        }
        
        if let Some(track) = self.music_tracks.get(track_name) {
            let final_volume = track.volume * self.music_volume * self.master_volume;
            
            self.audio_engine.play_music(
                &track.file_path,
                final_volume,
            )?;
            
            self.current_music = Some(track_name.to_string());
            
            log::info!("Playing music: {}", track_name);
        } else {
            return Err(JsValue::from_str(&format!("Music track '{}' not found", track_name)));
        }
        
        Ok(())
    }
    
    pub fn stop_music(&mut self) -> Result<(), JsValue> {
        if let Some(current) = &self.current_music {
            if let Some(track) = self.music_tracks.get(current) {
                self.audio_engine.stop_music(track.fade_out_time)?;
            }
            self.current_music = None;
        }
        Ok(())
    }
    
    pub fn set_master_volume(&mut self, volume: f32) {
        self.master_volume = volume.clamp(0.0, 1.0);
        self.audio_engine.set_master_volume(self.master_volume);
    }
    
    pub fn set_sfx_volume(&mut self, volume: f32) {
        self.sfx_volume = volume.clamp(0.0, 1.0);
    }
    
    pub fn set_music_volume(&mut self, volume: f32) {
        self.music_volume = volume.clamp(0.0, 1.0);
        if self.current_music.is_some() {
            self.audio_engine.set_music_volume(self.music_volume * self.master_volume);
        }
    }
    
    pub fn set_listener_position(&mut self, position: Vec3, velocity: Vec3, forward: Vec3, up: Vec3) {
        self.listener_position = position;
        self.listener_velocity = velocity;
        self.listener_forward = forward.normalize();
        self.listener_up = up.normalize();
    }
    
    pub fn set_reverb(&mut self, settings: ReverbSettings) {
        self.reverb_settings = settings;
        self.audio_engine.set_reverb(
            settings.room_size,
            settings.damping,
            settings.wet_level,
            settings.dry_level,
            settings.width,
            settings.freeze_mode,
        );
    }
    
    pub fn add_sound_effect(&mut self, sound: SoundEffect) {
        self.sound_effects.insert(sound.name.clone(), sound);
    }
    
    pub fn add_music_track(&mut self, track: MusicTrack) {
        self.music_tracks.insert(track.name.clone(), track);
    }
    
    pub fn play_footstep(&mut self, position: Vec3, surface_type: &str) -> Result<(), JsValue> {
        let sound_name = match surface_type {
            "metal" => "footstep_metal",
            "stone" => "footstep_stone",
            "dirt" => "footstep_dirt",
            _ => "footstep_metal", // Default
        };
        
        self.play_sound(sound_name, Some(position))?;
        Ok(())
    }
    
    pub fn play_weapon_sound(&mut self, weapon_type: &str, position: Vec3) -> Result<(), JsValue> {
        let sound_name = match weapon_type {
            "AutoRifle" => "rifle_shot",
            "Shotgun" => "shotgun_shot",
            "RocketLauncher" => "rocket_launch",
            "SniperRifle" => "sniper_shot",
            _ => "rifle_shot", // Default
        };
        
        self.play_sound(sound_name, Some(position))?;
        Ok(())
    }
    
    pub fn play_explosion(&mut self, position: Vec3, size: f32) -> Result<(), JsValue> {
        let sound_name = if size > 10.0 {
            "explosion_large"
        } else {
            "explosion_small"
        };
        
        self.play_sound(sound_name, Some(position))?;
        Ok(())
    }
    
    pub fn play_ui_sound(&mut self, ui_action: &str) -> Result<(), JsValue> {
        let sound_name = match ui_action {
            "select" => "ui_select",
            "back" => "ui_back",
            "confirm" => "ui_confirm",
            "error" => "ui_error",
            _ => "ui_select",
        };
        
        self.play_sound(sound_name, None)?;
        Ok(())
    }
    
    pub fn set_combat_music(&mut self, intensity: f32) -> Result<(), JsValue> {
        let track_name = if intensity > 0.8 {
            "combat_intense"
        } else if intensity > 0.4 {
            "combat_medium"
        } else {
            "exploration_calm"
        };
        
        self.play_music(track_name)
    }
    
    pub fn mute_all(&mut self) {
        self.set_master_volume(0.0);
    }
    
    pub fn unmute_all(&mut self) {
        self.set_master_volume(1.0);
    }
}

impl Default for ReverbSettings {
    fn default() -> Self {
        Self {
            room_size: 0.5,
            damping: 0.5,
            wet_level: 0.3,
            dry_level: 0.7,
            width: 1.0,
            freeze_mode: false,
        }
    }
}

impl ReverbSettings {
    pub fn cathedral() -> Self {
        Self {
            room_size: 1.0,
            damping: 0.2,
            wet_level: 0.8,
            dry_level: 0.5,
            width: 1.0,
            freeze_mode: false,
        }
    }
    
    pub fn cave() -> Self {
        Self {
            room_size: 0.8,
            damping: 0.7,
            wet_level: 0.6,
            dry_level: 0.6,
            width: 0.7,
            freeze_mode: false,
        }
    }
    
    pub fn outdoor() -> Self {
        Self {
            room_size: 0.1,
            damping: 1.0,
            wet_level: 0.1,
            dry_level: 1.0,
            width: 1.0,
            freeze_mode: false,
        }
    }
}
