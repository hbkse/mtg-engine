use crate::ids::RAKDOS_HEADLINER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::ResolutionCost;

// Rakdos Headliner: Haste
// Echo—Discard a card. (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_HEADLINER,
        "Rakdos Headliner",
        "{B}{R}",
        &["Devil"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::echo_with(
        ResolutionCost::Discard { count: 1 },
        "Echo—Discard a card.",
    ))
}
