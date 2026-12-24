use crate::helpers::*;
use crate::ids::DEVKARIN_DISSIDENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Devkarin Dissident: {4}{G}: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVKARIN_DISSIDENT,
        "Devkarin Dissident",
        "{1}{G}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{4}{G}")], vec![], Effect::pump_self(2, 2))
            .with_text("{4}{G}: This creature gets +2/+2 until end of turn."),
    )
}
