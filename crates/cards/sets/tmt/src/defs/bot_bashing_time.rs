use crate::helpers::*;
use crate::ids::BOT_BASHING_TIME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Bot Bashing Time: Bot Bashing Time deals 6 damage to target creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOT_BASHING_TIME, "Bot Bashing Time", "{3}{R}").spell(
        vec![TargetSpec::creature()],
        // Rule 614.1a: the replacement is in place before state-based
        // actions see the damage.
        Effect::seq(vec![Effect::damage(6, 0), exile_instead_of_dying(0)]),
    )
}
