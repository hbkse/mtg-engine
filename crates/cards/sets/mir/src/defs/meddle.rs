use crate::ids::MEDDLE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Meddle: If target spell has only one target and that target is a creature, change that spell's target to another creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MEDDLE, "Meddle", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::when(
            // Asked as it resolves (rule 608.2c).
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::spell()
                    .with_single_target()
                    .targets_only(ObjectFilter::creature()),
            },
            Effect::change_target_to(0, TargetFilter::Object(ObjectFilter::creature())),
        ),
    )
}
