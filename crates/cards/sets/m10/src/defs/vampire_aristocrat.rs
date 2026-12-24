use crate::helpers::*;
use crate::ids::VAMPIRE_ARISTOCRAT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vampire Aristocrat: Sacrifice a creature: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_ARISTOCRAT,
        "Vampire Aristocrat",
        "{2}{B}",
        &["Vampire", "Rogue", "Noble"],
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
