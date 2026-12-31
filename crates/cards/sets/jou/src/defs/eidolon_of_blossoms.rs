use crate::helpers::*;
use crate::ids::EIDOLON_OF_BLOSSOMS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Eidolon of Blossoms: Constellation — Whenever this creature or another enchantment you control enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EIDOLON_OF_BLOSSOMS,
        "Eidolon of Blossoms",
        "{2}{G}{G}",
        &["Spirit"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(constellation_with_this(), vec![], Effect::draw(1)).with_text(
            "Constellation — Whenever this creature or another enchantment you control enters, draw a card.",
        ),
    )
}
