use crate::helpers::*;
use crate::ids::SUMMARY_JUDGMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Summary Judgment: Summary Judgment deals 3 damage to target tapped creature.
// Addendum — If you cast this spell during your main phase, it deals 5 damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUMMARY_JUDGMENT, "Summary Judgment", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::if_else(addendum(), Effect::damage(5, 0), Effect::damage(3, 0)),
    )
}
