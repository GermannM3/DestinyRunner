//! Enemy types and configurations
//! Author: MiniMax Agent

use crate::enemies::*;
use crate::combat::*;
use crate::core::*;

/// Enemy type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyType {
    // Fallen faction
    FallenDreg,
    FallenVandal,
    FallenCaptain,
    
    // Cabal faction
    CabalLegionary,
    CabalCenturion,
    CabalColossus,
    
    // Vex faction
    VexGoblin,
    VexMinotaur,
    VexHydra,
    
    // Hive faction
    HiveThrall,
    HiveKnight,
    HiveWizard,
    
    // Scorn faction
    ScornWretch,
    ScornRaider,
    ScornChieftain,
    
    // Boss enemies
    ServitorPrime,
    ArchonPrime,
    VexMind,
}

/// Enemy faction groupings
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyFaction {
    Fallen,
    Cabal,
    Vex,
    Hive,
    Scorn,
    Bosses,
}

impl EnemyType {
    pub fn get_faction(&self) -> EnemyFaction {
        match self {
            EnemyType::FallenDreg | EnemyType::FallenVandal | EnemyType::FallenCaptain => EnemyFaction::Fallen,
            EnemyType::CabalLegionary | EnemyType::CabalCenturion | EnemyType::CabalColossus => EnemyFaction::Cabal,
            EnemyType::VexGoblin | EnemyType::VexMinotaur | EnemyType::VexHydra => EnemyFaction::Vex,
            EnemyType::HiveThrall | EnemyType::HiveKnight | EnemyType::HiveWizard => EnemyFaction::Hive,
            EnemyType::ScornWretch | EnemyType::ScornRaider | EnemyType::ScornChieftain => EnemyFaction::Scorn,
            EnemyType::ServitorPrime | EnemyType::ArchonPrime | EnemyType::VexMind => EnemyFaction::Bosses,
        }
    }
    
