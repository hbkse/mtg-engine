use crate::ids::RIGHTEOUSNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Righteousness: Target blocking creature gets +7/+7 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIGHTEOUSNESS, "Righteousness", "{W}").spell(
        // Rule 506.4: blocking is in combat and not attacking.
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .in_combat()
                .with(Predicate::Not(Box::new(Predicate::Attacking))),
        )],
        Effect::pump(0, 7, 7),
    )
}
