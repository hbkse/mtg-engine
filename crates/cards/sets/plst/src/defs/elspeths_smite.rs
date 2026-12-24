use crate::helpers::*;
use crate::ids::ELSPETHS_SMITE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elspeth's Smite: Elspeth's Smite deals 3 damage to target attacking or blocking creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELSPETHS_SMITE, "Elspeth's Smite", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::seq(vec![exile_instead_of_dying(0), Effect::damage(3, 0)]),
    )
}
