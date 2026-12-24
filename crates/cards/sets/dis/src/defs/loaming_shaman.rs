use crate::ids::LOAMING_SHAMAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Loaming Shaman: When this creature enters, target player shuffles any number of target cards from their graveyard into their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOAMING_SHAMAN,
        "Loaming Shaman",
        "{2}{G}",
        &["Centaur", "Shaman"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::player(),
                // Rule 601.2c: any number of targets, from the graveyard of
                // the player chosen as the first target.
                TargetSpec::object(ObjectFilter::card_in_graveyard().controlled_by_target(0))
                    .any_number(),
            ],
            // Rules 701.24c-d: the target player shuffles even if no card
            // is put into the library; "that player" is the target player.
            Effect::ForEachPlayer {
                players: PlayerRef::Target(0),
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::EachTarget,
                    position: LibraryPosition::Shuffled,
                }),
            },
        )
        .with_text("When this creature enters, target player shuffles any number of target cards from their graveyard into their library."),
    )
}
