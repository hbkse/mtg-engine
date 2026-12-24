use crate::helpers::*;
use crate::ids::SLINKING_SKIRGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Slinking Skirge: Flying
// {2}, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLINKING_SKIRGE,
        "Slinking Skirge",
        "{3}{B}",
        &["Phyrexian", "Imp"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Sacrifice this creature: Draw a card."),
    )
}
