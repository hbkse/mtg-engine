use crate::ids::TOPPLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Topple: Exile target creature with the greatest power among creatures on the battlefield. (If two or more creatures are tied for greatest power, target any one of them.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOPPLE, "Topple", "{2}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().min_power_amount(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature()),
                what: Aggregate::GreatestPower,
            }),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
