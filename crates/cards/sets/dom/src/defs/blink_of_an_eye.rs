use crate::helpers::*;
use crate::ids::BLINK_OF_AN_EYE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Blink of an Eye: Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
// Return target nonland permanent to its owner's hand. If this spell was kicked, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLINK_OF_AN_EYE, "Blink of an Eye", "{1}{U}")
        .with_ability(Ability::kicker("{1}{U}"))
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::when(Condition::Kicked, Effect::draw(1)),
            ]),
        )
}
