use crate::helpers::*;
use crate::ids::DISARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// Disarm: Unattach all Equipment from target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISARM, "Disarm", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::Unattach(Objects::Matching(
            equipment().attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
        )),
    )
}
