use crate::helpers::*;
use crate::ids::LUMINOLLUSK;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Luminollusk: Deathtouch
// Vivid — When this creature enters, you gain life equal to the number of colors among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUMINOLLUSK,
        "Luminollusk",
        "{3}{G}",
        &["Elemental"],
        2,
        4,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: vivid(),
        })
        .with_text("Vivid — When this creature enters, you gain life equal to the number of colors among permanents you control."),
    )
}
