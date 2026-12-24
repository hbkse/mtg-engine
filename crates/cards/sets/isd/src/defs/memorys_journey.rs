use crate::ids::MEMORYS_JOURNEY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Memory's Journey: Target player shuffles up to three target cards from their graveyard into their library.
// Flashback {G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MEMORYS_JOURNEY, "Memory's Journey", "{1}{U}")
        .with_ability(Ability::flashback("{G}"))
        .spell(
            vec![
                TargetSpec::player(),
                TargetSpec::object(ObjectFilter::card_in_graveyard().controlled_by_target(0))
                    .up_to(Amount::Fixed(3)),
            ],
            // Rule 701.24a: it shuffles even if no card is targeted.
            Effect::PutIntoLibrary {
                what: Objects::EachTarget,
                position: LibraryPosition::Shuffled,
            },
        )
}
