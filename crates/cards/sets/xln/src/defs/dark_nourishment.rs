use crate::ids::DARK_NOURISHMENT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dark Nourishment: Dark Nourishment deals 3 damage to any target. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARK_NOURISHMENT, "Dark Nourishment", "{4}{B}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]),
    )
}
