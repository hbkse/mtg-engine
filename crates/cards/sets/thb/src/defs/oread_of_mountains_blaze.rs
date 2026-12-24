use crate::helpers::*;
use crate::ids::OREAD_OF_MOUNTAINS_BLAZE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Oread of Mountain's Blaze: {2}{R}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OREAD_OF_MOUNTAINS_BLAZE,
        "Oread of Mountain's Blaze",
        "{1}{R}",
        &["Nymph"],
        1,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::DiscardCard],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}{R}, Discard a card: Draw a card."),
    )
}
