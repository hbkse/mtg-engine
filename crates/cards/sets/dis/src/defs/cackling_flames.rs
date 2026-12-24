use crate::helpers::*;
use crate::ids::CACKLING_FLAMES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Cackling Flames: Cackling Flames deals 3 damage to any target.
// Hellbent — Cackling Flames deals 5 damage instead if you have no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CACKLING_FLAMES, "Cackling Flames", "{3}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::if_else(hellbent(), Effect::damage(5, 0), Effect::damage(3, 0)),
    )
}
