use crate::helpers::*;
use crate::ids::CRANIAL_ARCHIVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cranial Archive: {2}, Exile this artifact: Target player shuffles their graveyard into their library. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CRANIAL_ARCHIVE, "Cranial Archive", "{2}")
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::ExileThis],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::card_in_graveyard().controlled_by_target(0)),
                    position: LibraryPosition::Shuffled,
                },
                Effect::draw(1),
            ]),
        )
        .with_text("{2}, Exile this artifact: Target player shuffles their graveyard into their library. Draw a card."),
    )
}
