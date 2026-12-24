use crate::ids::BOLT_OF_KERANOS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Bolt of Keranos: Bolt of Keranos deals 3 damage to any target. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOLT_OF_KERANOS, "Bolt of Keranos", "{1}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![Effect::damage(3, 0), Effect::scry(1)]),
    )
}
