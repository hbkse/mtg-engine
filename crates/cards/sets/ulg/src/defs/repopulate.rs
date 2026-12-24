use crate::ids::REPOPULATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Repopulate: Shuffle all creature cards from target player's graveyard into that player's library.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(REPOPULATE, "Repopulate", "{1}{G}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::player()],
            Effect::PutIntoLibrary {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .controlled_by_target(0),
                ),
                position: LibraryPosition::Shuffled,
            },
        )
}
