use crate::helpers::*;
use crate::ids::RIDDLESMITH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Riddlesmith: Whenever you cast an artifact spell, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIDDLESMITH,
        "Riddlesmith",
        "{1}{U}",
        &["Human", "Artificer"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
            vec![],
            may_draw_then_discard(),
        )
        .with_text(
            "Whenever you cast an artifact spell, you may draw a card. If you do, discard a card.",
        ),
    )
}
