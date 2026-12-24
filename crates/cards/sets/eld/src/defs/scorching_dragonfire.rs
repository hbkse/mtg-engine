use crate::helpers::*;
use crate::ids::SCORCHING_DRAGONFIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Scorching Dragonfire: Scorching Dragonfire deals 3 damage to target creature or planeswalker. If that creature or planeswalker would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCORCHING_DRAGONFIRE, "Scorching Dragonfire", "{1}{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![exile_instead_of_dying(0), Effect::damage(3, 0)]),
    )
}
