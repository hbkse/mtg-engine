use crate::ids::NECK_SNAP;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Neck Snap: Destroy target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NECK_SNAP, "Neck Snap", "{3}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::Destroy(Objects::Target(0)),
    )
}
