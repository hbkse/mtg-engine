use crate::ids::CLINQUANT_SKYMAGE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Clinquant Skymage: Flying. Whenever you draw a card, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLINQUANT_SKYMAGE,
        "Clinquant Skymage",
        "{3}{U}",
        &["Bird", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on this creature."),
    )
}
