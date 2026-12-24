use crate::ids::COSMIUM_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cosmium Blast: Cosmium Blast deals 4 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COSMIUM_BLAST, "Cosmium Blast", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::damage(4, 0),
    )
}
