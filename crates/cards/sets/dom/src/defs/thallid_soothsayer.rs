use crate::helpers::*;
use crate::ids::THALLID_SOOTHSAYER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thallid Soothsayer: {2}, Sacrifice a creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALLID_SOOTHSAYER,
        "Thallid Soothsayer",
        "{3}{B}",
        &["Fungus"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(ObjectFilter::creature()),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Sacrifice a creature: Draw a card."),
    )
}
