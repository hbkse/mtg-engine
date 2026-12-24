use crate::helpers::*;
use crate::ids::THOUGHT_COURIER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Thought Courier: {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHT_COURIER,
        "Thought Courier",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![Effect::draw(1), discard_for(1, PlayerRef::Controller)]),
        )
        .with_text("{T}: Draw a card, then discard a card."),
    )
}
