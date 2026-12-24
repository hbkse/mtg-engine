use crate::helpers::*;
use crate::ids::ILLVOI_GALEBLADE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Illvoi Galeblade: Flash
// Flying
// {2}, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILLVOI_GALEBLADE,
        "Illvoi Galeblade",
        "{U}",
        &["Jellyfish", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Sacrifice this creature: Draw a card."),
    )
}
