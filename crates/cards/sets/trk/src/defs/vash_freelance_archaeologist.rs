use crate::helpers::*;
use crate::ids::VASH_FREELANCE_ARCHAEOLOGIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vash, Freelance Archaeologist: At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// Whenever a card leaves your graveyard, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VASH_FREELANCE_ARCHAEOLOGIST,
        "Vash, Freelance Archaeologist",
        "{1}{B}{G}",
        &["Human", "Rogue", "Scientist"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], Effect::surveil(1)).with_text(
            "At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)",
        ),
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::On(card_leaves_your_graveyard()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a card leaves your graveyard, draw a card. This ability triggers only once each turn."),
    )
}
