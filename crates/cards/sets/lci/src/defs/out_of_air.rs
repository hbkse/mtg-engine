use crate::ids::OUT_OF_AIR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Out of Air: This spell costs {2} less to cast if it targets a creature spell.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OUT_OF_AIR, "Out of Air", "{2}{U}{U}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::spell().with_type(CardType::Creature),
            }),
        })
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
