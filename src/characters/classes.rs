//! Character class definitions and specializations
//! Author: MiniMax Agent

use crate::core::*;
use crate::characters::*;
use glam::Vec3;

/// Class-specific bonuses and traits
#[derive(Debug, Clone)]
pub struct ClassTraits {
    pub health_modifier: f32,
    pub damage_modifier: f32,
    pub speed_modifier: f32,
    pub ability_power_modifier: f32,
    pub special_traits: Vec<SpecialTrait>,
}

#[derive(Debug, Clone)]
pub enum SpecialTrait {
    HealthRegeneration(f32), // HP per second
    IncreasedJumpHeight(f32), // Multiplier
    ReducedFallDamage(f32), // Damage reduction percentage
    EnhancedMelee(f32), // Damage multiplier
    EnergyShields(f32), // Shield amount
    StealthDetection(f32), // Detection range
}

impl CharacterClass {
    /// Get class-specific traits and bonuses
    pub fn get_traits(&self) -> ClassTraits {
        match self {
            CharacterClass::Titan => ClassTraits {
                health_modifier: 1.5,
                damage_modifier: 1.2,
                speed_modifier: 0.8,
                ability_power_modifier: 1.0,
                special_traits: vec![
                    SpecialTrait::EnhancedMelee(1.5),
                    SpecialTrait::ReducedFallDamage(0.5),
                    SpecialTrait::EnergyShields(50.0),
                ],
            },
            CharacterClass::Warlock => ClassTraits {
                health_modifier: 0.8,
                damage_modifier: 1.0,
                speed_modifier: 1.0,
                ability_power_modifier: 1.5,
                special_traits: vec![
                    SpecialTrait::HealthRegeneration(3.0),
                    SpecialTrait::EnergyShields(75.0),
                ],
            },
            CharacterClass::Hunter => ClassTraits {
                health_modifier: 1.0,
                damage_modifier: 1.1,
                speed_modifier: 1.3,
                ability_power_modifier: 1.1,
                special_traits: vec![
                    SpecialTrait::IncreasedJumpHeight(1.5),
                    SpecialTrait::ReducedFallDamage(0.3),
                    SpecialTrait::StealthDetection(15.0),
                ],
            },
        }
    }
    
