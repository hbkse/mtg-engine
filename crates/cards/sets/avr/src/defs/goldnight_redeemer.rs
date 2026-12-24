use crate::helpers::*;
use crate::ids::GOLDNIGHT_REDEEMER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Goldnight Redeemer: Flying
// When this creature enters, you gain 2 life for each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLDNIGHT_REDEEMER,
        "Goldnight Redeemer",
        "{4}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(Box::new(count(creatures_you_control().other())), 2),
        })
        .with_text(
            "When this creature enters, you gain 2 life for each other creature you control.",
        ),
    )
}
