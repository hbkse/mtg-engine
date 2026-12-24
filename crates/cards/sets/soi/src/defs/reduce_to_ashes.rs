use crate::helpers::*;
use crate::ids::REDUCE_TO_ASHES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Reduce to Ashes: Reduce to Ashes deals 5 damage to target creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REDUCE_TO_ASHES, "Reduce to Ashes", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![exile_instead_of_dying(0), Effect::damage(5, 0)]),
    )
}
