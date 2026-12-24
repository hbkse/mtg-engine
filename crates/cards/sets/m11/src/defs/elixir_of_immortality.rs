use crate::helpers::*;
use crate::ids::ELIXIR_OF_IMMORTALITY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Elixir of Immortality: {2}, {T}: You gain 5 life. Shuffle this artifact and your graveyard into their owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ELIXIR_OF_IMMORTALITY, "Elixir of Immortality", "{1}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::gain_life(5),
                // One shuffle for this artifact (if it's still on the
                // battlefield) and the cards in your graveyard.
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::attached_self(),
                        ObjectFilter::card_in_graveyard().you_control(),
                    ])),
                    position: LibraryPosition::Shuffled,
                },
            ]),
        )
        .with_text("{2}, {T}: You gain 5 life. Shuffle this artifact and your graveyard into their owner's library."),
    )
}
