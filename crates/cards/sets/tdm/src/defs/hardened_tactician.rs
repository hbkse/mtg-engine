use crate::helpers::*;
use crate::ids::HARDENED_TACTICIAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Hardened Tactician: {1}, Sacrifice a token: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARDENED_TACTICIAN,
        "Hardened Tactician",
        "{1}{W}{B}",
        &["Human", "Warrior"],
        2,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().token(true)),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}, Sacrifice a token: Draw a card."),
    )
}
