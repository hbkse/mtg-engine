use crate::helpers::*;
use crate::ids::FALLEN_ANGEL;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fallen Angel: Flying
// Sacrifice a creature: This creature gets +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FALLEN_ANGEL, "Fallen Angel", "{3}{B}{B}", &["Angel"], 3, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(creatures_you_control())],
                vec![],
                Effect::pump_self(2, 1),
            )
            .with_text("Sacrifice a creature: This creature gets +2/+1 until end of turn."),
        )
}