    /// Get class display name
    pub fn display_name(&self) -> &'static str {
        match self {
            CharacterClass::Titan => "Titan",
            CharacterClass::Warlock => "Warlock",
            CharacterClass::Hunter => "Hunter",
        }
    }
    
    /// Get class description
    pub fn description(&self) -> &'static str {
        match self {
            CharacterClass::Titan => "Heavy armor class focused on defense and close combat. Titans are the stalwart defenders of humanity, wielding devastating melee abilities and protective barriers.",
            CharacterClass::Warlock => "Magic-based class with versatile abilities. Warlocks harness the power of the Light to cast devastating spells and support their allies with healing abilities.",
            CharacterClass::Hunter => "Agile class focused on mobility and precision. Hunters are swift and deadly, capable of incredible feats of agility and precise long-range combat.",
        }
    }
    
    /// Get primary ability names for this class
    pub fn primary_abilities(&self) -> [&'static str; 3] {
        match self {
            CharacterClass::Titan => ["Shield Bash", "Barrier Shield", "Thunder Clap"],
            CharacterClass::Warlock => ["Nova Bomb", "Healing Rift", "Blink"],
            CharacterClass::Hunter => ["Triple Jump", "Stealth Cloak", "Precision Strike"],
        }
    }
    
    /// Get class color theme (RGB)
    pub fn color_theme(&self) -> [f32; 3] {
        match self {
            CharacterClass::Titan => [0.8, 0.2, 0.2], // Red
            CharacterClass::Warlock => [0.3, 0.3, 0.9], // Blue
            CharacterClass::Hunter => [0.2, 0.8, 0.3], // Green
        }
    }
    
    /// Get recommended weapons for this class
    pub fn recommended_weapons(&self) -> Vec<crate::combat::WeaponType> {
        match self {
            CharacterClass::Titan => vec![
                crate::combat::WeaponType::AutoRifle,
                crate::combat::WeaponType::Shotgun,
                crate::combat::WeaponType::Sword,
            ],
            CharacterClass::Warlock => vec![
                crate::combat::WeaponType::PulseRifle,
                crate::combat::WeaponType::FusionRifle,
                crate::combat::WeaponType::RocketLauncher,
            ],
            CharacterClass::Hunter => vec![
                crate::combat::WeaponType::HandCannon,
                crate::combat::WeaponType::SniperRifle,
                crate::combat::WeaponType::Bow,
            ],
        }
    }
    
    /// Get starting equipment
    pub fn starting_equipment(&self) -> StartingEquipment {
        match self {
            CharacterClass::Titan => StartingEquipment {
                primary_weapon: crate::combat::WeaponType::AutoRifle,
                secondary_weapon: crate::combat::WeaponType::Shotgun,
                heavy_weapon: crate::combat::WeaponType::Sword,
                armor_rating: 150,
                special_item: "Titan Mark".to_string(),
            },
            CharacterClass::Warlock => StartingEquipment {
                primary_weapon: crate::combat::WeaponType::PulseRifle,
                secondary_weapon: crate::combat::WeaponType::FusionRifle,
                heavy_weapon: crate::combat::WeaponType::RocketLauncher,
                armor_rating: 100,
                special_item: "Warlock Bond".to_string(),
            },
            CharacterClass::Hunter => StartingEquipment {
                primary_weapon: crate::combat::WeaponType::HandCannon,
                secondary_weapon: crate::combat::WeaponType::SniperRifle,
                heavy_weapon: crate::combat::WeaponType::Bow,
                armor_rating: 120,
                special_item: "Hunter Cloak".to_string(),
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct StartingEquipment {
    pub primary_weapon: crate::combat::WeaponType,
    pub secondary_weapon: crate::combat::WeaponType,
    pub heavy_weapon: crate::combat::WeaponType,
    pub armor_rating: u32,
    pub special_item: String,
}

/// Class progression system
#[derive(Debug, Clone)]
pub struct ClassProgression {
    pub level: u32,
    pub experience: u32,
    pub skill_points: u32,
    pub unlocked_abilities: Vec<String>,
    pub stat_bonuses: CharacterStats,
}

impl ClassProgression {
    pub fn new() -> Self {
        Self {
            level: 1,
            experience: 0,
            skill_points: 0,
            unlocked_abilities: Vec::new(),
            stat_bonuses: CharacterStats::default(),
        }
    }
    
    pub fn add_experience(&mut self, exp: u32) -> bool {
        self.experience += exp;
        
        let required_exp = self.level * 100 + self.level * self.level * 50;
        if self.experience >= required_exp {
            self.level_up();
            return true;
        }
        false
    }
    
    fn level_up(&mut self) {
        self.level += 1;
        self.experience = 0;
        self.skill_points += 1;
        
        // Unlock abilities at certain levels
        match self.level {
            5 => self.unlocked_abilities.push("Enhanced Ability I".to_string()),
            10 => self.unlocked_abilities.push("Enhanced Ability II".to_string()),
            15 => self.unlocked_abilities.push("Ultimate Ability".to_string()),
            20 => self.unlocked_abilities.push("Master Class Trait".to_string()),
            _ => {}
        }
    }
    
    pub fn can_use_ability(&self, ability_name: &str) -> bool {
        self.unlocked_abilities.contains(&ability_name.to_string()) || self.level >= 1
    }
}

/// Subclass specializations for each main class
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitanSubclass {
    Striker,      // Arc-based, lightning abilities
    Sentinel,     // Void-based, defensive abilities
    Sunbreaker,   // Solar-based, hammer abilities
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarlockSubclass {
    Stormcaller,  // Arc-based, lightning abilities
    Voidwalker,   // Void-based, energy abilities
    Dawnblade,    // Solar-based, sword abilities
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HunterSubclass {
    Arcstrider,   // Arc-based, staff abilities
    Nightstalker, // Void-based, stealth abilities
    Gunslinger,   // Solar-based, gun abilities
}

#[derive(Debug, Clone, Copy)]
pub enum Subclass {
    Titan(TitanSubclass),
    Warlock(WarlockSubclass),
    Hunter(HunterSubclass),
}

impl Subclass {
    pub fn name(&self) -> &'static str {
        match self {
            Subclass::Titan(TitanSubclass::Striker) => "Striker",
            Subclass::Titan(TitanSubclass::Sentinel) => "Sentinel",
            Subclass::Titan(TitanSubclass::Sunbreaker) => "Sunbreaker",
            Subclass::Warlock(WarlockSubclass::Stormcaller) => "Stormcaller",
            Subclass::Warlock(WarlockSubclass::Voidwalker) => "Voidwalker",
            Subclass::Warlock(WarlockSubclass::Dawnblade) => "Dawnblade",
            Subclass::Hunter(HunterSubclass::Arcstrider) => "Arcstrider",
            Subclass::Hunter(HunterSubclass::Nightstalker) => "Nightstalker",
            Subclass::Hunter(HunterSubclass::Gunslinger) => "Gunslinger",
        }
    }
    
    pub fn element(&self) -> Element {
        match self {
            Subclass::Titan(TitanSubclass::Striker) => Element::Arc,
            Subclass::Titan(TitanSubclass::Sentinel) => Element::Void,
            Subclass::Titan(TitanSubclass::Sunbreaker) => Element::Solar,
            Subclass::Warlock(WarlockSubclass::Stormcaller) => Element::Arc,
            Subclass::Warlock(WarlockSubclass::Voidwalker) => Element::Void,
            Subclass::Warlock(WarlockSubclass::Dawnblade) => Element::Solar,
            Subclass::Hunter(HunterSubclass::Arcstrider) => Element::Arc,
            Subclass::Hunter(HunterSubclass::Nightstalker) => Element::Void,
            Subclass::Hunter(HunterSubclass::Gunslinger) => Element::Solar,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element {
    Arc,    // Lightning/Electric
    Solar,  // Fire/Heat
    Void,   // Dark/Energy
}

impl Element {
    pub fn color(&self) -> [f32; 3] {
        match self {
            Element::Arc => [0.2, 0.8, 1.0],   // Electric blue
            Element::Solar => [1.0, 0.5, 0.0], // Orange
            Element::Void => [0.5, 0.0, 0.8],  // Purple
        }
    }
    
    pub fn damage_type(&self) -> &'static str {
        match self {
            Element::Arc => "Lightning",
            Element::Solar => "Burn",
            Element::Void => "Energy Drain",
        }
    }
}
