use crate::helpers::*;
use crate::ids::EARTHSHAKER_DREADMAW;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Earthshaker Dreadmaw: Trample
// When this creature enters, draw a card for each other Dinosaur you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTHSHAKER_DREADMAW,
        "Earthshaker Dreadmaw",
        "{4}{G}{G}",
        &["Dinosaur"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: count(
                ObjectFilter::permanent()
                    .subtype("Dinosaur")
                    .you_control()
                    .other(),
            ),
        })
        .with_text("When this creature enters, draw a card for each other Dinosaur you control."),
    )
}
