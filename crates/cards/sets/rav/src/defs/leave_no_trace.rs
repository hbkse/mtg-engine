use crate::helpers::*;
use crate::ids::LEAVE_NO_TRACE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Leave No Trace: Radiance — Destroy target enchantment and each other enchantment that shares a color with it.
pub fn card() -> CardDefinition {
    let enchantment = || ObjectFilter::permanent().with_type(CardType::Enchantment);
    CardDefinition::instant(LEAVE_NO_TRACE, "Leave No Trace", "{1}{W}").spell(
        vec![TargetSpec::object(enchantment())],
        Effect::Destroy(Objects::Matching(radiance(enchantment()))),
    )
}
