use crate::ids::TIGRA_FELINE_FURY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tigra, Feline Fury: Flash
// Trample
// Whenever you gain life, put a +1/+1 counter on Tigra.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIGRA_FELINE_FURY,
        "Tigra, Feline Fury",
        "{1}{G}",
        &["Cat", "Human", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on Tigra."),
    )
}
