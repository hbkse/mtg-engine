use crate::helpers::*;
use crate::ids::OUT_OF_THE_WAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Out of the Way: This spell costs {2} less to cast if it targets a green permanent.
// Return target nonland permanent an opponent controls to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OUT_OF_THE_WAY, "Out of the Way", "{3}{U}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).color(Color::Green),
            }),
        })
        .spell(
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::draw(1),
            ]),
        )
}
