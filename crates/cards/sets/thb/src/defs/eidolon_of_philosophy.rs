use crate::helpers::*;
use crate::ids::EIDOLON_OF_PHILOSOPHY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Eidolon of Philosophy: {6}{U}, Sacrifice this creature: Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EIDOLON_OF_PHILOSOPHY,
        "Eidolon of Philosophy",
        "{U}",
        &["Spirit"],
        1,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::activated(
            vec![mana("{6}{U}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(3),
        )
        .with_text("{6}{U}, Sacrifice this creature: Draw three cards."),
    )
}
