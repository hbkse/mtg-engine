use crate::helpers::*;
use crate::ids::EJECT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eject: This spell can't be countered.
// Return target nonland permanent to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EJECT, "Eject", "{3}{U}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::draw(1),
            ]),
        )
}
