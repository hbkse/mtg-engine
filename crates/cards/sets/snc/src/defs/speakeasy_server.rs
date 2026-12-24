use crate::helpers::*;
use crate::ids::SPEAKEASY_SERVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Speakeasy Server: Flying
// When this creature enters, you gain 1 life for each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPEAKEASY_SERVER,
        "Speakeasy Server",
        "{4}{W}",
        &["Bird", "Citizen"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: count(creatures_you_control().other()),
        })
        .with_text(
            "When this creature enters, you gain 1 life for each other creature you control.",
        ),
    )
}
