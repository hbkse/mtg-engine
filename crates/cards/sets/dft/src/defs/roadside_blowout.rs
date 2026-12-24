use crate::helpers::*;
use crate::ids::ROADSIDE_BLOWOUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Roadside Blowout: This spell costs {2} less to cast if it targets a permanent with mana value 1.
// Return target creature or Vehicle an opponent controls to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROADSIDE_BLOWOUT, "Roadside Blowout", "{2}{U}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).mana_value(1),
            }),
        })
        .spell(
            vec![TargetSpec::object(
                creature_or_vehicle().opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::draw(1),
            ]),
        )
}
