use crate::helpers::*;
use crate::ids::SOULREAPER_OF_MOGIS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Soulreaper of Mogis: {2}{B}, Sacrifice a creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULREAPER_OF_MOGIS,
        "Soulreaper of Mogis",
        "{2}{B}",
        &["Minotaur", "Shaman"],
        2,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}{B}, Sacrifice a creature: Draw a card."),
    )
}
