use crate::ids::IMPECCABLE_TIMING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Impeccable Timing: Impeccable Timing deals 3 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IMPECCABLE_TIMING, "Impeccable Timing", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::damage(3, 0),
    )
}
