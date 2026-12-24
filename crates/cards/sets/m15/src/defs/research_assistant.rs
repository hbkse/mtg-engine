use crate::helpers::*;
use crate::ids::RESEARCH_ASSISTANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Research Assistant: {3}{U}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESEARCH_ASSISTANT,
        "Research Assistant",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}"), Cost::Tap],
            vec![],
            Effect::seq(vec![Effect::draw(1), discard(1)]),
        )
        .with_text("{3}{U}, {T}: Draw a card, then discard a card."),
    )
}