    pub fn get_base_stats(&self) -> EnemyStats {
        match self {
            // Fallen faction - agile, medium health
            EnemyType::FallenDreg => EnemyStats {
                damage: 20.0,
                defense: 5.0,
                speed: 6.0,
                detection_range: 25.0,
                attack_range: 15.0,
                accuracy: 0.6,
                reaction_time: 1.2,
                aggression: 0.7,
                intelligence: 0.4,
            },
            EnemyType::FallenVandal => EnemyStats {
                damage: 35.0,
                defense: 10.0,
                speed: 7.0,
                detection_range: 30.0,
                attack_range: 25.0,
                accuracy: 0.75,
                reaction_time: 0.8,
                aggression: 0.8,
                intelligence: 0.6,
            },
            EnemyType::FallenCaptain => EnemyStats {
                damage: 60.0,
                defense: 20.0,
                speed: 8.0,
                detection_range: 40.0,
                attack_range: 30.0,
                accuracy: 0.85,
                reaction_time: 0.5,
                aggression: 0.9,
                intelligence: 0.8,
            },
            
            // Cabal faction - heavy armor, slow but powerful
            EnemyType::CabalLegionary => EnemyStats {
                damage: 40.0,
                defense: 25.0,
                speed: 4.0,
                detection_range: 20.0,
                attack_range: 20.0,
                accuracy: 0.7,
                reaction_time: 1.0,
                aggression: 0.8,
                intelligence: 0.5,
            },
            EnemyType::CabalCenturion => EnemyStats {
                damage: 70.0,
                defense: 40.0,
                speed: 5.0,
                detection_range: 25.0,
                attack_range: 25.0,
                accuracy: 0.8,
                reaction_time: 0.7,
                aggression: 0.9,
                intelligence: 0.7,
            },
            EnemyType::CabalColossus => EnemyStats {
                damage: 120.0,
                defense: 60.0,
                speed: 3.0,
                detection_range: 30.0,
                attack_range: 35.0,
                accuracy: 0.9,
                reaction_time: 0.8,
                aggression: 1.0,
                intelligence: 0.8,
            },
            
            // Vex faction - robotic precision
            EnemyType::VexGoblin => EnemyStats {
                damage: 25.0,
                defense: 15.0,
                speed: 5.0,
                detection_range: 35.0,
                attack_range: 20.0,
                accuracy: 0.8,
                reaction_time: 0.6,
                aggression: 0.6,
                intelligence: 0.7,
            },
            EnemyType::VexMinotaur => EnemyStats {
                damage: 80.0,
                defense: 35.0,
                speed: 6.0,
                detection_range: 40.0,
                attack_range: 25.0,
                accuracy: 0.85,
                reaction_time: 0.4,
                aggression: 0.8,
                intelligence: 0.9,
            },
            EnemyType::VexHydra => EnemyStats {
                damage: 150.0,
                defense: 80.0,
                speed: 7.0,
                detection_range: 50.0,
                attack_range: 40.0,
                accuracy: 0.9,
                reaction_time: 0.3,
                aggression: 0.9,
                intelligence: 1.0,
            },
            
            // Hive faction - dark magic and swarm tactics
            EnemyType::HiveThrall => EnemyStats {
                damage: 15.0,
                defense: 2.0,
                speed: 9.0,
                detection_range: 20.0,
                attack_range: 3.0, // Melee only
                accuracy: 0.9, // Always hit in melee
                reaction_time: 0.5,
                aggression: 1.0,
                intelligence: 0.2,
            },
            EnemyType::HiveKnight => EnemyStats {
                damage: 90.0,
                defense: 45.0,
                speed: 6.0,
                detection_range: 30.0,
                attack_range: 20.0,
                accuracy: 0.8,
                reaction_time: 0.6,
                aggression: 0.9,
                intelligence: 0.6,
            },
            EnemyType::HiveWizard => EnemyStats {
                damage: 50.0,
                defense: 20.0,
                speed: 8.0,
                detection_range: 45.0,
                attack_range: 35.0,
                accuracy: 0.75,
                reaction_time: 0.7,
                aggression: 0.7,
                intelligence: 0.9,
            },
            
            // Scorn faction - corrupted fallen
            EnemyType::ScornWretch => EnemyStats {
                damage: 18.0,
                defense: 3.0,
                speed: 8.0,
                detection_range: 22.0,
                attack_range: 4.0,
                accuracy: 0.7,
                reaction_time: 0.8,
                aggression: 1.0,
                intelligence: 0.3,
            },
            EnemyType::ScornRaider => EnemyStats {
                damage: 45.0,
                defense: 15.0,
                speed: 7.0,
                detection_range: 28.0,
                attack_range: 18.0,
                accuracy: 0.7,
                reaction_time: 0.7,
                aggression: 0.9,
                intelligence: 0.5,
            },
            EnemyType::ScornChieftain => EnemyStats {
                damage: 85.0,
                defense: 30.0,
                speed: 6.0,
                detection_range: 35.0,
                attack_range: 25.0,
                accuracy: 0.8,
                reaction_time: 0.5,
                aggression: 1.0,
                intelligence: 0.7,
            },
            
            // Boss enemies
            EnemyType::ServitorPrime => EnemyStats {
                damage: 200.0,
                defense: 100.0,
                speed: 4.0,
                detection_range: 60.0,
                attack_range: 50.0,
                accuracy: 0.9,
                reaction_time: 0.3,
                aggression: 0.8,
                intelligence: 1.0,
            },
            EnemyType::ArchonPrime => EnemyStats {
                damage: 300.0,
                defense: 150.0,
                speed: 6.0,
                detection_range: 70.0,
                attack_range: 45.0,
                accuracy: 0.95,
                reaction_time: 0.2,
                aggression: 1.0,
                intelligence: 1.0,
            },
            EnemyType::VexMind => EnemyStats {
                damage: 400.0,
                defense: 200.0,
                speed: 5.0,
                detection_range: 80.0,
                attack_range: 60.0,
                accuracy: 1.0,
                reaction_time: 0.1,
                aggression: 0.9,
                intelligence: 1.0,
            },
        }
    }
    
