use crate::ids::GNARLBACK_RHINO;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gnarlback Rhino: Trample. Whenever you cast a spell that targets this creature, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GNARLBACK_RHINO,
        "Gnarlback Rhino",
        "{2}{G}{G}",
        &["Rhino"],
        4,
        4,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a spell that targets this creature, draw a card."),
    )
}
