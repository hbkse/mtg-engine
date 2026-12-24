use crate::ids::PEST_MASCOT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pest Mascot: Trample
// Whenever you gain life, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEST_MASCOT,
        "Pest Mascot",
        "{1}{B}{G}",
        &["Pest", "Ape"],
        2,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on this creature."),
    )
}
