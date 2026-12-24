use crate::helpers::*;
use crate::ids::FEED_THE_FLAMES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Feed the Flames: Feed the Flames deals 5 damage to target creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEED_THE_FLAMES, "Feed the Flames", "{3}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::damage(5, 0), exile_instead_of_dying(0)]),
    )
}
