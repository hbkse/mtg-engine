use crate::helpers::*;
use crate::ids::ROIL_CARTOGRAPHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Roil Cartographer: Landfall — Whenever a land you control enters, you get {E} (an energy counter).
// {T}, Pay six {E}: Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROIL_CARTOGRAPHER,
        "Roil Cartographer",
        "{1}{U}",
        &["Merfolk", "Rogue"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::energy(PlayerRef::Controller, 1)).with_text(
            "Landfall — Whenever a land you control enters, you get {E} (an energy counter).",
        ),
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap, Cost::PayEnergy(6)], vec![], Effect::draw(3))
            .with_text("{T}, Pay six {E}: Draw three cards."),
    )
}
