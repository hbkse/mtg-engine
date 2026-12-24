use crate::helpers::*;
use crate::ids::NANTUKO_HUSK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nantuko Husk: Sacrifice a creature: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NANTUKO_HUSK,
        "Nantuko Husk",
        "{2}{B}",
        &["Zombie", "Insect"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control())],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Sacrifice a creature: This creature gets +2/+2 until end of turn."),
    )
}
