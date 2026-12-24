use crate::ids::TRITON_FORTUNE_HUNTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Triton Fortune Hunter: Heroic — Whenever you cast a spell that targets this creature, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRITON_FORTUNE_HUNTER,
        "Triton Fortune Hunter",
        "{2}{U}",
        &["Merfolk", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, draw a card."),
    )
}