    pub fn get_base_health(&self) -> f32 {
        match self {
            EnemyType::FallenDreg => 80.0,
            EnemyType::FallenVandal => 120.0,
            EnemyType::FallenCaptain => 200.0,
            EnemyType::CabalLegionary => 150.0,
            EnemyType::CabalCenturion => 250.0,
            EnemyType::CabalColossus => 400.0,
            EnemyType::VexGoblin => 100.0,
            EnemyType::VexMinotaur => 300.0,
            EnemyType::VexHydra => 600.0,
            EnemyType::HiveThrall => 50.0,
            EnemyType::HiveKnight => 280.0,
            EnemyType::HiveWizard => 180.0,
            EnemyType::ScornWretch => 60.0,
            EnemyType::ScornRaider => 140.0,
            EnemyType::ScornChieftain => 320.0,
            EnemyType::ServitorPrime => 1500.0,
            EnemyType::ArchonPrime => 2500.0,
            EnemyType::VexMind => 4000.0,
        }
    }
    
    pub fn create_behavior(&self) -> Box<dyn EnemyBehavior> {
        match self {
            // Basic enemies use grunt behavior
            EnemyType::FallenDreg | EnemyType::CabalLegionary | 
            EnemyType::VexGoblin | EnemyType::HiveThrall | EnemyType::ScornWretch => {
                Box::new(GruntBehavior::new())
            },
            
            // Elite enemies use elite behavior
            EnemyType::FallenVandal | EnemyType::FallenCaptain |
            EnemyType::CabalCenturion | EnemyType::VexMinotaur |
            EnemyType::HiveKnight | EnemyType::HiveWizard |
            EnemyType::ScornRaider | EnemyType::ScornChieftain => {
                Box::new(EliteBehavior::new())
            },
            
            // Heavy enemies use elite behavior with modifications
            EnemyType::CabalColossus | EnemyType::VexHydra => {
                Box::new(EliteBehavior::new())
            },
            
            // Boss enemies use boss behavior
            EnemyType::ServitorPrime | EnemyType::ArchonPrime | EnemyType::VexMind => {
                Box::new(BossBehavior::new())
            },
        }
    }
    
    pub fn get_weapons(&self) -> Vec<EnemyWeapon> {
        match self {
            EnemyType::FallenDreg => vec![
                EnemyWeapon {
                    weapon_type: WeaponType::AutoRifle,
                    damage_modifier: 0.7,
                    accuracy_modifier: 0.8,
                    fire_rate_modifier: 1.0,
                    ammo: Some(60),
                }
            ],
            EnemyType::FallenVandal => vec![
                EnemyWeapon {
                    weapon_type: WeaponType::SniperRifle,
                    damage_modifier: 1.0,
                    accuracy_modifier: 1.2,
                    fire_rate_modifier: 0.8,
                    ammo: Some(20),
                }
            ],
            EnemyType::FallenCaptain => vec![
                EnemyWeapon {
                    weapon_type: WeaponType::Shotgun,
                    damage_modifier: 1.3,
                    accuracy_modifier: 1.0,
                    fire_rate_modifier: 1.1,
                    ammo: Some(24),
                },
                EnemyWeapon {
                    weapon_type: WeaponType::Sword,
                    damage_modifier: 1.5,
                    accuracy_modifier: 1.0,
                    fire_rate_modifier: 1.0,
                    ammo: None,
                }
            ],
            EnemyType::CabalLegionary => vec![
                EnemyWeapon {
                    weapon_type: WeaponType::AutoRifle,
                    damage_modifier: 1.2,
                    accuracy_modifier: 0.9,
                    fire_rate_modifier: 0.9,
                    ammo: Some(90),
                }
            ],
            EnemyType::CabalCenturion => vec![
                EnemyWeapon {
                    weapon_type: WeaponType::RocketLauncher,
                    damage_modifier: 1.5,
                    accuracy_modifier: 1.0,
                    fire_rate_modifier: 0.7,
                    ammo: Some(6),
                }
            ],
            EnemyType::HiveThrall => vec![
                EnemyWeapon {
                    weapon_type: WeaponType::Sword, // Claws
                    damage_modifier: 0.8,
                    accuracy_modifier: 1.0,
                    fire_rate_modifier: 2.0,
                    ammo: None,
                }
            ],
            // Add more weapon configurations for other enemy types
            _ => vec![
                EnemyWeapon {
                    weapon_type: WeaponType::AutoRifle,
                    damage_modifier: 1.0,
                    accuracy_modifier: 1.0,
                    fire_rate_modifier: 1.0,
                    ammo: Some(60),
                }
            ],
        }
    }
    
