use crate::ids::QUICKSAND_WHIRLPOOL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quicksand Whirlpool: This spell costs {3} less to cast if it targets a tapped creature.
// Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(QUICKSAND_WHIRLPOOL, "Quicksand Whirlpool", "{5}{W}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().tapped(true),
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: false,
            },
        )
}
