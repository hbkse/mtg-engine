use crate::helpers::*;
use crate::ids::QARSI_HIGH_PRIEST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Qarsi High Priest: {1}{B}, {T}, Sacrifice another creature: Manifest the top card of your library. (Put that card onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QARSI_HIGH_PRIEST,
        "Qarsi High Priest",
        "{B}",
        &["Human", "Cleric"],
        0,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::manifest_top(1),
        )
        .with_text(
            "{1}{B}, {T}, Sacrifice another creature: Manifest the top card of your library.",
        ),
    )
}