    pub fn get_loot_table(&self) -> LootTable {
        match self {
            EnemyType::FallenDreg | EnemyType::ScornWretch | EnemyType::HiveThrall => {
                LootTable {
                    items: vec![
                        LootItem {
                            item_type: ItemType::Ammo(WeaponType::AutoRifle),
                            drop_chance: 0.3,
                            quantity_min: 10,
                            quantity_max: 20,
                        },
                        LootItem {
                            item_type: ItemType::Currency,
                            drop_chance: 0.5,
                            quantity_min: 1,
                            quantity_max: 3,
                        },
                    ],
                    guaranteed_drops: vec![],
                }
            },
            EnemyType::FallenCaptain | EnemyType::CabalCenturion | EnemyType::HiveKnight => {
                LootTable {
                    items: vec![
                        LootItem {
                            item_type: ItemType::Health,
                            drop_chance: 0.4,
                            quantity_min: 1,
                            quantity_max: 1,
                        },
                        LootItem {
                            item_type: ItemType::Weapon(WeaponType::PulseRifle),
                            drop_chance: 0.1,
                            quantity_min: 1,
                            quantity_max: 1,
                        },
                        LootItem {
                            item_type: ItemType::Currency,
                            drop_chance: 0.8,
                            quantity_min: 5,
                            quantity_max: 15,
                        },
                    ],
                    guaranteed_drops: vec![
                        LootItem {
                            item_type: ItemType::Currency,
                            drop_chance: 1.0,
                            quantity_min: 10,
                            quantity_max: 10,
                        },
                    ],
                }
            },
            // Boss loot tables
            EnemyType::ServitorPrime | EnemyType::ArchonPrime | EnemyType::VexMind => {
                LootTable {
                    items: vec![
                        LootItem {
                            item_type: ItemType::Weapon(WeaponType::RocketLauncher),
                            drop_chance: 0.3,
                            quantity_min: 1,
                            quantity_max: 1,
                        },
                        LootItem {
                            item_type: ItemType::Armor,
                            drop_chance: 0.5,
                            quantity_min: 1,
                            quantity_max: 1,
                        },
                    ],
                    guaranteed_drops: vec![
                        LootItem {
                            item_type: ItemType::Currency,
                            drop_chance: 1.0,
                            quantity_min: 100,
                            quantity_max: 200,
                        },
                        LootItem {
                            item_type: ItemType::Health,
                            drop_chance: 1.0,
                            quantity_min: 3,
                            quantity_max: 5,
                        },
                    ],
                }
            },
            _ => {
                LootTable {
                    items: vec![
                        LootItem {
                            item_type: ItemType::Currency,
                            drop_chance: 0.6,
                            quantity_min: 2,
                            quantity_max: 8,
                        },
                    ],
                    guaranteed_drops: vec![],
                }
            }
        }
    }
    
    pub fn get_experience_reward(&self) -> u32 {
        match self {
            EnemyType::FallenDreg | EnemyType::ScornWretch | EnemyType::HiveThrall => 10,
            EnemyType::FallenVandal | EnemyType::CabalLegionary | EnemyType::VexGoblin | EnemyType::ScornRaider => 25,
            EnemyType::FallenCaptain | EnemyType::CabalCenturion | EnemyType::VexMinotaur | 
            EnemyType::HiveKnight | EnemyType::HiveWizard | EnemyType::ScornChieftain => 50,
            EnemyType::CabalColossus | EnemyType::VexHydra => 75,
            EnemyType::ServitorPrime => 200,
            EnemyType::ArchonPrime => 400,
            EnemyType::VexMind => 600,
        }
    }
    
