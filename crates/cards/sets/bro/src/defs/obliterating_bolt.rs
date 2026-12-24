use crate::helpers::*;
use crate::ids::OBLITERATING_BOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Obliterating Bolt: Obliterating Bolt deals 4 damage to target creature or planeswalker. If that creature or planeswalker would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OBLITERATING_BOLT, "Obliterating Bolt", "{1}{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![exile_instead_of_dying(0), Effect::damage(4, 0)]),
    )
}
