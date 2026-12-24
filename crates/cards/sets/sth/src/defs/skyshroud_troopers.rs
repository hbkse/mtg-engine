use crate::ids::SKYSHROUD_TROOPERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Skyshroud Troopers: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHROUD_TROOPERS,
        "Skyshroud Troopers",
        "{3}{G}",
        &["Elf", "Druid", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
}
