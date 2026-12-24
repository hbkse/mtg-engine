use crate::ids::LORESCALE_COATL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lorescale Coatl: Whenever you draw a card, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORESCALE_COATL,
        "Lorescale Coatl",
        "{1}{G}{U}",
        &["Snake"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on this creature."),
    )
}
