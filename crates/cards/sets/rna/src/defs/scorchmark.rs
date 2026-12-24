use crate::helpers::*;
use crate::ids::SCORCHMARK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Scorchmark: Scorchmark deals 2 damage to target creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCORCHMARK, "Scorchmark", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::damage(2, 0), exile_instead_of_dying(0)]),
    )
}
