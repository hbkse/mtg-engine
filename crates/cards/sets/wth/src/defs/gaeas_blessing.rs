use crate::ids::GAEAS_BLESSING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Gaea's Blessing: Target player shuffles up to three target cards from their graveyard into their library.
// Draw a card.
// When this card is put into your graveyard from your library, shuffle your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GAEAS_BLESSING, "Gaea's Blessing", "{1}{G}")
        .spell(
            vec![
                TargetSpec::player(),
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
                )
                .up_to(Amount::Fixed(3)),
            ],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::EachTarget,
                    position: LibraryPosition::Shuffled,
                },
                Effect::draw(1),
            ]),
        )
        .with_ability(
            // Rule 113.6k: works from the graveyard.
            Ability::triggered_from_graveyard(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Library,
                ),
                None,
                vec![],
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                    position: LibraryPosition::Shuffled,
                },
            )
            .with_text("When this card is put into your graveyard from your library, shuffle your graveyard into your library."),
        )
}
