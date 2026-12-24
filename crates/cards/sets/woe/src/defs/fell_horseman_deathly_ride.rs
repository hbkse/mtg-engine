use crate::helpers::*;
use crate::ids::FELL_HORSEMAN_DEATHLY_RIDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Fell Horseman: When this creature dies, put it on the bottom of its owner's library.
// // Deathly Ride: Return target creature card from your graveyard to your hand. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FELL_HORSEMAN_DEATHLY_RIDE,
        "Fell Horseman",
        "{3}{B}",
        &["Zombie", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::when_dies(Effect::PutIntoLibrary {
            what: Objects::This,
            position: LibraryPosition::Bottom,
        })
        .with_text("When this creature dies, put it on the bottom of its owner's library."),
    )
    .with_adventure(
        CardDefinition::sorcery(FELL_HORSEMAN_DEATHLY_RIDE, "Deathly Ride", "{1}{B}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
    )
}
