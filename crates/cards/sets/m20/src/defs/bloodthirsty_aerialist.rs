use crate::ids::BLOODTHIRSTY_AERIALIST;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bloodthirsty Aerialist: Flying
// Whenever you gain life, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODTHIRSTY_AERIALIST,
        "Bloodthirsty Aerialist",
        "{1}{B}{B}",
        &["Vampire", "Rogue"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on this creature."),
    )
}
