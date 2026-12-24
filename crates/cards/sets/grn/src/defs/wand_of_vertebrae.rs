use crate::helpers::*;
use crate::ids::WAND_OF_VERTEBRAE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wand of Vertebrae: {T}: Mill a card.
// {2}, {T}, Exile this artifact: Shuffle up to five target cards from your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WAND_OF_VERTEBRAE, "Wand of Vertebrae", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{T}: Mill a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::ExileThis],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own())
                    .up_to(Amount::Fixed(5))],
                Effect::PutIntoLibrary {
                    what: Objects::EachTarget,
                    position: LibraryPosition::Shuffled,
                },
            )
            .with_text("{2}, {T}, Exile this artifact: Shuffle up to five target cards from your graveyard into your library."),
        )
}
