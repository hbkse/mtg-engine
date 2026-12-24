use crate::ids::HAWKEYES_SHOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Hawkeye's Shot: This spell costs {2} less to cast if it targets a tapped creature.
// Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HAWKEYES_SHOT, "Hawkeye's Shot", "{4}{W}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).tapped(true),
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
}
