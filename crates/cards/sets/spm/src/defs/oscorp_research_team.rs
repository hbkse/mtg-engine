use crate::helpers::*;
use crate::ids::OSCORP_RESEARCH_TEAM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Oscorp Research Team: {6}{U}: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OSCORP_RESEARCH_TEAM,
        "Oscorp Research Team",
        "{3}{U}",
        &["Human", "Scientist"],
        1,
        5,
    )
    .with_ability(
        Ability::activated(vec![mana("{6}{U}")], vec![], Effect::draw(2))
            .with_text("{6}{U}: Draw two cards."),
    )
}
