use crate::helpers::*;
use crate::ids::ARCHITECT_OF_THE_UNTAMED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Architect of the Untamed: Landfall — Whenever a land you control enters, you get {E} (an energy counter).
// Pay eight {E}: Create a 6/6 colorless Beast artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHITECT_OF_THE_UNTAMED,
        "Architect of the Untamed",
        "{2}{G}",
        &["Elf", "Artificer", "Druid"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::energy(PlayerRef::Controller, 1)).with_text(
            "Landfall — Whenever a land you control enters, you get {E} (an energy counter).",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayEnergy(8)],
            vec![],
            Effect::create_tokens(token("kld", token_ids::BEAST_6_6_COLORLESS), 1),
        )
        .with_text("Pay eight {E}: Create a 6/6 colorless Beast artifact creature token."),
    )
}
