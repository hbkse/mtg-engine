use crate::helpers::*;
use crate::ids::MYSTIC_ARCHAEOLOGIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mystic Archaeologist: {3}{U}{U}: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYSTIC_ARCHAEOLOGIST,
        "Mystic Archaeologist",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{U}{U}")], vec![], Effect::draw(2))
            .with_text("{3}{U}{U}: Draw two cards."),
    )
}
