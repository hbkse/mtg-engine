use crate::helpers::*;
use crate::ids::FLAME_BLESSED_BOLT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Flame-Blessed Bolt: Flame-Blessed Bolt deals 2 damage to target creature or planeswalker. If that creature or planeswalker would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLAME_BLESSED_BOLT, "Flame-Blessed Bolt", "{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![exile_instead_of_dying(0), Effect::damage(2, 0)]),
    )
}
