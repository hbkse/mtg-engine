use crate::helpers::*;
use crate::ids::AVEN_GAGGLEMASTER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Aven Gagglemaster: Flying
// When this creature enters, you gain 2 life for each creature you control with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_GAGGLEMASTER,
        "Aven Gagglemaster",
        "{3}{W}{W}",
        &["Bird", "Warrior"],
        4,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(
                Box::new(count(creatures_you_control().with_keyword(Flying))),
                2,
            ),
        })
        .with_text(
            "When this creature enters, you gain 2 life for each creature you control with flying.",
        ),
    )
}
