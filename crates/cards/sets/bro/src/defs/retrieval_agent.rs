use crate::helpers::*;
use crate::ids::RETRIEVAL_AGENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Retrieval Agent: {2}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RETRIEVAL_AGENT,
        "Retrieval Agent",
        "{3}{U}",
        &["Human", "Soldier"],
        2,
        5,
    )
    .with_ability(
        Ability::activated(vec![mana("{2}")], vec![], Effect::pump_self(1, -1))
            .with_text("{2}: This creature gets +1/-1 until end of turn."),
    )
}
