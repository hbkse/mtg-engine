use crate::helpers::*;
use crate::ids::SKITTER_EEL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Skitter Eel: {2}{U}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKITTER_EEL,
        "Skitter Eel",
        "{3}{U}",
        &["Fish", "Crab"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(vec![Cost::Mana(cost("{2}{U}"))], vec![], Effect::adapt(2))
            .with_text("{2}{U}: Adapt 2."),
    )
}
