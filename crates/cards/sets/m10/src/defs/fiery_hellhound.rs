use crate::helpers::*;
use crate::ids::FIERY_HELLHOUND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fiery Hellhound: {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIERY_HELLHOUND,
        "Fiery Hellhound",
        "{1}{R}{R}",
        &["Elemental", "Dog"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
