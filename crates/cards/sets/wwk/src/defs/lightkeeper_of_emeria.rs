use crate::helpers::*;
use crate::ids::LIGHTKEEPER_OF_EMERIA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Lightkeeper of Emeria: Multikicker {W} (You may pay an additional {W} any number of times as you cast this spell.)
// Flying
// When this creature enters, you gain 2 life for each time it was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTKEEPER_OF_EMERIA,
        "Lightkeeper of Emeria",
        "{3}{W}",
        &["Angel"],
        2,
        4,
    )
    .with_ability(Ability::multikicker("{W}"))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(Box::new(times_kicked()), 2),
        })
        .with_text("When this creature enters, you gain 2 life for each time it was kicked."),
    )
}
