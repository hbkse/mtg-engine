use crate::helpers::*;
use crate::ids::HAZARD_OF_THE_DUNES;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hazard of the Dunes: Reach, trample
// Exhaust — {6}{G}: Put three +1/+1 counters on this creature. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAZARD_OF_THE_DUNES,
        "Hazard of the Dunes",
        "{3}{G}",
        &["Wurm"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Trample])
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{6}{G}"))],
            vec![],
            Effect::plus_one_counters_on_self(3),
            false,
        )
        .with_text("Exhaust — {6}{G}: Put three +1/+1 counters on this creature."),
    )
}
