use crate::ids::SANDBLAST;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sandblast: Sandblast deals 5 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SANDBLAST, "Sandblast", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::damage(5, 0),
    )
}
