use crate::helpers::*;
use crate::ids::KRONCH_WRANGLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kronch Wrangler: Trample
// Whenever a creature you control with power 4 or greater enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRONCH_WRANGLER,
        "Kronch Wrangler",
        "{1}{G}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().min_power(4)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a creature you control with power 4 or greater enters, put a +1/+1 counter on this creature."),
    )
}
