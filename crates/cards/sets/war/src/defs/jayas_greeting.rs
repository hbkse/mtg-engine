use crate::ids::JAYAS_GREETING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Jaya's Greeting: Jaya's Greeting deals 3 damage to target creature. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JAYAS_GREETING, "Jaya's Greeting", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::damage(3, 0), Effect::scry(1)]),
    )
}
