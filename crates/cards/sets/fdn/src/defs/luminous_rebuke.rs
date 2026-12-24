use crate::ids::LUMINOUS_REBUKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Luminous Rebuke: This spell costs {3} less to cast if it targets a tapped creature. Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LUMINOUS_REBUKE, "Luminous Rebuke", "{4}{W}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                    .tapped(true),
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
