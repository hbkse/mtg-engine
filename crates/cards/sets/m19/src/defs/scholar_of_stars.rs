use crate::helpers::*;
use crate::ids::SCHOLAR_OF_STARS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Scholar of Stars: When this creature enters, if you control an artifact, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCHOLAR_OF_STARS,
        "Scholar of Stars",
        "{3}{U}",
        &["Human", "Artificer"],
        3,
        2,
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(ObjectFilter::permanent().with_type(Artifact), 1),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this creature enters, if you control an artifact, draw a card."),
    )
}
