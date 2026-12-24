use crate::helpers::*;
use crate::ids::FANTASTIC_BOUNCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fantastic Bounce: This spell costs {2} less to cast if it targets a tapped creature.
// Return target nonland permanent to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FANTASTIC_BOUNCE, "Fantastic Bounce", "{3}{U}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().tapped(true),
            }),
        })
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::draw(1),
            ]),
        )
}