    pub fn display_name(&self) -> &'static str {
        match self {
            EnemyType::FallenDreg => "Fallen Dreg",
            EnemyType::FallenVandal => "Fallen Vandal",
            EnemyType::FallenCaptain => "Fallen Captain",
            EnemyType::CabalLegionary => "Cabal Legionary",
            EnemyType::CabalCenturion => "Cabal Centurion",
            EnemyType::CabalColossus => "Cabal Colossus",
            EnemyType::VexGoblin => "Vex Goblin",
            EnemyType::VexMinotaur => "Vex Minotaur",
            EnemyType::VexHydra => "Vex Hydra",
            EnemyType::HiveThrall => "Hive Thrall",
            EnemyType::HiveKnight => "Hive Knight",
            EnemyType::HiveWizard => "Hive Wizard",
            EnemyType::ScornWretch => "Scorn Wretch",
            EnemyType::ScornRaider => "Scorn Raider",
            EnemyType::ScornChieftain => "Scorn Chieftain",
            EnemyType::ServitorPrime => "Servitor Prime",
            EnemyType::ArchonPrime => "Archon Prime",
            EnemyType::VexMind => "Vex Mind",
        }
    }
    
    pub fn is_boss(&self) -> bool {
        matches!(self, EnemyType::ServitorPrime | EnemyType::ArchonPrime | EnemyType::VexMind)
    }
    
    pub fn is_elite(&self) -> bool {
        matches!(self, 
            EnemyType::FallenCaptain | EnemyType::CabalCenturion | EnemyType::VexMinotaur |
            EnemyType::HiveKnight | EnemyType::HiveWizard | EnemyType::ScornChieftain |
            EnemyType::CabalColossus | EnemyType::VexHydra
        )
    }
    
    pub fn get_threat_level(&self) -> u32 {
        match self {
            EnemyType::FallenDreg | EnemyType::ScornWretch | EnemyType::HiveThrall => 1,
            EnemyType::FallenVandal | EnemyType::CabalLegionary | EnemyType::VexGoblin | EnemyType::ScornRaider => 2,
            EnemyType::FallenCaptain | EnemyType::CabalCenturion | EnemyType::VexMinotaur | 
            EnemyType::HiveKnight | EnemyType::HiveWizard | EnemyType::ScornChieftain => 3,
            EnemyType::CabalColossus | EnemyType::VexHydra => 4,
            EnemyType::ServitorPrime => 8,
            EnemyType::ArchonPrime => 10,
            EnemyType::VexMind => 15,
        }
    }
}

impl EnemyFaction {
    pub fn get_common_enemies(&self) -> Vec<EnemyType> {
        match self {
            EnemyFaction::Fallen => vec![EnemyType::FallenDreg, EnemyType::FallenVandal],
            EnemyFaction::Cabal => vec![EnemyType::CabalLegionary],
            EnemyFaction::Vex => vec![EnemyType::VexGoblin],
            EnemyFaction::Hive => vec![EnemyType::HiveThrall],
            EnemyFaction::Scorn => vec![EnemyType::ScornWretch, EnemyType::ScornRaider],
            EnemyFaction::Bosses => vec![],
        }
    }
    
    pub fn get_elite_enemies(&self) -> Vec<EnemyType> {
        match self {
            EnemyFaction::Fallen => vec![EnemyType::FallenCaptain],
            EnemyFaction::Cabal => vec![EnemyType::CabalCenturion, EnemyType::CabalColossus],
            EnemyFaction::Vex => vec![EnemyType::VexMinotaur, EnemyType::VexHydra],
            EnemyFaction::Hive => vec![EnemyType::HiveKnight, EnemyType::HiveWizard],
            EnemyFaction::Scorn => vec![EnemyType::ScornChieftain],
            EnemyFaction::Bosses => vec![EnemyType::ServitorPrime, EnemyType::ArchonPrime, EnemyType::VexMind],
        }
    }
    
    pub fn display_name(&self) -> &'static str {
        match self {
            EnemyFaction::Fallen => "Fallen",
            EnemyFaction::Cabal => "Cabal",
            EnemyFaction::Vex => "Vex",
            EnemyFaction::Hive => "Hive",
            EnemyFaction::Scorn => "Scorn",
            EnemyFaction::Bosses => "Bosses",
        }
    }
    
    pub fn get_color_theme(&self) -> [f32; 3] {
        match self {
            EnemyFaction::Fallen => [0.6, 0.8, 1.0], // Light blue
            EnemyFaction::Cabal => [0.8, 0.3, 0.2], // Red
            EnemyFaction::Vex => [0.9, 0.9, 0.1], // Yellow
            EnemyFaction::Hive => [0.2, 0.8, 0.2], // Green
            EnemyFaction::Scorn => [0.6, 0.2, 0.8], // Purple
            EnemyFaction::Bosses => [1.0, 0.5, 0.0], // Orange
        }
    }
}
