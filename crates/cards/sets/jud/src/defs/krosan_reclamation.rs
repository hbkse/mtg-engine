use crate::ids::KROSAN_RECLAMATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Krosan Reclamation: Target player shuffles up to two target cards from their graveyard into their library.
// Flashback {1}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(KROSAN_RECLAMATION, "Krosan Reclamation", "{1}{G}")
        .spell(
            vec![
                TargetSpec::player(),
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
                )
                .up_to(Amount::Fixed(2))
                .separate_word(),
            ],
            Effect::PutIntoLibrary {
                what: Objects::EachTarget,
                position: LibraryPosition::Shuffled,
            },
        )
        .with_ability(Ability::flashback("{1}{G}"))
}
