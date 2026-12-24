use crate::helpers::*;
use crate::ids::ANGEL_OF_RENEWAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Angel of Renewal: Flying
// When this creature enters, you gain 1 life for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_RENEWAL,
        "Angel of Renewal",
        "{5}{W}",
        &["Angel", "Ally"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: count(creatures_you_control()),
        })
        .with_text("When this creature enters, you gain 1 life for each creature you control."),
    )
}
