use crate::ids::INTO_THE_ROIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Into the Roil: Kicker {1}{U}. Return target nonland permanent to its owner's hand. If this spell was kicked, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INTO_THE_ROIL, "Into the Roil", "{1}{U}")
        .with_ability(Ability::kicker("{1}{U}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent().not_type(Land))],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::when(Condition::Kicked, Effect::draw(1)),
            ]),
        )
}
