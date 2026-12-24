use crate::ids::TURN_THE_EARTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Turn the Earth: Choose up to three target cards in graveyards. The owners of those cards shuffle them into their libraries. You gain 2 life.
// Flashback {1}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    let card = || TargetSpec::object(ObjectFilter::card_in_graveyard()).optional();
    CardDefinition::instant(TURN_THE_EARTH, "Turn the Earth", "{G}")
        .with_ability(Ability::flashback("{1}{G}"))
        .spell(
            vec![card(), card(), card()],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::EachTarget,
                    position: mtg_engine_core::effect::LibraryPosition::Shuffled,
                },
                Effect::gain_life(2),
            ]),
        )
}
