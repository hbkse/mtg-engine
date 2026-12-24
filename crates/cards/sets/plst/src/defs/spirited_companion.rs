use crate::ids::SPIRITED_COMPANION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Spirited Companion: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRITED_COMPANION,
        "Spirited Companion",
        "{1}{W}",
        &["Dog"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
