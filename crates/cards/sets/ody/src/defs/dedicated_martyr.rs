use crate::helpers::*;
use crate::ids::DEDICATED_MARTYR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dedicated Martyr: {W}, Sacrifice this creature: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEDICATED_MARTYR,
        "Dedicated Martyr",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::SacrificeThis],
            vec![],
            Effect::gain_life(3),
        )
        .with_text("{W}, Sacrifice this creature: You gain 3 life."),
    )
}
