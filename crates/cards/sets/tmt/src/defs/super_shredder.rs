use crate::ids::SUPER_SHREDDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Super Shredder: Menace
// Whenever another permanent leaves the battlefield, put a +1/+1 counter on Super Shredder.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUPER_SHREDDER,
        "Super Shredder",
        "{1}{B}",
        &["Mutant", "Ninja", "Human"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::permanent().other()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever another permanent leaves the battlefield, put a +1/+1 counter on Super Shredder."),
    )
}
