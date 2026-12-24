use crate::helpers::*;
use crate::ids::IRIDESCENT_BLADEMASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Iridescent Blademaster: {3}{G}: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRIDESCENT_BLADEMASTER,
        "Iridescent Blademaster",
        "{1}{G}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{G}")], vec![], Effect::pump_self(2, 2))
            .with_text("{3}{G}: This creature gets +2/+2 until end of turn."),
    )
}
