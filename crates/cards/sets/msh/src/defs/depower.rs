use crate::ids::DEPOWER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Depower: This spell costs {2} less to cast if it targets an attacking creature.
// Target creature gets -4/-0 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEPOWER, "Depower", "{2}{U}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().attacking(),
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Fixed(-4),
                    toughness: Amount::Fixed(0),
                },
                Effect::draw(1),
            ]),
        )
}
