use crate::helpers::*;
use crate::ids::SPECTRAL_SAILOR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spectral Sailor: Flash. Flying. {3}{U}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTRAL_SAILOR,
        "Spectral Sailor",
        "{U}",
        &["Spirit", "Pirate"],
        1,
        1,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::activated(vec![mana("{3}{U}")], vec![], Effect::draw(1))
            .with_text("{3}{U}: Draw a card."),
    )
}
