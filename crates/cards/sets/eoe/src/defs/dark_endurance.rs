use crate::helpers::*;
use crate::ids::DARK_ENDURANCE;
use mtg_engine_core::ability::{Ability, Keyword::Indestructible};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Dark Endurance: This spell costs {1} less to cast if it targets a blocking creature.
// Target creature gets +2/+0 and gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARK_ENDURANCE, "Dark Endurance", "{1}{B}")
        // Rule 601.2f: the reduction reads the chosen target; blocking is
        // in combat and not attacking (506.4).
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .in_combat()
                    .with(Predicate::Not(Box::new(Predicate::Attacking))),
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            pump_and_grant(0, 2, 0, Indestructible),
        )
}
