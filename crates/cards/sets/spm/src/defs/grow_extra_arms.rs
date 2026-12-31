use crate::ids::GROW_EXTRA_ARMS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grow Extra Arms: This spell costs {1} less to cast if it targets a Spider.
// Target creature gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GROW_EXTRA_ARMS, "Grow Extra Arms", "{1}{G}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::permanent().subtype("Spider"),
            }),
        })
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, 4))
}
